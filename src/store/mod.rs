//! Perfiles guardados en un archivo SQLite, en versiones inmutables.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

use rusqlite::{
    params, Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior,
};
use unicode_normalization::UnicodeNormalization;

mod codec;
mod error;
mod record;
mod rows;
mod schema;

pub use error::StoreError;
use error::{corrupt, storage, Sql};
use record::Record;

use crate::profile::CorpusProfile;

/// Cuánto se espera a que otra conexión suelte el almacén.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Una versión guardada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Nombre del corpus.
    pub corpus: String,
    /// Número de la versión, desde 1.
    pub version: u32,
    /// Documentos, con multiplicidad.
    pub documents: u64,
    /// Grafemas procesados (N).
    pub graphemes: u64,
    /// Particiones en que se reparten los documentos (K).
    pub partitions: u32,
}

/// Un almacén abierto: una conexión SQLite.
pub struct Store {
    connection: Connection,
}

impl Store {
    /// Crea un almacén vacío en un archivo que no existe.
    pub fn create(path: &Path) -> Result<Self, StoreError> {
        // Reservar el nombre así no puede pisar un archivo aparecido entretanto.
        let reserved = OpenOptions::new().write(true).create_new(true).open(path);
        reserved.map_err(|error| match error.kind() {
            ErrorKind::AlreadyExists => StoreError::AlreadyExists,
            _ => storage(error),
        })?;
        let created = Self::connect(path).and_then(|store| {
            store.journal()?;
            schema::create(&store.connection)?;
            Ok(store)
        });
        if created.is_err() {
            let _ = fs::remove_file(path);
        }
        created
    }

    /// Abre un almacén que ya existe. Nunca lo crea.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let metadata = fs::metadata(path).map_err(|error| match error.kind() {
            ErrorKind::NotFound => StoreError::NotFound,
            _ => storage(error),
        })?;
        if !metadata.is_file() {
            return Err(StoreError::NotAStore);
        }
        let store = Self::connect(path)?;
        schema::check(&store.connection)?;
        // Después de comprobar: cambiar el diario escribe en el archivo.
        store.journal()?;
        Ok(store)
    }

    /// Guarda el perfil como una versión nueva del corpus y devuelve su número.
    pub fn publish(&mut self, corpus: &str, profile: &CorpusProfile) -> Result<u32, StoreError> {
        let corpus = valid_name(corpus)?;
        let record = Record::of(profile);
        let behavior = TransactionBehavior::Immediate;
        let transaction = self.connection.transaction_with_behavior(behavior).sql()?;
        let found = transaction
            .query_row(
                "SELECT id, last_version FROM corpus WHERE name = ?1",
                [&corpus],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, u32>(1)?)),
            )
            .optional()
            .sql()?;
        let (id, last) = match found {
            Some(found) => found,
            None => {
                let statement = "INSERT INTO corpus(name, last_version) VALUES (?1, 0)";
                transaction.execute(statement, [&corpus]).sql()?;
                (transaction.last_insert_rowid(), 0)
            }
        };
        let version = last
            .checked_add(1)
            .ok_or_else(|| corrupt("no quedan números de versión"))?;
        let statement = "UPDATE corpus SET last_version = ?2 WHERE id = ?1";
        transaction.execute(statement, params![id, version]).sql()?;
        rows::insert(&transaction, id, version, &record)?;
        transaction.commit().sql()?;
        Ok(version)
    }

    /// Todas las versiones, por nombre y número.
    pub fn list(&self) -> Result<Vec<Entry>, StoreError> {
        let snapshot = self.connection.unchecked_transaction().sql()?;
        let mut statement = snapshot
            .prepare(
                "SELECT version.id, corpus.name, version.version, version.documents,
                    version.partitions
                 FROM version JOIN corpus ON corpus.id = version.corpus
                 ORDER BY corpus.name, version.version",
            )
            .sql()?;
        let mut versions = statement.query([]).sql()?;
        let mut sizes = snapshot
            .prepare("SELECT graphemes FROM part WHERE version = ?1")
            .sql()?;
        let mut entries = Vec::new();
        while let Some(row) = versions.next().sql()? {
            let mut graphemes = 0_u64;
            let id: i64 = row.get(0).sql()?;
            let mut parts = sizes.query([id]).sql()?;
            while let Some(part) = parts.next().sql()? {
                graphemes = graphemes
                    .checked_add(u64::from_be_bytes(part.get(0).sql()?))
                    .ok_or_else(|| corrupt("los totales no caben en 64 bits"))?;
            }
            entries.push(Entry {
                corpus: row.get(1).sql()?,
                version: row.get(2).sql()?,
                documents: u64::from_be_bytes(row.get(3).sql()?),
                graphemes,
                partitions: row.get(4).sql()?,
            });
        }
        Ok(entries)
    }

    /// Cambia el nombre de un corpus, y con él el de todas sus versiones.
    pub fn rename(&mut self, corpus: &str, name: &str) -> Result<(), StoreError> {
        let (corpus, name) = (normalized(corpus), valid_name(name)?);
        let transaction = self.write()?;
        let id = |name: &str| {
            let query = "SELECT id FROM corpus WHERE name = ?1";
            let found = transaction.query_row(query, [name], |row| row.get::<_, i64>(0));
            found.optional().sql()
        };
        let renamed = id(&corpus)?.ok_or(StoreError::UnknownProfile)?;
        if id(&name)?.is_some_and(|other| other != renamed) {
            return Err(StoreError::NameTaken);
        }
        let statement = "UPDATE corpus SET name = ?2 WHERE id = ?1";
        transaction
            .execute(statement, params![renamed, name])
            .sql()?;
        transaction.commit().sql()
    }

    /// El perfil publicado como esa versión del corpus.
    pub fn load(&self, corpus: &str, version: u32) -> Result<CorpusProfile, StoreError> {
        // Una transacción: todas las tablas se leen del mismo estado.
        let snapshot = self.connection.unchecked_transaction().sql()?;
        let id = find(&snapshot, corpus, version)?;
        let record = rows::select(&snapshot, id)?;
        record.check_versions()?;
        if record.digest() != rows::digest(&snapshot, id)? {
            return Err(corrupt("el contenido no coincide con su resumen"));
        }
        record.profile()
    }

    /// Toda escritura es una transacción: sin confirmarla no cambia nada. Toma
    /// el bloqueo desde el principio para no tener que ampliarlo a mitad.
    fn write(&mut self) -> Result<Transaction<'_>, StoreError> {
        let behavior = TransactionBehavior::Immediate;
        self.connection.transaction_with_behavior(behavior).sql()
    }

    /// Borra una versión con sus bloques, diccionario y huellas. Su número no
    /// se vuelve a usar. No promete un borrado irrecuperable.
    pub fn delete(&mut self, corpus: &str, version: u32) -> Result<(), StoreError> {
        let transaction = self.write()?;
        let id = find(&transaction, corpus, version)?;
        // Las demás tablas caen en cascada.
        let statement = "DELETE FROM version WHERE id = ?1";
        transaction.execute(statement, [id]).sql()?;
        transaction.commit().sql()
    }

    fn connect(path: &Path) -> Result<Self, StoreError> {
        // Sin `SQLITE_OPEN_URI` y con `./` delante, el nombre es siempre una ruta.
        let path = Path::new(".").join(path);
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let connection = Connection::open_with_flags(path, flags).sql()?;
        connection.busy_timeout(BUSY_TIMEOUT).sql()?;
        for (name, value) in [
            ("synchronous", "FULL"),
            ("foreign_keys", "ON"),
            ("trusted_schema", "OFF"),
            ("secure_delete", "ON"),
            ("cell_size_check", "ON"),
        ] {
            let pragma = format!("PRAGMA {name} = {value};");
            connection.execute_batch(&pragma).sql()?;
        }
        Ok(Self { connection })
    }

    fn journal(&self) -> Result<(), StoreError> {
        let update =
            self.connection
                .pragma_update_and_check(None, "journal_mode", "DELETE", |_| Ok(()));
        update.sql()
    }
}

/// Los nombres se guardan y se comparan en NFC.
fn normalized(name: &str) -> String {
    name.nfc().collect()
}

/// El nombre en NFC, si sirve para un corpus.
fn valid_name(name: &str) -> Result<String, StoreError> {
    let name = normalized(name);
    let fits = (1..=200).contains(&name.chars().take(201).count());
    let clean = !name.chars().any(char::is_control) && name.trim() == name;
    (fits && clean)
        .then_some(name)
        .ok_or(StoreError::InvalidName)
}

/// Fila de la versión.
fn find(connection: &Connection, corpus: &str, version: u32) -> Result<i64, StoreError> {
    let corpus = normalized(corpus);
    let query = "SELECT version.id FROM version JOIN corpus ON corpus.id = version.corpus
         WHERE corpus.name = ?1 AND version.version = ?2";
    let found = connection.query_row(query, params![corpus, version], |row| row.get(0));
    found.optional().sql()?.ok_or(StoreError::UnknownProfile)
}
