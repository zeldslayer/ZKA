//! Perfiles guardados en un archivo SQLite, en versiones inmutables.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use rusqlite::backup::{Backup, StepResult};
use rusqlite::{
    params, Connection, ErrorCode, OpenFlags, OptionalExtension, Transaction, TransactionBehavior,
};
use unicode_normalization::UnicodeNormalization;

mod codec;
mod composite;
mod error;
mod exchange;
mod external;
mod import;
mod record;
mod rows;
mod schema;

pub(crate) use composite::canonical_digest as composite_digest;
pub use composite::CompositeEntry;
pub use error::StoreError;
use error::{corrupt, storage, Sql};
pub use exchange::{Arrival, Imported, Published, Selection};
pub(crate) use external::digest as external_digest;
pub use external::{ExternalEntry, TableSummary};
pub use import::{Added, Publication};
pub(crate) use record::unicode;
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
        vacant_sidecars(path)?;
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
        existing(path)?;
        let store = Self::connect(path)?;
        schema::check(&store.connection)?;
        // Un árbol mal enlazado puede no terminar nunca al recorrerlo.
        schema::check_structure(&store.connection)?;
        // Después de comprobar: cambiar el diario escribe en el archivo.
        store.journal()?;
        Ok(store)
    }

    /// Convierte un almacén de la versión anterior en uno de esta: en una
    /// transacción que solo añade tablas y cambia la versión, después de
    /// comprobarlo entero. Devuelve `false` si ya era de esta versión. Si falla
    /// o se interrumpe, el archivo queda como estaba.
    pub fn migrate(path: &Path) -> Result<bool, StoreError> {
        existing(path)?;
        let mut store = Self::connect(path)?;
        if !schema::outdated(&store.connection)? {
            return Ok(false);
        }
        let unwritable = |error: StoreError| match error {
            StoreError::Storage(cause) if refuses_writing(cause.as_ref()) => StoreError::ReadOnly,
            other => other,
        };
        let transaction = store.write().map_err(unwritable)?;
        // Otra conexión puede haberlo migrado mientras se esperaba.
        if !schema::outdated(&transaction)? {
            return Ok(false);
        }
        upgrade(&transaction).map_err(unwritable)?;
        let committed = transaction.commit().sql();
        committed.map_err(unwritable)?;
        Ok(true)
    }

    /// Guarda el perfil como una versión nueva del corpus y devuelve su número.
    pub fn publish(&mut self, corpus: &str, profile: &CorpusProfile) -> Result<u32, StoreError> {
        let corpus = valid_name(corpus)?;
        let record = Record::of(profile);
        let transaction = self.write()?;
        let version = add_version(&transaction, &corpus, &record)?;
        transaction.commit().sql()?;
        Ok(version)
    }

    /// Todas las versiones, por nombre y número. Comprueba que los documentos de
    /// cada una son los de sus particiones, pero no recalcula su resumen.
    pub fn list(&self) -> Result<Vec<Entry>, StoreError> {
        let snapshot = self.connection.unchecked_transaction().sql()?;
        let mut statement = snapshot
            .prepare(
                "SELECT version.id, corpus.name, version.version, version.documents,
                    version.partitions, corpus.last_version
                 FROM version JOIN corpus ON corpus.id = version.corpus
                 ORDER BY corpus.name, version.version",
            )
            .sql()?;
        let mut versions = statement.query([]).sql()?;
        let mut sizes = snapshot
            .prepare("SELECT documents, graphemes FROM part WHERE version = ?1")
            .sql()?;
        let mut entries = Vec::new();
        while let Some(row) = versions.next().sql()? {
            let (mut documents, mut graphemes) = (0, 0);
            let id: i64 = row.get(0).sql()?;
            let mut parts = sizes.query([id]).sql()?;
            while let Some(part) = parts.next().sql()? {
                documents = add(documents, part.get(0).sql()?)?;
                graphemes = add(graphemes, part.get(1).sql()?)?;
            }
            if documents != u64::from_be_bytes(row.get(3).sql()?) {
                return Err(corrupt("los documentos no son los de las particiones"));
            }
            check_number(row.get(2).sql()?, row.get(5).sql()?)?;
            entries.push(Entry {
                corpus: row.get(1).sql()?,
                version: row.get(2).sql()?,
                documents,
                graphemes,
                partitions: row.get(4).sql()?,
            });
        }
        Ok(entries)
    }

    /// Cambia el nombre de un corpus, y con él el de todas sus versiones.
    pub fn rename(&mut self, corpus: &str, name: &str) -> Result<(), StoreError> {
        self.rename_owner("corpus", corpus, name)
    }

    /// Cambia un nombre de la tabla `owners`.
    fn rename_owner(&mut self, owners: &str, old: &str, new: &str) -> Result<(), StoreError> {
        let (old, new) = (normalized(old), valid_name(new)?);
        let transaction = self.write()?;
        let id = |name: &str| {
            let query = format!("SELECT id FROM {owners} WHERE name = ?1");
            let found = transaction.query_row(&query, [name], |row| row.get::<_, i64>(0));
            found.optional().sql()
        };
        let renamed = id(&old)?.ok_or(StoreError::UnknownProfile)?;
        if id(&new)?.is_some_and(|other| other != renamed) {
            return Err(StoreError::NameTaken);
        }
        let statement = format!("UPDATE {owners} SET name = ?2 WHERE id = ?1");
        transaction
            .execute(&statement, params![renamed, new])
            .sql()?;
        transaction.commit().sql()
    }

    /// El perfil publicado como esa versión del corpus.
    pub fn load(&self, corpus: &str, version: u32) -> Result<CorpusProfile, StoreError> {
        // Una transacción: todas las tablas se leen del mismo estado.
        let snapshot = self.connection.unchecked_transaction().sql()?;
        let id = find(&snapshot, "corpus", "version", corpus, version)?;
        if version == 0 {
            return Err(corrupt("hay una versión 0"));
        }
        profile(&snapshot, id)
    }

    /// Toda escritura es una transacción: sin confirmarla no cambia nada. Toma
    /// el bloqueo desde el principio para no tener que ampliarlo a mitad.
    fn write(&mut self) -> Result<Transaction<'_>, StoreError> {
        let behavior = TransactionBehavior::Immediate;
        self.connection.transaction_with_behavior(behavior).sql()
    }

    /// Borra una versión con sus bloques, diccionario y huellas, salvo que la
    /// use algún compuesto. Su número no se vuelve a usar. No promete un
    /// borrado irrecuperable.
    pub fn delete(&mut self, corpus: &str, version: u32) -> Result<(), StoreError> {
        let transaction = self.write()?;
        let id = find(&transaction, "corpus", "version", corpus, version)?;
        let query = "SELECT EXISTS(SELECT 1 FROM component WHERE version = ?1)";
        let used: bool = transaction.query_row(query, [id], |row| row.get(0)).sql()?;
        if used {
            return Err(StoreError::InUse);
        }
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
        let store = Self { connection };
        store.wait_when_busy(BUSY_TIMEOUT)?;
        Ok(store)
    }

    /// Comprueba la integridad de SQLite, las tablas y los nombres, y carga por
    /// completo cada perfil y cada compuesto compatibles. `Incompatible` solo se informa si todo
    /// lo demás está bien.
    pub fn verify(&self) -> Result<(), StoreError> {
        let snapshot = self.connection.unchecked_transaction().sql()?;
        schema::check(&snapshot)?;
        let mut incompatible = Ok(());
        check_content(&snapshot, &mut incompatible)?;
        external::verify(&snapshot, &mut incompatible)?;
        incompatible
    }

    /// Copia coherente del almacén en un archivo que no existe. Se escribe
    /// aparte, se verifica y solo entonces recibe su nombre.
    pub fn back_up(&self, destination: &Path) -> Result<(), StoreError> {
        if fs::symlink_metadata(destination).is_ok() {
            return Err(StoreError::AlreadyExists);
        }
        vacant_sidecars(destination)?;
        let copy = Temporary::beside(destination)?;
        {
            let mut target = Self::connect(&copy.0)?;
            let backup = Backup::new(&self.connection, &mut target.connection).sql()?;
            // Un solo paso: o está toda o no se reintenta sin fin.
            if backup.step(-1).sql()? != StepResult::Done {
                return Err(StoreError::Busy);
            }
        }
        match Self::open(&copy.0)?.verify() {
            // Lo que este programa no lee también se respalda.
            Ok(()) | Err(StoreError::Incompatible { .. }) => {}
            Err(error) => return Err(error),
        }
        copy.rename(destination)?;
        // No está hecho hasta que se abre por su nombre definitivo.
        if let Err(error) = Self::open(destination) {
            let _ = fs::remove_file(destination);
            return Err(error);
        }
        Ok(())
    }

    fn wait_when_busy(&self, timeout: Duration) -> Result<(), StoreError> {
        self.connection.busy_timeout(timeout).sql()
    }

    fn journal(&self) -> Result<(), StoreError> {
        let update =
            self.connection
                .pragma_update_and_check(None, "journal_mode", "DELETE", |_| Ok(()));
        update.sql()
    }
}

/// Hay un archivo en esa ruta que abrir.
fn existing(path: &Path) -> Result<(), StoreError> {
    let metadata = fs::metadata(path).map_err(|error| match error.kind() {
        ErrorKind::NotFound => StoreError::NotFound,
        _ => storage(error),
    })?;
    if !metadata.is_file() {
        return Err(StoreError::NotAStore);
    }
    Ok(())
}

/// Lo que se hace dentro de la transacción de migrar.
fn upgrade(connection: &Connection) -> Result<(), StoreError> {
    schema::check_previous(connection)?;
    let mut incompatible = Ok(());
    check_content(connection, &mut incompatible)?;
    // Lo que este programa no lee de un proyecto sano no impide migrarlo.
    schema::upgrade(connection)
}

/// El fallo es de no poder escribir el archivo o crear su diario.
fn refuses_writing(cause: &(dyn std::error::Error + 'static)) -> bool {
    let code = cause.downcast_ref::<rusqlite::Error>();
    matches!(
        code.and_then(rusqlite::Error::sqlite_error_code),
        Some(ErrorCode::ReadOnly | ErrorCode::CannotOpen)
    )
}

/// La integridad de SQLite, los nombres y cada perfil y compuesto, de las
/// tablas que tiene también la versión anterior. Lo dañado es un error; lo que
/// este programa no lee queda en `incompatible`.
fn check_content(
    connection: &Connection,
    incompatible: &mut Result<(), StoreError>,
) -> Result<(), StoreError> {
    schema::check_integrity(connection)?;
    let mut statement = connection
        .prepare(
            "SELECT corpus.name, corpus.last_version, version.id, version.version
             FROM corpus LEFT JOIN version ON version.corpus = corpus.id",
        )
        .sql()?;
    let mut versions = statement.query([]).sql()?;
    while let Some(row) = versions.next().sql()? {
        let name: String = row.get(0).sql()?;
        if valid_name(&name).ok() != Some(name) {
            return Err(corrupt("hay un nombre de corpus no válido"));
        }
        let id: Option<i64> = row.get(2).sql()?;
        if let Some(id) = id {
            check_number(row.get(3).sql()?, row.get(1).sql()?)?;
            match profile(connection, id) {
                Ok(_) => {}
                Err(error @ StoreError::Incompatible { .. }) => *incompatible = Err(error),
                Err(error) => return Err(error),
            }
        }
    }
    composite::verify(connection, incompatible)
}

/// El resumen canónico de ese contenido, publicado por esa versión del programa.
pub(crate) fn content_digest(profile: &CorpusProfile, program: &str) -> [u8; 32] {
    let mut record = Record::of(profile);
    record.program = program.into();
    record.digest()
}

/// Las versiones van de 1 a la última que se numeró en su corpus.
fn check_number(version: u32, last: u32) -> Result<(), StoreError> {
    (1..=last)
        .contains(&version)
        .then_some(())
        .ok_or_else(|| corrupt("hay una versión fuera de la numeración"))
}

/// Suma un conteo guardado.
fn add(total: u64, stored: [u8; 8]) -> Result<u64, StoreError> {
    total
        .checked_add(u64::from_be_bytes(stored))
        .ok_or_else(|| corrupt("los totales no caben en 64 bits"))
}

/// Añade la siguiente versión del corpus, sin confirmar la transacción.
fn add_version(connection: &Connection, corpus: &str, record: &Record) -> Result<u32, StoreError> {
    let (id, version) = next_version(connection, "corpus", "version", corpus)?;
    rows::insert(connection, id, version, record)?;
    Ok(version)
}

/// Reserva el siguiente número de versión del nombre, en la tabla de nombres
/// `owners` cuyas versiones están en `versions`. Devuelve la fila del nombre.
fn next_version(
    connection: &Connection,
    owners: &str,
    versions: &str,
    name: &str,
) -> Result<(i64, u32), StoreError> {
    let query = format!("SELECT id, last_version FROM {owners} WHERE name = ?1");
    let found = connection
        .query_row(&query, [name], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, u32>(1)?))
        })
        .optional()
        .sql()?;
    let (id, last) = match found {
        Some(found) => found,
        None => {
            let statement = format!("INSERT INTO {owners}(name, last_version) VALUES (?1, 0)");
            connection.execute(&statement, [name]).sql()?;
            (connection.last_insert_rowid(), 0)
        }
    };
    let query = format!("SELECT max(version) FROM {versions} WHERE {owners} = ?1");
    let highest: Option<u32> = connection.query_row(&query, [id], |row| row.get(0)).sql()?;
    if let Some(highest) = highest {
        check_number(highest, last)?;
    }
    let version = last
        .checked_add(1)
        .ok_or_else(|| corrupt("no quedan números de versión"))?;
    let statement = format!("UPDATE {owners} SET last_version = ?2 WHERE id = ?1");
    connection.execute(&statement, params![id, version]).sql()?;
    Ok((id, version))
}

/// Junto a `path` no hay diarios de otra base: SQLite se los aplicaría a la que
/// reciba ese nombre. No se tocan, porque pueden ser lo único que queda de ella.
fn vacant_sidecars(path: &Path) -> Result<(), StoreError> {
    for suffix in ["-journal", "-wal", "-shm"] {
        let mut sidecar = path.as_os_str().to_owned();
        sidecar.push(suffix);
        match fs::symlink_metadata(sidecar) {
            Ok(_) => return Err(StoreError::AlreadyExists),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            // Por ejemplo, un nombre demasiado largo para admitir su diario.
            Err(error) => return Err(storage(error)),
        }
    }
    Ok(())
}

/// Archivo a medio escribir, que desaparece si no llega a recibir su nombre.
struct Temporary(PathBuf);

impl Temporary {
    /// Crea un archivo vacío en el mismo directorio que `destination`.
    fn beside(destination: &Path) -> Result<Self, StoreError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = destination.parent().unwrap_or(Path::new(""));
        loop {
            let next = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!(".zka-respaldo-{}-{next}.tmp", std::process::id());
            let path = directory.join(name);
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(_) => return Ok(Self(path)),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(storage(error)),
            }
        }
    }

    /// Da al archivo su nombre definitivo sin pisar otro.
    fn rename(self, destination: &Path) -> Result<(), StoreError> {
        self.rename_with(destination, |from, to| fs::hard_link(from, to))
    }

    fn rename_with(
        self,
        destination: &Path,
        link: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
    ) -> Result<(), StoreError> {
        let taken = |error: std::io::Error| match error.kind() {
            ErrorKind::AlreadyExists => StoreError::AlreadyExists,
            _ => storage(error),
        };
        // Un enlace falla si el destino ha aparecido entretanto; `rename` no.
        match link(&self.0, destination) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => return Err(taken(error)),
            Err(_) => {}
        }
        // Sin enlaces: el nombre se reserva y solo se reemplaza ese archivo propio.
        let reserved = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination);
        drop(reserved.map_err(taken)?);
        fs::rename(&self.0, destination).map_err(|error| {
            let _ = fs::remove_file(destination);
            storage(error)
        })
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        // Con el enlace ya hecho, esto retira solo el nombre provisional.
        let _ = fs::remove_file(&self.0);
    }
}

/// El perfil de la versión de fila `id`, con todas las comprobaciones.
fn profile(connection: &Connection, id: i64) -> Result<CorpusProfile, StoreError> {
    let record = rows::select(connection, id)?;
    if record.digest() != rows::digest(connection, id)? {
        return Err(corrupt("el contenido no coincide con su resumen"));
    }
    record.profile()
}

/// Los nombres se guardan y se comparan en NFC.
fn normalized(name: &str) -> String {
    name.nfc().collect()
}

/// El nombre en NFC, si sirve para un corpus.
pub(crate) fn valid_name(name: &str) -> Result<String, StoreError> {
    let name = normalized(name);
    let fits = (1..=200).contains(&name.chars().take(201).count());
    let clean = !name.chars().any(char::is_control) && name.trim() == name;
    (fits && clean)
        .then_some(name)
        .ok_or(StoreError::InvalidName)
}

/// Fila de la versión de ese nombre; las tablas, como en [`next_version`].
fn find(
    connection: &Connection,
    owners: &str,
    versions: &str,
    name: &str,
    version: u32,
) -> Result<i64, StoreError> {
    let name = normalized(name);
    let query = format!(
        "SELECT {versions}.id FROM {versions}
         JOIN {owners} ON {owners}.id = {versions}.{owners}
         WHERE {owners}.name = ?1 AND {versions}.version = ?2"
    );
    let found = connection.query_row(&query, params![name, version], |row| row.get(0));
    found.optional().sql()?.ok_or(StoreError::UnknownProfile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::{EncodingChoice, InvalidPolicy, Limits, Options};
    use crate::profile::{Configuration, PartitionCount, ProfileBuilder};
    use crate::statistics::Family;

    fn profile() -> CorpusProfile {
        let configuration = Configuration {
            processing: Default::default(),
            families: vec![Family::Unigrams],
        };
        let limits = Limits {
            max_grapheme_bytes: 64,
            max_entries: 100,
        };
        let options = Options {
            encoding: EncodingChoice::Automatic,
            invalid: InvalidPolicy::Reject,
            max_text_bytes: 100,
        };
        ProfileBuilder::new(configuration, PartitionCount::default(), limits)
            .add_lines(&b"ab\ncd\n"[..], options)
            .unwrap()
            .finish()
    }

    /// Un almacén en un directorio propio, con una versión publicada.
    fn published(name: &str) -> (std::path::PathBuf, Store) {
        let file = format!("zka-{name}-{}.zka", std::process::id());
        let path = std::env::temp_dir().join(file);
        let _ = fs::remove_file(&path);
        let mut store = Store::create(&path).unwrap();
        store.publish("a", &profile()).unwrap();
        (path, store)
    }

    #[test]
    fn writing_while_another_connection_writes_is_busy() {
        let (path, mut one) = published("ocupado");
        let mut other = Store::open(&path).unwrap();
        other.wait_when_busy(Duration::from_millis(10)).unwrap();
        let writing = one.write().unwrap();
        let busy = |result: Result<(), StoreError>| {
            assert!(matches!(result, Err(StoreError::Busy)), "{result:?}");
        };
        busy(other.publish("a", &profile()).map(drop));
        busy(other.rename("a", "b"));
        busy(other.delete("a", 1));
        assert_eq!(other.load("a", 1).unwrap(), profile());
        drop(writing);
        assert_eq!(other.publish("a", &profile()).unwrap(), 2);
        // Windows no borra un archivo abierto.
        drop((one, other));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_full_disk_is_a_storage_failure() {
        let (path, mut store) = published("lleno");
        // SQLite no baja el límite del tamaño actual: la base ya no puede crecer.
        let full = "PRAGMA max_page_count = 1;";
        store.connection.execute_batch(full).unwrap();
        let mut failed = Ok(0);
        for number in 0..100 {
            failed = store.publish(&number.to_string(), &profile());
            if failed.is_err() {
                break;
            }
        }
        assert!(matches!(failed, Err(StoreError::Storage(_))), "{failed:?}");
        // Windows no borra un archivo abierto.
        drop(store);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn without_hard_links_the_copy_never_overwrites_another_file() {
        let directory = std::env::temp_dir().join(format!("zka-enlaces-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let destination = directory.join("destino");
        let temporary = || {
            let copy = Temporary::beside(&destination).unwrap();
            fs::write(&copy.0, b"copia").unwrap();
            copy
        };
        let unsupported = || Err(std::io::Error::from(ErrorKind::Unsupported));
        temporary()
            .rename_with(&destination, |_, _| unsupported())
            .unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"copia");
        fs::remove_file(&destination).unwrap();
        // Otro archivo aparece justo cuando el enlace falla.
        let taken = temporary().rename_with(&destination, |_, to| {
            fs::write(to, b"ajeno")?;
            unsupported()
        });
        assert!(matches!(taken, Err(StoreError::AlreadyExists)), "{taken:?}");
        assert_eq!(fs::read(&destination).unwrap(), b"ajeno");
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn an_abandoned_transaction_changes_nothing() {
        let (path, mut store) = published("abandono");
        let before = store.list().unwrap();
        let writing = store.write().unwrap();
        let record = Record::of(&profile());
        assert_eq!(add_version(&writing, "b", &record).unwrap(), 1);
        drop(writing);
        assert_eq!(store.list().unwrap(), before);
        // Windows no borra un archivo abierto.
        drop(store);
        fs::remove_file(path).unwrap();
    }

    const SAMPLE: &[u8] = include_bytes!("../../tests/data/proyecto-v2.zka");

    /// Una copia de la muestra de versión 2 en una carpeta propia.
    fn sample(name: &str) -> PathBuf {
        let folder = format!("zka-migrar-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir(&folder).unwrap();
        let path = folder.join("v2.zka");
        fs::write(&path, SAMPLE).unwrap();
        path
    }

    #[test]
    fn a_migration_interrupted_before_committing_leaves_the_file_as_it_was() {
        let path = sample("interrumpida");
        let folder = path.parent().unwrap().to_owned();
        let mut store = Store::connect(&path).unwrap();
        let writing = store.write().unwrap();
        upgrade(&writing).unwrap();
        // Como si el proceso muriese aquí: lo que hay en disco, con su diario.
        let crashed = folder.join("caida.zka");
        fs::copy(&path, &crashed).unwrap();
        let journal = folder.join("v2.zka-journal");
        if journal.exists() {
            fs::copy(journal, folder.join("caida.zka-journal")).unwrap();
        }
        drop(writing);
        drop(store);
        assert_eq!(fs::read(&path).unwrap(), SAMPLE);
        assert!(matches!(Store::open(&crashed), Err(StoreError::Outdated)));
        assert!(Store::migrate(&crashed).unwrap());
        Store::open(&crashed).unwrap().verify().unwrap();
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_migration_that_fails_halfway_leaves_the_file_as_it_was() {
        let path = sample("sin sitio");
        let mut store = Store::connect(&path).unwrap();
        // SQLite no baja el límite del tamaño actual: no caben las tablas nuevas.
        let full = "PRAGMA max_page_count = 1;";
        store.connection.execute_batch(full).unwrap();
        let writing = store.write().unwrap();
        let failed = upgrade(&writing);
        assert!(matches!(failed, Err(StoreError::Storage(_))), "{failed:?}");
        drop(writing);
        drop(store);
        assert_eq!(fs::read(&path).unwrap(), SAMPLE);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_publication_that_fails_halfway_leaves_nothing() {
        let (path, mut store) = published("fallo");
        let before = fs::read(&path).unwrap();
        let fail = "CREATE TEMP TRIGGER fail BEFORE INSERT ON main.block
             BEGIN SELECT RAISE(ABORT, 'fallo'); END;";
        store.connection.execute_batch(fail).unwrap();
        let failed = store.publish("b", &profile());
        assert!(matches!(failed, Err(StoreError::Storage(_))), "{failed:?}");
        assert_eq!(fs::read(&path).unwrap(), before);
        // Windows no borra un archivo abierto.
        drop(store);
        fs::remove_file(path).unwrap();
    }
}
