//! Publicar lo importado: una sola transacción, con la migración dentro si se
//! permite, de la que se puede desistir justo antes de confirmarla.

use std::path::Path;

use super::record::Record;
use super::{add_version, existing, schema, upgrade, valid_name, Sql, Store, StoreError};
use crate::profile::CorpusProfile;

/// Con qué nombre y en qué condiciones se publica.
#[derive(Debug, Clone, Copy)]
pub struct Publication<'a> {
    /// El corpus.
    pub corpus: &'a str,
    /// Tiene que ser nuevo: con alguna versión ya, es [`StoreError::NameTaken`].
    pub unused: bool,
    /// Un almacén de la versión anterior se convierte; si no, es
    /// [`StoreError::Outdated`].
    pub migrate: bool,
}

/// Lo publicado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Added {
    /// El número de la versión.
    pub version: u32,
    /// El almacén se ha convertido a esta versión.
    pub migrated: bool,
}

impl Store {
    /// El nombre se admitiría al publicar.
    pub fn check_name(name: &str) -> Result<(), StoreError> {
        valid_name(name).map(|_| ())
    }

    /// Guarda el perfil en el almacén de `path` si, ya escrito todo y antes de
    /// confirmarlo, `go` dice que sí. Si dice que no, da `None`; si no, o si
    /// algo falla, el archivo queda byte a byte como estaba. Nada llega a él
    /// hasta que se confirma: los cambios esperan en memoria.
    pub fn publish_at(
        path: &Path,
        publication: Publication<'_>,
        profile: &CorpusProfile,
        go: impl FnOnce() -> bool,
    ) -> Result<Option<Added>, StoreError> {
        let corpus = valid_name(publication.corpus)?;
        let record = Record::of(profile);
        existing(path)?;
        let outdated = schema::outdated(&Self::connect(path)?.connection)?;
        let mut store = match outdated {
            true if !publication.migrate => return Err(StoreError::Outdated),
            true => Self::connect(path)?,
            false => Self::open(path)?,
        };
        // Sin esto, lo que no cabe en memoria iría al archivo antes de confirmar,
        // y deshacerlo no lo deja igual: las páginas libres no van al diario.
        store
            .connection
            .execute_batch("PRAGMA cache_spill = OFF;")
            .sql()?;
        let transaction = store.write()?;
        // Otra conexión puede haberlo migrado mientras se esperaba.
        let migrated = schema::outdated(&transaction)?;
        if migrated {
            upgrade(&transaction)?;
        }
        if publication.unused {
            let query = "SELECT EXISTS(SELECT 1 FROM version
                 JOIN corpus ON corpus.id = version.corpus WHERE corpus.name = ?1)";
            let used: bool = transaction
                .query_row(query, [&corpus], |row| row.get(0))
                .sql()?;
            if used {
                return Err(StoreError::NameTaken);
            }
        }
        let version = add_version(&transaction, &corpus, &record)?;
        if !go() {
            return Ok(None);
        }
        transaction.commit().sql()?;
        Ok(Some(Added { version, migrated }))
    }
}

#[cfg(test)]
mod tests {
    //! Otra conexión escribiendo no se puede provocar desde fuera sin otro
    //! proceso.
    use super::*;
    use crate::profile::{Configuration, PartitionCount, ProfileBuilder};

    #[test]
    fn while_another_writes_the_store_is_busy_and_is_not_touched() {
        let folder = std::env::temp_dir().join(format!("zka-ocupado-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("p.zka");
        let mut other = Store::create(&path).unwrap();
        let limits = crate::import::Limits {
            max_grapheme_bytes: 64,
            max_entries: 10,
        };
        let configuration = Configuration {
            processing: Default::default(),
            families: vec![crate::statistics::Family::Unigrams],
        };
        let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
        let profile = builder.add_text(&["ab"]).unwrap().finish();
        let before = std::fs::read(&path).unwrap();
        let writing = other.write().unwrap();
        let publication = Publication {
            corpus: "a",
            unused: true,
            migrate: false,
        };
        let found = Store::publish_at(&path, publication, &profile, || true);
        assert!(matches!(found, Err(StoreError::Busy)), "{found:?}");
        drop(writing);
        assert_eq!(std::fs::read(&path).unwrap(), before);
        drop(other);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
