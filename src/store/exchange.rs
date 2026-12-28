//! El almacén y el formato de intercambio.

use rusqlite::Connection;

use super::error::{corrupt, Sql};
use super::{find, rows, Store, StoreError};
use crate::composite::{Component, Reference};
use crate::exchange::{Document, Exchanged};

/// Qué se exporta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection<'a> {
    /// Una versión de un corpus.
    Corpus(&'a str, u32),
}

impl Store {
    /// Un corpus listo para llevarlo a otro proyecto. Sin `fingerprints` no
    /// lleva las huellas de sus documentos.
    pub fn export(
        &self,
        selection: Selection<'_>,
        fingerprints: bool,
    ) -> Result<Document, StoreError> {
        let snapshot = self.connection.unchecked_transaction().sql()?;
        let Selection::Corpus(name, version) = selection;
        let id = find(&snapshot, "corpus", "version", name, version)?;
        let reference = Reference {
            corpus: super::normalized(name),
            version,
        };
        let corpora = vec![exchanged(&snapshot, id, reference, fingerprints)?];
        Ok(Document { corpora })
    }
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
