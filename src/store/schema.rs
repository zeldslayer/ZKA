//! Tablas del almacén y comprobación de la cabecera de un archivo.
//!
//! Los conteos de 64 bits son BLOB de 8 bytes big-endian.

use rusqlite::Connection;

use super::error::{corrupt, Sql, StoreError};

const APPLICATION_ID: i64 = 0x5A4B_4131;
const USER_VERSION: i64 = 3;
/// La anterior, sin las tablas externas, que se puede migrar.
const PREVIOUS_VERSION: i64 = 2;

// Las de compuestos van primero: SQLite reparte las páginas en este orden y,
// vacías al final del archivo, un recorte no se notaría.
const TABLES: &str = "
CREATE TABLE composite(
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    last_version INTEGER NOT NULL
) STRICT;
CREATE TABLE composite_version(
    id INTEGER PRIMARY KEY,
    composite INTEGER NOT NULL REFERENCES composite,
    version INTEGER NOT NULL,
    mixed INTEGER NOT NULL,
    different_rules INTEGER NOT NULL,
    digest BLOB NOT NULL,
    UNIQUE(composite, version)
) STRICT;
CREATE TABLE component(
    composite_version INTEGER NOT NULL REFERENCES composite_version ON DELETE CASCADE,
    version INTEGER NOT NULL REFERENCES version,
    weight BLOB,
    PRIMARY KEY(composite_version, version)
) STRICT, WITHOUT ROWID;
CREATE TABLE corpus(
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    last_version INTEGER NOT NULL
) STRICT;
CREATE TABLE version(
    id INTEGER PRIMARY KEY,
    corpus INTEGER NOT NULL REFERENCES corpus,
    version INTEGER NOT NULL,
    scheme TEXT NOT NULL,
    unicode TEXT NOT NULL,
    codec INTEGER NOT NULL,
    program TEXT NOT NULL,
    partitions INTEGER NOT NULL,
    documents BLOB NOT NULL,
    byte_order_marks BLOB NOT NULL,
    line_endings_changed BLOB NOT NULL,
    composition_changed BLOB NOT NULL,
    repaired_documents BLOB NOT NULL,
    replacements BLOB NOT NULL,
    files BLOB NOT NULL,
    lines BLOB NOT NULL,
    texts BLOB NOT NULL,
    empty_lines BLOB NOT NULL,
    digest BLOB NOT NULL,
    UNIQUE(corpus, version)
) STRICT;
CREATE TABLE rule(
    version INTEGER NOT NULL REFERENCES version ON DELETE CASCADE,
    grapheme TEXT NOT NULL,
    action INTEGER NOT NULL,
    PRIMARY KEY(version, grapheme)
) STRICT, WITHOUT ROWID;
CREATE TABLE family(
    version INTEGER NOT NULL REFERENCES version ON DELETE CASCADE,
    position INTEGER NOT NULL,
    kind INTEGER NOT NULL,
    between_graphemes BLOB NOT NULL,
    PRIMARY KEY(version, position)
) STRICT, WITHOUT ROWID;
CREATE TABLE encoding(
    version INTEGER NOT NULL REFERENCES version ON DELETE CASCADE,
    encoding INTEGER NOT NULL,
    documents BLOB NOT NULL,
    PRIMARY KEY(version, encoding)
) STRICT, WITHOUT ROWID;
CREATE TABLE invisible(
    version INTEGER NOT NULL REFERENCES version ON DELETE CASCADE,
    character INTEGER NOT NULL,
    occurrences BLOB NOT NULL,
    PRIMARY KEY(version, character)
) STRICT, WITHOUT ROWID;
CREATE TABLE manifest(
    version INTEGER NOT NULL REFERENCES version ON DELETE CASCADE,
    fingerprint BLOB NOT NULL,
    copies BLOB NOT NULL,
    PRIMARY KEY(version, fingerprint)
) STRICT, WITHOUT ROWID;
CREATE TABLE grapheme(
    version INTEGER NOT NULL REFERENCES version ON DELETE CASCADE,
    id INTEGER NOT NULL,
    grapheme TEXT NOT NULL,
    PRIMARY KEY(version, id)
) STRICT, WITHOUT ROWID;
CREATE TABLE part(
    version INTEGER NOT NULL REFERENCES version ON DELETE CASCADE,
    partition INTEGER NOT NULL,
    documents BLOB NOT NULL,
    unique_documents BLOB NOT NULL,
    graphemes BLOB NOT NULL,
    PRIMARY KEY(version, partition)
) STRICT, WITHOUT ROWID;
CREATE TABLE block(
    version INTEGER NOT NULL,
    partition INTEGER NOT NULL,
    family INTEGER NOT NULL,
    windows BLOB NOT NULL,
    entries BLOB NOT NULL,
    PRIMARY KEY(version, partition, family),
    FOREIGN KEY(version, partition) REFERENCES part ON DELETE CASCADE
) STRICT, WITHOUT ROWID;
";

// Lo que añade la versión 3.
const EXTERNAL_TABLES: &str = "
CREATE TABLE external(
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    last_version INTEGER NOT NULL
) STRICT;
CREATE TABLE external_version(
    id INTEGER PRIMARY KEY,
    external INTEGER NOT NULL REFERENCES external,
    version INTEGER NOT NULL,
    unicode TEXT NOT NULL,
    source TEXT,
    digest BLOB NOT NULL,
    UNIQUE(external, version)
) STRICT;
CREATE TABLE external_table(
    external_version INTEGER NOT NULL REFERENCES external_version ON DELETE CASCADE,
    position INTEGER NOT NULL,
    kind INTEGER NOT NULL,
    between_graphemes BLOB NOT NULL,
    percentages INTEGER NOT NULL,
    complete INTEGER NOT NULL,
    total BLOB,
    PRIMARY KEY(external_version, position)
) STRICT, WITHOUT ROWID;
CREATE TABLE external_row(
    external_version INTEGER NOT NULL,
    position INTEGER NOT NULL,
    first TEXT NOT NULL,
    second TEXT NOT NULL,
    third TEXT NOT NULL,
    value BLOB NOT NULL,
    PRIMARY KEY(external_version, position, first, second, third),
    FOREIGN KEY(external_version, position) REFERENCES external_table ON DELETE CASCADE
) STRICT, WITHOUT ROWID;
";

/// Escribe en un archivo vacío la cabecera y las tablas, en una transacción.
pub(super) fn create(connection: &Connection) -> Result<(), StoreError> {
    let script = format!(
        "BEGIN;
         PRAGMA application_id = {APPLICATION_ID};
         PRAGMA user_version = {USER_VERSION};
         {EXTERNAL_TABLES}
         {TABLES}
         COMMIT;"
    );
    connection.execute_batch(&script).sql()
}

/// El archivo es un almacén de esta versión y tiene exactamente sus tablas: una
/// vista o un disparador ajenos podrían no terminar nunca. Uno de la versión
/// anterior es `Outdated`, sin mirar más.
pub(super) fn check(connection: &Connection) -> Result<(), StoreError> {
    if outdated(connection)? {
        return Err(StoreError::Outdated);
    }
    same_tables(connection, &[EXTERNAL_TABLES, TABLES])
}

/// Es un almacén de la versión anterior; `false` si es de esta. Cualquier otra
/// cosa es un error.
pub(super) fn outdated(connection: &Connection) -> Result<bool, StoreError> {
    if pragma(connection, "application_id")? != APPLICATION_ID {
        return Err(StoreError::NotAStore);
    }
    match pragma(connection, "user_version")? {
        USER_VERSION => Ok(false),
        PREVIOUS_VERSION => Ok(true),
        found => Err(StoreError::Incompatible {
            what: "esquema",
            found: found.to_string(),
        }),
    }
}

/// Las tablas de un almacén de la versión anterior son las suyas.
pub(super) fn check_previous(connection: &Connection) -> Result<(), StoreError> {
    same_tables(connection, &[TABLES])
}

fn same_tables(connection: &Connection, scripts: &[&str]) -> Result<(), StoreError> {
    let own = Connection::open_in_memory().sql()?;
    for script in scripts {
        own.execute_batch(script).sql()?;
    }
    if definitions(connection)? != definitions(&own)? {
        return Err(corrupt("las tablas no son las del almacén"));
    }
    Ok(())
}

/// Añade las tablas y cambia la versión. La transacción es de quien llama.
pub(super) fn upgrade(connection: &Connection) -> Result<(), StoreError> {
    let script = format!("{EXTERNAL_TABLES} PRAGMA user_version = {USER_VERSION};");
    connection.execute_batch(&script).sql()
}

/// Los árboles de páginas están bien formados. No compara índices con tablas.
pub(super) fn check_structure(connection: &Connection) -> Result<(), StoreError> {
    report(connection, "PRAGMA quick_check(1)")
}

/// El informe de una comprobación de SQLite, que es `ok` si no halla nada.
fn report(connection: &Connection, pragma: &str) -> Result<(), StoreError> {
    let report: String = connection.query_row(pragma, [], |row| row.get(0)).sql()?;
    if report != "ok" {
        return Err(corrupt(report));
    }
    Ok(())
}

/// Páginas, índices y claves ajenas, según SQLite.
pub(super) fn check_integrity(connection: &Connection) -> Result<(), StoreError> {
    report(connection, "PRAGMA integrity_check(1)")?;
    let mut orphans = connection.prepare("PRAGMA foreign_key_check").sql()?;
    if orphans.exists([]).sql()? {
        return Err(corrupt("hay filas sin la fila de la que dependen"));
    }
    Ok(())
}

fn pragma(connection: &Connection, name: &str) -> Result<i64, StoreError> {
    connection
        .pragma_query_value(None, name, |row| row.get(0))
        .sql()
}

type Definition = (String, String, Option<String>);

fn definitions(connection: &Connection) -> Result<Vec<Definition>, StoreError> {
    let query = "SELECT type, name, sql FROM sqlite_schema ORDER BY name";
    let mut statement = connection.prepare(query).sql()?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)));
    let mut definitions = Vec::new();
    for row in rows.sql()? {
        definitions.push(row.sql()?);
    }
    Ok(definitions)
}
