//! Perfiles guardados en un archivo SQLite, en versiones inmutables.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};

// ponytail: se retira cuando el almacén use el códec.
#[allow(dead_code)]
mod codec;
mod error;
mod schema;

pub use error::StoreError;
use error::{storage, Sql};

/// Cuánto se espera a que otra conexión suelte el almacén.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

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
