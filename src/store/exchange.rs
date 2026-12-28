//! El almacén y el formato de intercambio.

use rusqlite::Connection;

use super::error::{corrupt, Sql};
use super::{composite, find, rows, Store, StoreError};
use crate::composite::{Component, Reference};
use crate::exchange::{Composed, Document, Exchanged};

/// Qué se exporta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection<'a> {
    /// Una versión de un corpus.
    Corpus(&'a str, u32),
    /// Una versión de un compuesto, con los corpus que usa.
    Composite(&'a str, u32),
}

impl Store {
    /// Un corpus, o un compuesto con sus componentes, listo para llevarlo a
    /// otro proyecto. Sin `fingerprints` no lleva las huellas de sus documentos.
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
                    corpus: super::normalized(name),
                    version,
                };
                let corpora = vec![exchanged(&snapshot, id, reference, fingerprints)?];
                Ok(Document {
                    corpora,
                    composite: None,
                })
            }
            Selection::Composite(name, version) => composed(&snapshot, name, version, fingerprints),
        }
    }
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
            name: super::normalized(name),
            version,
            mixed,
            differs,
            components,
        }),
    })
}

/// La versión de corpus de fila `id`, comprobada, con el programa que la publicó.
fn exchanged(
    connection: &Connection,
    id: i64,
    reference: Reference,
    fingerprints: bool,
) -> Result<Exchanged, StoreError> {
    let record = rows::select(connection, id)?;
    if record.digest() != rows::digest(connection, id)? {
        return Err(corrupt("el contenido no coincide con su resumen"));
    }
    let program = record.program.clone();
    let mut profile = record.profile()?;
    if !fingerprints {
        profile = profile.without_fingerprints();
    }
    Ok(Exchanged {
        component: Component { reference, profile },
        program,
    })
}
