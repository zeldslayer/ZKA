//! Compuestos guardados: referencias a versiones de corpus y sus pesos, nunca
//! conteos.

use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

use super::error::{corrupt, Sql};
use super::record::{Canonical, Record};
use super::{check_number, find, next_version, profile, rows, valid_name, Store, StoreError};
use crate::composite::{normalized_weights, Component, Composite, Processing, Reference};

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
pub(super) struct Entry {
    /// Fila de la versión de corpus.
    pub(super) corpus: i64,
    /// Resumen guardado con esa versión.
    pub(super) digest: [u8; 32],
    /// Bits del peso dado; ninguno en la suma directa.
    pub(super) weight: Option<u64>,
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
            // Dos nombres que solo difieren en su forma Unicode son el mismo.
            if entries.iter().any(|entry: &Entry| entry.corpus == id) {
                let reference = component.reference.clone();
                return Err(StoreError::ComponentMismatch(reference));
            }
            entries.push(Entry {
                corpus: id,
                digest: rows::digest(&transaction, id)?,
                weight: member.given().map(f64::to_bits),
            });
        }
        let mixed = composite.counts().is_none();
        let differs = composite.differs();
        let version = insert(&transaction, &name, mixed, differs, &entries)?;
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
                mixed: flag(row.get(3).sql()?)?,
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

impl Store {
    /// Cambia el nombre de un compuesto, y con él el de todas sus versiones.
    pub fn rename_composite(&mut self, name: &str, new: &str) -> Result<(), StoreError> {
        self.rename_owner("composite", name, new)
    }

    /// Borra una versión de un compuesto, no sus corpus. Su número no se vuelve
    /// a usar.
    pub fn delete_composite(&mut self, name: &str, version: u32) -> Result<(), StoreError> {
        let transaction = self.write()?;
        let id = find(
            &transaction,
            "composite",
            "composite_version",
            name,
            version,
        )?;
        // Sus componentes caen en cascada.
        let statement = "DELETE FROM composite_version WHERE id = ?1";
        transaction.execute(statement, [id]).sql()?;
        transaction.commit().sql()
    }
}

/// Añade la siguiente versión del compuesto, sin confirmar la transacción.
pub(super) fn insert(
    connection: &Connection,
    name: &str,
    mixed: bool,
    differs: bool,
    entries: &[Entry],
) -> Result<u32, StoreError> {
    let digest = digest(mixed, differs, entries);
    let (id, version) = next_version(connection, "composite", "composite_version", name)?;
    let statement = "INSERT INTO composite_version(composite, version, mixed,
            different_rules, digest) VALUES (?1, ?2, ?3, ?4, ?5)";
    let values = params![id, version, mixed, differs, digest];
    connection.execute(statement, values).sql()?;
    let id = connection.last_insert_rowid();
    let statement = "INSERT INTO component VALUES (?1, ?2, ?3)";
    for entry in entries {
        let weight = entry.weight.map(u64::to_be_bytes);
        let values = params![id, entry.corpus, weight];
        connection.execute(statement, values).sql()?;
    }
    Ok(version)
}

/// Nombres, numeración y contenido de todos los compuestos. Deja en
/// `incompatible` lo que este programa no lee; lo dañado es un error.
pub(super) fn verify(
    connection: &Connection,
    incompatible: &mut Result<(), StoreError>,
) -> Result<(), StoreError> {
    let query = "SELECT composite.name, composite.last_version, composite_version.id,
            composite_version.version
        FROM composite LEFT JOIN composite_version ON composite_version.composite = composite.id";
    let mut statement = connection.prepare(query).sql()?;
    let mut versions = statement.query([]).sql()?;
    while let Some(row) = versions.next().sql()? {
        let name: String = row.get(0).sql()?;
        if valid_name(&name).ok() != Some(name) {
            return Err(corrupt("hay un nombre de compuesto no válido"));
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

/// Lo que se sabe de un compuesto sin leer sus corpus: que tiene componentes y
/// que los pesos están o faltan según el modo y sirven para mezclar.
fn check_weights(mixed: bool, entries: &[Entry]) -> Result<(), StoreError> {
    if entries.is_empty() {
        return Err(corrupt("un compuesto no tiene componentes"));
    }
    if entries.iter().any(|entry| entry.weight.is_some() != mixed) {
        return Err(corrupt("los pesos no corresponden al modo"));
    }
    let weights = entries.iter().filter_map(|entry| entry.weight);
    let weights: Vec<f64> = weights.map(f64::from_bits).collect();
    if mixed && normalized_weights(&weights).is_err() {
        return Err(corrupt("los pesos no sirven para mezclar"));
    }
    Ok(())
}

/// Un 0 o un 1 guardado; SQLite daría por cierto cualquier otro número.
pub(super) fn flag(stored: i64) -> Result<bool, StoreError> {
    match stored {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(corrupt("un indicador no es 0 ni 1")),
    }
}

/// Fila de la versión de corpus a la que se refiere un componente, si existe y
/// su contenido es el mismo, con independencia del programa que la publicó.
fn referenced(connection: &Connection, component: &Component) -> Result<i64, StoreError> {
    let Reference { corpus, version } = &component.reference;
    let mismatch = || StoreError::ComponentMismatch(component.reference.clone());
    let id = match find(connection, "corpus", "version", corpus, *version) {
        Err(StoreError::UnknownProfile) => return Err(mismatch()),
        found => found?,
    };
    let mut stored = rows::select(connection, id)?;
    if stored.digest() != rows::digest(connection, id)? {
        return Err(corrupt("el contenido no coincide con su resumen"));
    }
    let own = Record::of(&component.profile);
    stored.program.clone_from(&own.program);
    if stored.digest() != own.digest() {
        return Err(mismatch());
    }
    Ok(id)
}

/// Los componentes guardados de la versión de compuesto de fila `id`.
pub(super) fn components(
    connection: &Connection,
    id: i64,
) -> Result<Vec<(Reference, Entry)>, StoreError> {
    // Una fila que apunte a una versión inexistente deja campos nulos.
    let query = "SELECT component.version, component.weight, corpus.name, version.version,
            version.digest, corpus.last_version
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
            Ok((reference, entry, row.get(5)?))
        })
        .sql()?;
    let found: Vec<(Reference, Entry, u32)> = found.collect::<rusqlite::Result<_>>().sql()?;
    let checked = found.into_iter().map(|(reference, entry, last)| {
        if valid_name(&reference.corpus).ok().as_ref() != Some(&reference.corpus) {
            return Err(corrupt("hay un nombre de corpus no válido"));
        }
        check_number(reference.version, last)?;
        Ok((reference, entry))
    });
    checked.collect()
}

/// Una versión de compuesto, comprobada contra su resumen.
pub(super) fn load(connection: &Connection, id: i64) -> Result<Composite, StoreError> {
    let query = "SELECT mixed, different_rules, digest FROM composite_version WHERE id = ?1";
    let (mixed, differs, stored): (i64, i64, [u8; 32]) = connection
        .query_row(query, [id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .sql()?;
    let (mixed, differs) = (flag(mixed)?, flag(differs)?);
    let found = components(connection, id)?;
    let (references, entries): (Vec<_>, Vec<_>) = found.into_iter().unzip();
    if digest(mixed, differs, &entries) != stored {
        return Err(corrupt("el compuesto no coincide con su resumen"));
    }
    // Antes que ningún corpus: uno incompatible no debe ocultar estos daños.
    check_weights(mixed, &entries)?;
    let mut components = Vec::new();
    for (reference, entry) in references.into_iter().zip(&entries) {
        let profile = profile(connection, entry.corpus)?;
        let weight = entry.weight.map(f64::from_bits);
        components.push((Component { reference, profile }, weight));
    }
    let composite = if mixed {
        // Ya se comprobó que no falta ninguno.
        let weighted = components.into_iter();
        let weighted = weighted.filter_map(|(c, weight)| Some((c, weight?)));
        let weighted = weighted.collect();
        let processing = if differs {
            Processing::MayDiffer
        } else {
            Processing::MustMatch
        };
        Composite::mix(weighted, processing)
    } else {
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
    let components = entries.iter().map(|e| (e.digest, e.weight));
    canonical_digest(mixed, differs, components.collect())
}

/// La forma canónica de `U5.md`: de cada componente, el resumen de su versión
/// de corpus y los bits de su peso.
pub(crate) fn canonical_digest(
    mixed: bool,
    differs: bool,
    mut sorted: Vec<([u8; 32], Option<u64>)>,
) -> [u8; 32] {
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

#[cfg(test)]
mod tests {
    //! Lo que no se puede provocar desde fuera: otra versión del programa.
    use super::*;
    use crate::import::Limits;
    use crate::profile::{Configuration, PartitionCount, ProfileBuilder};

    #[test]
    fn content_published_by_another_program_version_is_the_same() {
        let limits = Limits {
            max_grapheme_bytes: 64,
            max_entries: 100,
        };
        let builder =
            ProfileBuilder::new(Configuration::default(), PartitionCount::default(), limits);
        let profile = builder.add_text(&["banana"]).unwrap().finish();
        let file = format!("zka-programa-{}.zka", std::process::id());
        let path = std::env::temp_dir().join(file);
        let _ = std::fs::remove_file(&path);
        let mut store = Store::create(&path).unwrap();
        store.publish("a", &profile).unwrap();
        let mut record = Record::of(&profile);
        record.program = "0.0.0-otra".into();
        let statement = "UPDATE version SET program = ?1, digest = ?2";
        let values = params![record.program, record.digest()];
        store.connection.execute(statement, values).unwrap();
        let reference = Reference {
            corpus: "a".into(),
            version: 1,
        };
        let composite = Composite::sum(vec![Component { reference, profile }]).unwrap();
        assert_eq!(store.publish_composite("c", &composite).unwrap(), 1);
        assert_eq!(store.load_composite("c", 1).unwrap(), composite);
        // Windows no borra un archivo abierto.
        drop(store);
        std::fs::remove_file(path).unwrap();
    }
}
