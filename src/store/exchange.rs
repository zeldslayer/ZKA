//! El almacén y el formato de intercambio.

use std::collections::BTreeSet;

use rusqlite::Connection;

use super::error::{corrupt, Sql};
use super::record::Record;
use super::{
    add_version, composite, external, find, normalized, rows, valid_name, Store, StoreError,
};
use crate::composite::{Component, Reference};
use crate::exchange::{Composed, Document, Exchanged, Outside};

/// Qué se exporta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection<'a> {
    /// Una versión de un corpus.
    Corpus(&'a str, u32),
    /// Una versión de un compuesto, con los corpus que usa.
    Composite(&'a str, u32),
    /// Una versión de una estadística externa.
    External(&'a str, u32),
}

/// Cómo se quiere importar.
#[derive(Debug, Clone, Copy, Default)]
pub struct Arrival<'a> {
    /// Nombre del compuesto, de la estadística externa o, si no hay ninguno de
    /// los dos, del corpus; si falta, el del documento.
    pub name: Option<&'a str>,
    /// Un nombre usado con otro contenido recibe una versión nueva.
    pub new_version: bool,
}

/// La versión en que ha quedado algo importado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    /// Nombre.
    pub name: String,
    /// Número de la versión en este proyecto.
    pub version: u32,
    /// Ya estaba, idéntico, y no se publicó nada.
    pub reused: bool,
}

/// Lo que dejó una importación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    /// Los corpus, en el orden del documento.
    pub corpora: Vec<Published>,
    /// El compuesto, si lo había.
    pub composite: Option<Published>,
    /// La estadística externa, si la había.
    pub external: Option<Published>,
}

impl Store {
    /// Guarda lo que trae el documento, todo en una transacción: un fallo no
    /// publica nada. Un corpus idéntico (mismo resumen, sin contar la versión
    /// del programa) o un compuesto igual que ya esté con ese nombre se
    /// reutiliza. Los números de versión del documento no se conservan.
    pub fn import(
        &mut self,
        document: &Document,
        arrival: &Arrival<'_>,
    ) -> Result<Imported, StoreError> {
        let composed = document.composite.as_ref();
        let composite_name = composed
            .map(|composed| valid_name(arrival.name.unwrap_or(&composed.name)))
            .transpose()?;
        let mut names = Vec::new();
        for corpus in &document.corpora {
            let own = &corpus.component.reference.corpus;
            let given = arrival.name.filter(|_| composed.is_none());
            names.push(valid_name(given.unwrap_or(own))?);
        }
        let outside = document.external.as_ref();
        let outside = outside
            .map(|outside| {
                let name = valid_name(arrival.name.unwrap_or(&outside.name))?;
                Ok::<_, StoreError>((outside, name))
            })
            .transpose()?;
        let transaction = self.write()?;
        // Antes de publicar nada: dos versiones de un mismo nombre que lleguen
        // juntas no chocan entre sí.
        let mut present = Vec::new();
        for name in &names {
            present.push(versions(&transaction, "corpus", "version", name)?);
        }
        let mut entries = Vec::new();
        let mut corpora = Vec::new();
        // Cada versión guardada sirve a un solo componente.
        let mut used = BTreeSet::new();
        for ((corpus, name), present) in document.corpora.iter().zip(names).zip(present) {
            let mut record = Record::of(&corpus.component.profile);
            record.program.clone_from(&corpus.program);
            let mut identical = Vec::new();
            for (id, version) in &present {
                if same(&transaction, *id, &record)? {
                    identical.push((*id, *version));
                }
            }
            let reused = identical.iter().find(|(id, _)| !used.contains(id));
            let (id, version) = match reused {
                Some(found) => *found,
                None if present.is_empty() || !identical.is_empty() || arrival.new_version => {
                    let version = add_version(&transaction, &name, &record)?;
                    let id = find(&transaction, "corpus", "version", &name, version)?;
                    (id, version)
                }
                None => {
                    let composite = false;
                    return Err(StoreError::ImportConflict { composite, name });
                }
            };
            used.insert(id);
            corpora.push(Published {
                name,
                version,
                reused: reused.is_some(),
            });
            entries.push(id);
        }
        let composite = match composed.zip(composite_name) {
            None => None,
            Some((composed, name)) => {
                let mut wanted = Vec::new();
                for (corpus, (_, weight)) in entries.iter().zip(&composed.components) {
                    wanted.push(composite::Entry {
                        corpus: *corpus,
                        digest: rows::digest(&transaction, *corpus)?,
                        weight: weight.map(f64::to_bits),
                    });
                }
                let wanted = (composed.mixed, composed.differs, wanted);
                Some(arrive(&transaction, name, wanted, arrival.new_version)?)
            }
        };
        let external = outside
            .map(|(outside, name)| arrive_external(&transaction, name, outside, arrival))
            .transpose()?;
        transaction.commit().sql()?;
        Ok(Imported {
            corpora,
            composite,
            external,
        })
    }

    /// Un corpus, un compuesto con sus componentes o una estadística externa,
    /// listo para llevarlo a otro proyecto. Sin `fingerprints` no lleva las huellas de sus documentos.
    pub fn export(
        &self,
        selection: Selection<'_>,
        fingerprints: bool,
    ) -> Result<Document, StoreError> {
        let snapshot = self.connection.unchecked_transaction().sql()?;
        match selection {
            Selection::Corpus(name, version) => {
                let id = find(&snapshot, "corpus", "version", name, version)?;
                let reference = Reference {
                    corpus: normalized(name),
                    version,
                };
                let corpora = vec![exchanged(&snapshot, id, reference, fingerprints)?];
                Ok(Document {
                    corpora,
                    composite: None,
                    external: None,
                })
            }
            Selection::External(name, version) => {
                let id = find(&snapshot, "external", "external_version", name, version)?;
                Ok(Document {
                    corpora: Vec::new(),
                    composite: None,
                    external: Some(Outside {
                        name: normalized(name),
                        version,
                        profile: external::load(&snapshot, id)?,
                    }),
                })
            }
            Selection::Composite(name, version) => composed(&snapshot, name, version, fingerprints),
        }
    }
}

/// Filas y números de las versiones que hay de ese nombre, en orden.
fn versions(
    connection: &Connection,
    owners: &str,
    versions: &str,
    name: &str,
) -> Result<Vec<(i64, u32)>, StoreError> {
    let query = format!(
        "SELECT {versions}.id, {versions}.version FROM {versions}
         JOIN {owners} ON {owners}.id = {versions}.{owners}
         WHERE {owners}.name = ?1 ORDER BY {versions}.version"
    );
    let mut statement = connection.prepare(&query).sql()?;
    let rows = statement.query_map([name], |row| Ok((row.get(0)?, row.get(1)?)));
    let found: rusqlite::Result<Vec<_>> = rows.sql()?.collect();
    found.sql()
}

/// La versión de fila `id` tiene el contenido de `record`, publicada por el
/// programa que sea. Con un formato que no se lee no puede saberse igual.
fn same(connection: &Connection, id: i64, record: &Record) -> Result<bool, StoreError> {
    let mut stored = match rows::select(connection, id) {
        Err(StoreError::Incompatible { .. }) => return Ok(false),
        found => found?,
    };
    if stored.digest() != rows::digest(connection, id)? {
        return Err(corrupt("el contenido no coincide con su resumen"));
    }
    stored.program.clone_from(&record.program);
    Ok(stored.digest() == record.digest())
}

/// Reutiliza el compuesto de ese nombre que use esas versiones con esos pesos,
/// o publica otro.
fn arrive(
    connection: &Connection,
    name: String,
    (mixed, differs, wanted): (bool, bool, Vec<composite::Entry>),
    new_version: bool,
) -> Result<Published, StoreError> {
    let shape = |entries: &[composite::Entry]| -> BTreeSet<(i64, Option<u64>)> {
        let entries = entries.iter();
        entries.map(|entry| (entry.corpus, entry.weight)).collect()
    };
    let present = versions(connection, "composite", "composite_version", &name)?;
    for (id, version) in &present {
        let query = "SELECT mixed, different_rules FROM composite_version WHERE id = ?1";
        let found: (i64, i64) = connection
            .query_row(query, [id], |row| Ok((row.get(0)?, row.get(1)?)))
            .sql()?;
        if (composite::flag(found.0)?, composite::flag(found.1)?) != (mixed, differs) {
            continue;
        }
        let found = composite::components(connection, *id)?;
        let found: Vec<_> = found.into_iter().map(|(_, entry)| entry).collect();
        if shape(&found) == shape(&wanted) {
            let (version, reused) = (*version, true);
            return Ok(Published {
                name,
                version,
                reused,
            });
        }
    }
    if !present.is_empty() && !new_version {
        let composite = true;
        return Err(StoreError::ImportConflict { composite, name });
    }
    Ok(Published {
        version: composite::insert(connection, &name, mixed, differs, &wanted)?,
        name,
        reused: false,
    })
}

/// Reutiliza la versión de ese nombre con ese contenido, o publica otra.
fn arrive_external(
    connection: &Connection,
    name: String,
    outside: &Outside,
    arrival: &Arrival<'_>,
) -> Result<Published, StoreError> {
    let wanted = external::digest(&outside.profile);
    let present = versions(connection, "external", "external_version", &name)?;
    for (id, version) in &present {
        let found = match external::load(connection, *id) {
            // Con un formato que no se lee no puede saberse igual.
            Err(StoreError::Incompatible { .. }) => continue,
            found => found?,
        };
        if external::digest(&found) == wanted {
            let (version, reused) = (*version, true);
            return Ok(Published {
                name,
                version,
                reused,
            });
        }
    }
    if !present.is_empty() && !arrival.new_version {
        return Err(StoreError::ImportExternalConflict { name });
    }
    Ok(Published {
        version: external::insert(connection, &name, &outside.profile)?,
        name,
        reused: false,
    })
}

/// El compuesto de ese nombre y versión con todos sus corpus.
fn composed(
    connection: &Connection,
    name: &str,
    version: u32,
    fingerprints: bool,
) -> Result<Document, StoreError> {
    let id = find(connection, "composite", "composite_version", name, version)?;
    // Comprueba su resumen y que se puede componer.
    let loaded = composite::load(connection, id)?;
    let (mixed, differs) = (loaded.counts().is_none(), loaded.differs());
    drop(loaded);
    let mut found = composite::components(connection, id)?;
    found.sort_by(|one, other| one.0.cmp(&other.0));
    let mut corpora = Vec::new();
    let mut components = Vec::new();
    for (reference, entry) in found {
        corpora.push(exchanged(
            connection,
            entry.corpus,
            reference.clone(),
            fingerprints,
        )?);
        components.push((reference, entry.weight.map(f64::from_bits)));
    }
    Ok(Document {
        corpora,
        composite: Some(Composed {
            name: normalized(name),
            version,
            mixed,
            differs,
            components,
        }),
        external: None,
    })
}

/// La versión de corpus de fila `id`, comprobada, con el programa que la publicó.
fn exchanged(
    connection: &Connection,
    id: i64,
    reference: Reference,
    fingerprints: bool,
) -> Result<Exchanged, StoreError> {
    let mut record = rows::select(connection, id)?;
    if record.digest() != rows::digest(connection, id)? {
        return Err(corrupt("el contenido no coincide con su resumen"));
    }
    let program = record.program.clone();
    // Las huellas se quitan antes de formar el perfil, que así no se copia: sin
    // manifiesto ya se lee como retirado.
    if !fingerprints {
        record.manifest = Vec::new();
    }
    let profile = record.profile()?;
    Ok(Exchanged {
        component: Component { reference, profile },
        program,
        fingerprints,
    })
}

#[cfg(test)]
mod tests {
    //! Lo que no se puede provocar desde fuera: otra versión del programa.
    use super::*;
    use crate::import::Limits;
    use crate::profile::{Configuration, PartitionCount, ProfileBuilder};

    #[test]
    fn content_published_by_another_program_version_is_reused_and_keeps_it() {
        let limits = Limits {
            max_grapheme_bytes: 64,
            max_entries: 100,
        };
        let builder =
            ProfileBuilder::new(Configuration::default(), PartitionCount::default(), limits);
        let profile = builder.add_text(&["banana"]).unwrap().finish();
        let document = |program: &str| Document {
            corpora: vec![Exchanged {
                component: Component {
                    reference: Reference {
                        corpus: "a".into(),
                        version: 1,
                    },
                    profile: profile.clone(),
                },
                program: program.into(),
                fingerprints: true,
            }],
            composite: None,
            external: None,
        };
        let file = format!("zka-intercambio-{}.zka", std::process::id());
        let path = std::env::temp_dir().join(file);
        let _ = std::fs::remove_file(&path);
        let mut store = Store::create(&path).unwrap();
        let arrival = Arrival::default();
        store.import(&document("0.0.0-otra"), &arrival).unwrap();
        let again = store.import(&document("9.9.9"), &arrival).unwrap();
        assert!(again.corpora[0].reused);
        // La procedencia es la de quien lo publicó primero.
        let kept = store.export(Selection::Corpus("a", 1), true).unwrap();
        assert_eq!(kept, document("0.0.0-otra"));
        // Windows no borra un archivo abierto.
        drop(store);
        std::fs::remove_file(path).unwrap();
    }
}
