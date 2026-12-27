//! B1: el almacén de perfiles. Contrato de `docs/ENCARGO-U4B.md`.

mod common;

use common::Folder;
use rusqlite::Connection;
use zka_core::store::{Store, StoreError};

/// El error de abrir o crear, en texto.
fn failure(result: Result<Store, StoreError>) -> String {
    match result {
        Ok(_) => "sin error".into(),
        Err(error) => format!("{error:?}"),
    }
}

fn sql(path: &std::path::Path, statements: &str) {
    let connection = Connection::open(path).unwrap();
    connection.execute_batch(statements).unwrap();
}

#[test]
fn a_store_is_created_once_and_opened_only_if_it_exists() {
    let folder = Folder::new();
    let path = folder.file("mi almacén.zka");
    assert_eq!(failure(Store::open(&path)), "NotFound");
    assert_eq!(folder.names(), [""; 0], "abrir no crea");
    drop(Store::create(&path).unwrap());
    assert_eq!(folder.names(), ["mi almacén.zka"]);
    let before = std::fs::read(&path).unwrap();
    assert_eq!(failure(Store::create(&path)), "AlreadyExists");
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(failure(Store::open(&path)), "sin error");
    let header = Connection::open(&path).unwrap();
    let pragma = |name| {
        let read = |row: &rusqlite::Row| row.get::<_, i64>(0);
        header.pragma_query_value(None, name, read).unwrap()
    };
    assert_eq!(pragma("application_id"), 0x5A4B_4131);
    assert_eq!(pragma("user_version"), 1);
}

#[test]
fn a_file_that_is_not_a_store_is_rejected_and_left_alone() {
    let folder = Folder::new();
    let cases: [(&str, &[u8]); 3] = [
        ("vacío", b""),
        (
            "texto",
            b"esto no es una base de datos, por larga que sea la linea\n",
        ),
        ("corto", b"SQLite format 3\0"),
    ];
    for (name, bytes) in cases {
        let path = folder.file(name);
        std::fs::write(&path, bytes).unwrap();
        assert_eq!(failure(Store::open(&path)), "NotAStore", "{name}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}");
    }
    let foreign = folder.file("ajeno");
    sql(&foreign, "PRAGMA journal_mode=WAL; CREATE TABLE t(x);");
    let before = std::fs::read(&foreign).unwrap();
    assert_eq!(failure(Store::open(&foreign)), "NotAStore");
    assert_eq!(std::fs::read(&foreign).unwrap(), before);
    assert_eq!(failure(Store::open(folder.path())), "NotAStore");
}

#[test]
fn another_schema_version_is_incompatible() {
    let folder = Folder::new();
    let path = folder.file("a.zka");
    drop(Store::create(&path).unwrap());
    sql(&path, "PRAGMA user_version = 2;");
    assert_eq!(
        failure(Store::open(&path)),
        r#"Incompatible { what: "esquema", found: "2" }"#
    );
}

/// Una vista o un disparador ajenos podrían no terminar nunca: el esquema tiene
/// que ser exactamente el propio.
#[test]
fn a_store_with_a_changed_schema_is_corrupt() {
    let folder = Folder::new();
    for (name, change) in [
        ("tabla", "CREATE TABLE extra(x);"),
        ("vista", "CREATE VIEW extra AS SELECT 1;"),
        ("sin tabla", "DROP TABLE block;"),
    ] {
        let path = folder.file(name);
        drop(Store::create(&path).unwrap());
        sql(&path, change);
        assert!(
            failure(Store::open(&path)).starts_with("Corrupt"),
            "{name}: {}",
            failure(Store::open(&path))
        );
    }
}
