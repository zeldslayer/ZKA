//! La estadística externa guardada: tablas ajenas en versiones inmutables.

use std::str::FromStr;

use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

use super::error::{corrupt, Sql};
use super::record::{family, family_code, unicode, Canonical};
use super::{check_number, find, next_version, normalized, valid_name, Store, StoreError};
use crate::external::{ExternalProfile, Table, TableBuilder, Values};
use crate::statistics::Family;

/// Encabezado del resumen de una estadística externa.
const CANONICAL_FORM: &str = "ZKA-EXTERNAL/1";

/// Lo que se dice de una tabla sin cargar sus filas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableSummary {
    /// Su familia.
    pub family: Family,
    /// Da porcentajes y no conteos.
    pub percentages: bool,
    /// Un patrón ausente vale 0.
    pub complete: bool,
    /// Patrones listados.
    pub patterns: u64,
}

/// Una versión de estadística externa guardada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalEntry {
    /// Su nombre.
    pub name: String,
    /// Número de la versión, desde 1.
    pub version: u32,
    /// Sus tablas, por familia.
    pub tables: Vec<TableSummary>,
}

impl Store {
    /// Guarda el perfil como una versión nueva de ese nombre y devuelve su
    /// número.
    pub fn publish_external(
        &mut self,
        name: &str,
        profile: &ExternalProfile,
    ) -> Result<u32, StoreError> {
        let name = valid_name(name)?;
        let transaction = self.write()?;
        let version = insert(&transaction, &name, profile)?;
        transaction.commit().sql()?;
        Ok(version)
    }

    /// Publica una versión nueva con las tablas de la última y estas, de otras
    /// familias. La procedencia es `source` o, si falta, la que tenía.
    pub fn extend_external(
        &mut self,
        name: &str,
        added: Vec<Table>,
        source: Option<String>,
    ) -> Result<u32, StoreError> {
        let name = normalized(name);
        let transaction = self.write()?;
        let query = "SELECT max(external_version.version) FROM external_version
             JOIN external ON external.id = external_version.external WHERE external.name = ?1";
        let last: Option<u32> = transaction
            .query_row(query, [&name], |row| row.get(0))
            .sql()?;
        let last = last.ok_or(StoreError::UnknownProfile)?;
        let id = find(&transaction, "external", "external_version", &name, last)?;
        let base = load(&transaction, id)?;
        let mut tables = base.tables().to_vec();
        for table in added {
            if base.table(table.family()).is_some() {
                return Err(StoreError::FamilyPresent(table.family()));
            }
            tables.push(table);
        }
        let source = source.or_else(|| base.source().map(str::to_owned));
        let extended =
            ExternalProfile::new(source, tables).map_err(|error| corrupt(error.to_string()))?;
        let version = insert(&transaction, &name, &extended)?;
        transaction.commit().sql()?;
        Ok(version)
    }

    /// El perfil publicado como esa versión, comprobado contra su resumen.
    pub fn load_external(&self, name: &str, version: u32) -> Result<ExternalProfile, StoreError> {
        let snapshot = self.connection.unchecked_transaction().sql()?;
        let id = find(&snapshot, "external", "external_version", name, version)?;
        if version == 0 {
            return Err(corrupt("hay una versión 0"));
        }
        load(&snapshot, id)
    }

    /// Todas las versiones, por nombre y número. No comprueba los resúmenes.
    pub fn list_external(&self) -> Result<Vec<ExternalEntry>, StoreError> {
        let snapshot = self.connection.unchecked_transaction().sql()?;
        let query = "SELECT external_version.id, external.name, external_version.version,
                external.last_version
            FROM external_version
            JOIN external ON external.id = external_version.external
            ORDER BY external.name, external_version.version";
        let mut statement = snapshot.prepare(query).sql()?;
        let mut versions = statement.query([]).sql()?;
        let query = "SELECT kind, between_graphemes, percentages, complete,
                (SELECT count(*) FROM external_row
                 WHERE external_row.external_version = external_table.external_version
                   AND external_row.position = external_table.position)
            FROM external_table WHERE external_version = ?1 ORDER BY position";
        let mut tables = snapshot.prepare(query).sql()?;
        let mut entries = Vec::new();
        while let Some(row) = versions.next().sql()? {
            check_number(row.get(2).sql()?, row.get(3).sql()?)?;
            let id: i64 = row.get(0).sql()?;
            let mut found = tables.query([id]).sql()?;
            let mut summaries = Vec::new();
            while let Some(table) = found.next().sql()? {
                let between = u64::from_be_bytes(table.get(1).sql()?);
                summaries.push(TableSummary {
                    family: family(table.get(0).sql()?, between)?,
                    percentages: super::composite::flag(table.get(2).sql()?)?,
                    complete: super::composite::flag(table.get(3).sql()?)?,
                    patterns: table.get::<_, i64>(4).sql()? as u64,
                });
            }
            entries.push(ExternalEntry {
                name: row.get(1).sql()?,
                version: row.get(2).sql()?,
                tables: summaries,
            });
        }
        Ok(entries)
    }

    /// Cambia el nombre de una estadística externa, con todas sus versiones.
    pub fn rename_external(&mut self, name: &str, new: &str) -> Result<(), StoreError> {
        self.rename_owner("external", name, new)
    }

    /// Borra una versión. Su número no se vuelve a usar.
    pub fn delete_external(&mut self, name: &str, version: u32) -> Result<(), StoreError> {
        let transaction = self.write()?;
        let id = find(&transaction, "external", "external_version", name, version)?;
        // Sus tablas y filas caen en cascada.
        let statement = "DELETE FROM external_version WHERE id = ?1";
        transaction.execute(statement, [id]).sql()?;
        transaction.commit().sql()
    }
}

/// Añade la siguiente versión, sin confirmar la transacción.
pub(super) fn insert(
    connection: &Connection,
    name: &str,
    profile: &ExternalProfile,
) -> Result<u32, StoreError> {
    let (id, version) = next_version(connection, "external", "external_version", name)?;
    let unicode = unicode();
    let statement = "INSERT INTO external_version(external, version, unicode, source, digest)
        VALUES (?1, ?2, ?3, ?4, ?5)";
    let digest = digest(profile);
    let values = params![id, version, unicode, profile.source(), digest];
    connection.execute(statement, values).sql()?;
    let id = connection.last_insert_rowid();
    let statement = "INSERT INTO external_table VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
    let mut tables = connection.prepare(statement).sql()?;
    let statement = "INSERT INTO external_row VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
    let mut rows = connection.prepare(statement).sql()?;
    for (position, table) in profile.tables().iter().enumerate() {
        let position = position as i64;
        let (kind, between) = family_code(table.family());
        let (percentages, total) = match table.values() {
            Values::Counts { total } => (false, total.map(u64::to_be_bytes)),
            Values::Percentages => (true, None),
        };
        let between = between.to_be_bytes();
        let complete = table.complete();
        let values = params![id, position, kind, between, percentages, complete, total];
        tables.execute(values).sql()?;
        for (pattern, value) in table.rows() {
            let grapheme = |at: usize| pattern.get(at).map_or("", String::as_str);
            let (first, second, third) = (grapheme(0), grapheme(1), grapheme(2));
            let value = value.to_be_bytes();
            rows.execute(params![id, position, first, second, third, value])
                .sql()?;
        }
    }
    Ok(version)
}

/// El perfil de la versión de fila `id`, con todas las comprobaciones.
pub(super) fn load(connection: &Connection, id: i64) -> Result<ExternalProfile, StoreError> {
    let query = "SELECT unicode, source, digest FROM external_version WHERE id = ?1";
    let (found, source, stored): (String, Option<String>, [u8; 32]) = connection
        .query_row(query, [id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .sql()?;
    if found != unicode() {
        let what = "Unicode";
        return Err(StoreError::Incompatible { what, found });
    }
    let query = "SELECT position, kind, between_graphemes, percentages, complete, total
        FROM external_table WHERE external_version = ?1 ORDER BY position";
    let mut statement = connection.prepare(query).sql()?;
    let mut found = statement.query([id]).sql()?;
    let query = "SELECT first, second, third, value FROM external_row
        WHERE external_version = ?1 AND position = ?2";
    let mut rows = connection.prepare(query).sql()?;
    let damaged = |error: crate::external::TableError| corrupt(error.to_string());
    let mut tables = Vec::new();
    while let Some(table) = found.next().sql()? {
        let position: i64 = table.get(0).sql()?;
        let between = u64::from_be_bytes(table.get(2).sql()?);
        let family = family(table.get(1).sql()?, between)?;
        let complete = super::composite::flag(table.get(4).sql()?)?;
        let total: Option<[u8; 8]> = table.get(5).sql()?;
        let total = total.map(u64::from_be_bytes);
        let values = match super::composite::flag(table.get(3).sql()?)? {
            false => Values::Counts { total },
            true if total.is_none() => Values::Percentages,
            true => return Err(corrupt("una tabla de porcentajes tiene total")),
        };
        let mut builder = TableBuilder::new(family, values);
        let mut found = rows.query(params![id, position]).sql()?;
        while let Some(row) = found.next().sql()? {
            let mut pattern = Vec::new();
            for column in 0..3 {
                let grapheme: String = row.get(column).sql()?;
                if !grapheme.is_empty() {
                    pattern.push(grapheme);
                }
            }
            let value = u128::from_be_bytes(row.get(3).sql()?);
            let added = match values {
                Values::Counts { .. } => {
                    let count = u64::try_from(value)
                        .map_err(|_| corrupt("un conteo no cabe en 64 bits"))?;
                    builder.count(pattern, count)
                }
                Values::Percentages => {
                    let percent = FromStr::from_str(&Table::percent_of(value).to_string())
                        .map_err(|_| corrupt("un porcentaje está fuera de rango"))?;
                    builder.percent(pattern, percent)
                }
            };
            added.map_err(damaged)?;
        }
        tables.push(builder.finish(complete).map_err(damaged)?);
    }
    let profile = ExternalProfile::new(source, tables).map_err(damaged)?;
    if digest(&profile) != stored {
        return Err(corrupt("el contenido no coincide con su resumen"));
    }
    Ok(profile)
}

/// Nombres, numeración y contenido de toda la estadística externa. Deja en
/// `incompatible` lo que este programa no lee; lo dañado es un error.
pub(super) fn verify(
    connection: &Connection,
    incompatible: &mut Result<(), StoreError>,
) -> Result<(), StoreError> {
    let query = "SELECT external.name, external.last_version, external_version.id,
            external_version.version
        FROM external LEFT JOIN external_version ON external_version.external = external.id";
    let mut statement = connection.prepare(query).sql()?;
    let mut versions = statement.query([]).sql()?;
    while let Some(row) = versions.next().sql()? {
        let name: String = row.get(0).sql()?;
        if valid_name(&name).ok() != Some(name) {
            return Err(corrupt("hay un nombre de estadística externa no válido"));
        }
        let id: Option<i64> = row.get(2).sql()?;
        if let Some(id) = id {
            check_number(row.get(3).sql()?, row.get(1).sql()?)?;
            match load(connection, id) {
                Ok(_) => {}
                Err(error @ StoreError::Incompatible { .. }) => *incompatible = Err(error),
                Err(error) => return Err(error),
            }
        }
    }
    Ok(())
}

/// SHA-256 de la forma canónica `ZKA-EXTERNAL/1` de `docs/U7.md`. No entran el
/// nombre ni el número de versión.
pub(crate) fn digest(profile: &ExternalProfile) -> [u8; 32] {
    let mut out = Canonical(Sha256::new());
    out.text(CANONICAL_FORM);
    out.text(&unicode());
    out.number(profile.source().is_some().into());
    out.text(profile.source().unwrap_or(""));
    out.number(profile.tables().len() as u64);
    for table in profile.tables() {
        let (kind, between) = family_code(table.family());
        out.number(kind as u64);
        out.number(between);
        let (percentages, total) = match table.values() {
            Values::Counts { total } => (false, total),
            Values::Percentages => (true, None),
        };
        out.number(percentages.into());
        out.number(table.complete().into());
        out.number(total.is_some().into());
        out.number(total.unwrap_or(0));
        out.number(table.rows().len() as u64);
        for (pattern, value) in table.rows() {
            for grapheme in pattern {
                out.text(grapheme);
            }
            out.0.update(value.to_be_bytes());
        }
    }
    out.0.finalize().into()
}
