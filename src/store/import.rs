//! Publicar lo importado: una sola transacción, con la migración dentro si se
//! permite, de la que se puede desistir justo antes de confirmarla.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use rusqlite::Connection;

use super::record::Record;
use super::{add_version, existing, schema, storage, upgrade, valid_name, Sql, Store, StoreError};
use crate::files::{Destination, Draft, WriteError};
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
    /// hasta que se confirma: los cambios esperan en memoria. Y antes de
    /// confirmar se comprueba que lo que crece cabe en el disco.
    pub fn publish_at(
        path: &Path,
        publication: Publication<'_>,
        profile: &CorpusProfile,
        go: impl FnOnce() -> bool,
    ) -> Result<Option<Added>, StoreError> {
        Self::publish_in(path, publication, profile, go, room)
    }

    /// `room` dice si caben esos bytes junto al archivo.
    fn publish_in(
        path: &Path,
        publication: Publication<'_>,
        profile: &CorpusProfile,
        go: impl FnOnce() -> bool,
        room: impl FnOnce(&Path, u64) -> io::Result<()>,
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
        let before = size(&transaction)?;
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
        // Las páginas libres que se reutilizan no van al diario: si faltara
        // sitio al confirmar, lo ya escrito en ellas no se desharía.
        let growth = size(&transaction)?.saturating_sub(before);
        room(path, growth).map_err(storage)?;
        if !go() {
            return Ok(None);
        }
        transaction.commit().sql()?;
        Ok(Some(Added { version, migrated }))
    }
}

/// Lo que ocupa la base, con lo que aún no está confirmado.
fn size(connection: &Connection) -> Result<u64, StoreError> {
    let query = "SELECT page_count * page_size FROM pragma_page_count, pragma_page_size";
    let bytes: i64 = connection.query_row(query, [], |row| row.get(0)).sql()?;
    Ok(u64::try_from(bytes).unwrap_or_default())
}

/// Escribe esos bytes en un archivo aparte, que se borra: si caben, hay sitio
/// para que la base crezca.
fn room(path: &Path, bytes: u64) -> io::Result<()> {
    if bytes == 0 {
        return Ok(());
    }
    let destination = Destination {
        path,
        overwrite: true,
        keep: None,
    };
    let draft = Draft::beside(destination).map_err(|error| match error {
        WriteError::Failed(_, error) => error,
        _ => io::Error::from(io::ErrorKind::Other),
    })?;
    let mut file = File::create(draft.path("sitio"))?;
    io::copy(&mut io::repeat(0).take(bytes), &mut file)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    //! Otra conexión escribiendo no se puede provocar desde fuera sin otro
    //! proceso.
    use super::*;
    use crate::profile::{Configuration, PartitionCount, ProfileBuilder};

    /// Con el disco lleno al confirmar, las páginas libres ya escritas no se
    /// deshacen: hay que saber antes que lo que crece cabe.
    #[test]
    fn without_room_to_grow_nothing_is_written() {
        let folder = std::env::temp_dir().join(format!("zka-sitio-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("p.zka");
        let limits = crate::import::Limits {
            max_grapheme_bytes: 64,
            max_entries: 100_000,
        };
        let configuration = Configuration {
            processing: Default::default(),
            families: vec![crate::statistics::Family::Unigrams],
        };
        let large: String = ('\u{4e00}'..).take(20_000).collect();
        let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
        let profile = builder.add_text(&[&large]).unwrap().finish();
        Store::create(&path).unwrap();
        let before = std::fs::read(&path).unwrap();
        let publication = Publication {
            corpus: "a",
            unused: true,
            migrate: false,
        };
        let mut asked = 0;
        let found = Store::publish_in(
            &path,
            publication,
            &profile,
            || panic!("sin sitio no se llega a confirmar"),
            |_, bytes| {
                asked = bytes;
                Err(std::io::Error::from(std::io::ErrorKind::StorageFull))
            },
        );
        assert!(matches!(found, Err(StoreError::Storage(_))), "{found:?}");
        assert_eq!(std::fs::read(&path).unwrap(), before);
        // Se pide lo que va a crecer el archivo.
        let added = Store::publish_at(&path, publication, &profile, || true);
        assert!(added.unwrap().is_some());
        let grown = std::fs::metadata(&path).unwrap().len() - before.len() as u64;
        assert_eq!(asked, grown);
        let left: Vec<_> = std::fs::read_dir(&folder).unwrap().collect();
        assert_eq!(left.len(), 1);
        std::fs::remove_dir_all(folder).unwrap();
    }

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
