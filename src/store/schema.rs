//! Tablas del almacén y comprobación de la cabecera de un archivo.
//!
//! Los conteos de 64 bits son BLOB de 8 bytes big-endian.

use rusqlite::Connection;

use super::error::{corrupt, Sql, StoreError};

const APPLICATION_ID: i64 = 0x5A4B_4131;
const USER_VERSION: i64 = 2;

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

/// Escribe en un archivo vacío la cabecera y las tablas, en una transacción.
pub(super) fn create(connection: &Connection) -> Result<(), StoreError> {
    let script = format!(
        "BEGIN;
         PRAGMA application_id = {APPLICATION_ID};
         PRAGMA user_version = {USER_VERSION};
         {TABLES}
         COMMIT;"
    );
    connection.execute_batch(&script).sql()
}

/// El archivo es un almacén de esta versión y tiene exactamente sus tablas: una
/// vista o un disparador ajenos podrían no terminar nunca.
pub(super) fn check(connection: &Connection) -> Result<(), StoreError> {
    if pragma(connection, "application_id")? != APPLICATION_ID {
        return Err(StoreError::NotAStore);
    }
    let found = pragma(connection, "user_version")?;
    if found != USER_VERSION {
        return Err(StoreError::Incompatible {
            what: "esquema",
            found: found.to_string(),
        });
    }
    let own = Connection::open_in_memory().sql()?;
    own.execute_batch(TABLES).sql()?;
    if definitions(connection)? != definitions(&own)? {
        return Err(corrupt("las tablas no son las del almacén"));
    }
    Ok(())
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
