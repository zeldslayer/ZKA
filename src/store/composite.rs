//! Compuestos guardados: referencias a versiones de corpus y sus pesos, nunca
//! conteos.

use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

use super::error::{corrupt, Sql};
use super::record::Canonical;
use super::{check_number, find, next_version, profile, rows, valid_name, Store, StoreError};
use crate::composite::{Component, Composite, Processing, Reference};

/// Una versión de compuesto guardada.
#[derive(Debug, Clone, PartialEq)]
pub struct CompositeEntry {
    /// Nombre del compuesto.
    pub name: String,
    /// Número de la versión, desde 1.
    pub version: u32,
    /// Es una mezcla con pesos; si no, una suma directa.
    pub mixed: bool,
    /// Las versiones de corpus que usa, por referencia, con sus pesos dados.
    pub components: Vec<(Reference, Option<f64>)>,
}

/// Encabezado del resumen de un compuesto.
const CANONICAL_FORM: &str = "ZKA-COMPOSITE/1";

/// Lo que se guarda de un componente.
struct Entry {
    /// Fila de la versión de corpus.
    corpus: i64,
    /// Resumen guardado con esa versión.
    digest: [u8; 32],
    /// Bits del peso dado; ninguno en la suma directa.
    weight: Option<u64>,
}

impl Store {
    /// Guarda las referencias y los pesos como una versión nueva del compuesto
    /// y devuelve su número.
    pub fn publish_composite(
        &mut self,
        name: &str,
        composite: &Composite,
    ) -> Result<u32, StoreError> {
        let name = valid_name(name)?;
        let transaction = self.write()?;
        let mut entries = Vec::new();
        for member in composite.members() {
            let component = member.component();
            let id = referenced(&transaction, component)?;
            entries.push(Entry {
                corpus: id,
                digest: rows::digest(&transaction, id)?,
                weight: member.given().map(f64::to_bits),
            });
        }
        let mixed = composite.counts().is_none();
        let differs = composite.differs();
        let digest = digest(mixed, differs, &entries);
        let (id, version) = next_version(&transaction, "composite", "composite_version", &name)?;
        let statement = "INSERT INTO composite_version(composite, version, mixed,
                different_rules, digest) VALUES (?1, ?2, ?3, ?4, ?5)";
        let values = params![id, version, mixed, differs, digest];
        transaction.execute(statement, values).sql()?;
        let id = transaction.last_insert_rowid();
        let statement = "INSERT INTO component VALUES (?1, ?2, ?3)";
        for entry in &entries {
            let weight = entry.weight.map(u64::to_be_bytes);
            let values = params![id, entry.corpus, weight];
            transaction.execute(statement, values).sql()?;
        }
        transaction.commit().sql()?;
        Ok(version)
    }

    /// Todas las versiones de compuestos, por nombre y número. No carga los
    /// corpus ni comprueba los resúmenes.
    pub fn list_composites(&self) -> Result<Vec<CompositeEntry>, StoreError> {
        let snapshot = self.connection.unchecked_transaction().sql()?;
        let query = "SELECT composite_version.id, composite.name, composite_version.version,
                composite_version.mixed, composite.last_version
            FROM composite_version
            JOIN composite ON composite.id = composite_version.composite
            ORDER BY composite.name, composite_version.version";
        let mut statement = snapshot.prepare(query).sql()?;
        let mut versions = statement.query([]).sql()?;
        let mut entries = Vec::new();
        while let Some(row) = versions.next().sql()? {
            check_number(row.get(2).sql()?, row.get(4).sql()?)?;
            let references = components(&snapshot, row.get(0).sql()?)?;
            let weighted =
                |(reference, entry): (_, Entry)| (reference, entry.weight.map(f64::from_bits));
            let mut components: Vec<_> = references.into_iter().map(weighted).collect();
            components.sort_by(|one, other| one.0.cmp(&other.0));
            entries.push(CompositeEntry {
                name: row.get(1).sql()?,
                version: row.get(2).sql()?,
                mixed: row.get(3).sql()?,
                components,
            });
        }
        Ok(entries)
    }

    /// El compuesto publicado como esa versión, con los corpus bajo sus nombres
    /// actuales.
    pub fn load_composite(&self, name: &str, version: u32) -> Result<Composite, StoreError> {
        let snapshot = self.connection.unchecked_transaction().sql()?;
        let id = find(&snapshot, "composite", "composite_version", name, version)?;
        if version == 0 {
            return Err(corrupt("hay una versión 0"));
        }
        load(&snapshot, id)
    }
}

/// Fila de la versión de corpus a la que se refiere un componente.
fn referenced(connection: &Connection, component: &Component) -> Result<i64, StoreError> {
    let Reference { corpus, version } = &component.reference;
    find(connection, "corpus", "version", corpus, *version)
}

/// Los componentes guardados de la versión de compuesto de fila `id`.
fn components(connection: &Connection, id: i64) -> Result<Vec<(Reference, Entry)>, StoreError> {
    // Una fila que apunte a una versión inexistente deja campos nulos.
    let query = "SELECT component.version, component.weight, corpus.name, version.version,
            version.digest
        FROM component
        LEFT JOIN version ON version.id = component.version
        LEFT JOIN corpus ON corpus.id = version.corpus
        WHERE component.composite_version = ?1";
    let mut statement = connection.prepare(query).sql()?;
    let found = statement
        .query_map([id], |row| {
            let entry = Entry {
                corpus: row.get(0)?,
                digest: row.get(4)?,
                weight: row.get::<_, Option<[u8; 8]>>(1)?.map(u64::from_be_bytes),
            };
            let reference = Reference {
                corpus: row.get(2)?,
                version: row.get(3)?,
            };
            Ok((reference, entry))
        })
        .sql()?;
    found.collect::<rusqlite::Result<_>>().sql()
}

/// Una versión de compuesto, comprobada contra su resumen.
fn load(connection: &Connection, id: i64) -> Result<Composite, StoreError> {
    let query = "SELECT mixed, different_rules, digest FROM composite_version WHERE id = ?1";
    let (mixed, differs, stored): (bool, bool, [u8; 32]) = connection
        .query_row(query, [id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .sql()?;
    let found = components(connection, id)?;
    let (references, entries): (Vec<_>, Vec<_>) = found.into_iter().unzip();
    if digest(mixed, differs, &entries) != stored {
        return Err(corrupt("el compuesto no coincide con su resumen"));
    }
    let mut components = Vec::new();
    for (reference, entry) in references.into_iter().zip(&entries) {
        let profile = profile(connection, entry.corpus)?;
        let weight = entry.weight.map(f64::from_bits);
        components.push((Component { reference, profile }, weight));
    }
    let composite = if mixed {
        let weighted = components.into_iter();
        let weighted = weighted.map(|(c, weight)| Some((c, weight?)));
        let weighted = weighted
            .collect::<Option<_>>()
            .ok_or_else(|| corrupt("falta un peso en una mezcla"))?;
        let processing = if differs {
            Processing::MayDiffer
        } else {
            Processing::MustMatch
        };
        Composite::mix(weighted, processing)
    } else {
        if components.iter().any(|(_, weight)| weight.is_some()) {
            return Err(corrupt("hay un peso en una suma directa"));
        }
        Composite::sum(components.into_iter().map(|(c, _)| c).collect())
    };
    let composite = composite.map_err(|error| corrupt(error.to_string()))?;
    if composite.differs() != differs {
        return Err(corrupt("las reglas de los corpus no son las declaradas"));
    }
    Ok(composite)
}

/// SHA-256 de la forma canónica descrita en `docs/U5.md`. No entran nombres ni
/// números de versión: los componentes van por el resumen de su contenido.
fn digest(mixed: bool, differs: bool, entries: &[Entry]) -> [u8; 32] {
    let mut sorted: Vec<_> = entries.iter().map(|e| (e.digest, e.weight)).collect();
    sorted.sort_unstable();
    let mut out = Canonical(Sha256::new());
    out.text(CANONICAL_FORM);
    out.number(mixed.into());
    out.number(differs.into());
    out.number(sorted.len() as u64);
    for (digest, weight) in sorted {
        out.0.update(digest);
        if let Some(weight) = weight {
            out.number(weight);
        }
    }
    out.0.finalize().into()
}
