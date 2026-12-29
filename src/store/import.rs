//! Publicar lo importado: una sola transacción, con la migración dentro si se
//! permite, de la que se puede desistir justo antes de confirmarla.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use rusqlite::backup::{Backup, StepResult};
use rusqlite::{ffi, Connection, OpenFlags};

use super::record::Record;
use super::{
    add_version, check_content, existing, schema, storage, upgrade, valid_name, Sql, Store,
    StoreError, BUSY_TIMEOUT,
};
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

    /// Copia `path` en `destination`, que no existe, leyéndolo a través de
    /// SQLite: abrirlo y cerrarlo por otra vía suelta, en Linux, los bloqueos
    /// de quien lo esté escribiendo en este mismo proceso.
    pub fn copy_at(path: &Path, destination: &Path) -> Result<(), StoreError> {
        existing(path)?;
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let from = Connection::open_with_flags(Path::new(".").join(path), flags).sql()?;
        from.busy_timeout(BUSY_TIMEOUT).sql()?;
        let mut to = Connection::open(Path::new(".").join(destination)).sql()?;
        let backup = Backup::new(&from, &mut to).sql()?;
        match backup.step(-1).sql()? {
            StepResult::Done => Ok(()),
            _ => Err(StoreError::Busy),
        }
    }

    /// El almacén de `path` quedó a medias: un proceso murió escribiendo y
    /// junto a él hay un diario que SQLite tiene que deshacer antes de leerlo.
    /// Mirarlo no lo cambia. Si otro lo está usando se espera lo de siempre y,
    /// si no lo suelta, es [`StoreError::Busy`].
    pub fn interrupted_at(path: &Path) -> Result<bool, StoreError> {
        existing(path)?;
        let deadline = Instant::now() + BUSY_TIMEOUT;
        loop {
            match probe(path) {
                Err(StoreError::Busy) if Instant::now() < deadline => {
                    sleep(Duration::from_millis(20));
                }
                found => return found,
            }
        }
    }

    /// Deshace lo que quedó a medias y verifica lo que queda. Con otro
    /// escribiendo no se toca nada: es [`StoreError::Busy`].
    pub fn recover_at(path: &Path) -> Result<(), StoreError> {
        if !Self::interrupted_at(path)? {
            return Ok(());
        }
        // La primera lectura de una conexión que puede escribir lo deshace.
        let store = Self::connect(path)?;
        match schema::outdated(&store.connection)? {
            false => match store.verify() {
                Err(StoreError::Incompatible { .. }) => Ok(()),
                found => found,
            },
            true => {
                let snapshot = store.connection.unchecked_transaction().sql()?;
                schema::check_previous(&snapshot)?;
                check_content(&snapshot, &mut Ok(()))
            }
        }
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

/// Como [`Store::interrupted_at`], sin esperar.
fn probe(path: &Path) -> Result<bool, StoreError> {
    let from = Path::new(".").join(path);
    let open = |flags| {
        let connection =
            Connection::open_with_flags(&from, flags | OpenFlags::SQLITE_OPEN_NO_MUTEX).sql()?;
        connection.busy_timeout(Duration::ZERO).sql()?;
        Ok::<_, StoreError>(connection)
    };
    // Sin poder escribir, SQLite no deshace nada: dice que habría que hacerlo.
    let reading = open(OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let read = reading.query_row("PRAGMA schema_version", [], |_| Ok(()));
    if let Err(rusqlite::Error::SqliteFailure(failure, _)) = &read {
        if failure.extended_code.get() == ffi::SQLITE_READONLY_ROLLBACK {
            return Ok(true);
        }
    }
    read.sql()?;
    drop(reading);
    let mut journal = from.clone().into_os_string();
    journal.push("-journal");
    if !Path::new(&journal).exists() {
        return Ok(false);
    }
    // Hay diario y no hay que deshacerlo: o es de quien escribe ahora, o se
    // quedó antes de llegar a la base.
    let writing = open(OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    match writing.execute_batch("BEGIN IMMEDIATE; ROLLBACK;").sql() {
        Err(StoreError::Busy) => Err(StoreError::Busy),
        // En un archivo que no se puede escribir no escribe nadie.
        _ => Ok(false),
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
