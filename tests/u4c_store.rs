//! Correcciones de la revisión de U4. Contrato de `docs/ENCARGO-U4C.md`.

// Cada binario de pruebas usa solo parte de la ayuda común.
#[allow(dead_code)]
mod common;

use common::Folder;
use rusqlite::Connection;
use zka_core::import::{EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::{Store, StoreError};

/// Un documento por línea.
fn lines(text: &str) -> CorpusProfile {
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams],
    };
    let limits = Limits {
        max_grapheme_bytes: 64,
        max_entries: 1 << 16,
    };
    let options = Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Reject,
        max_text_bytes: 1 << 20,
    };
    ProfileBuilder::new(configuration, PartitionCount::default(), limits)
        .add_lines(text.as_bytes(), options)
        .unwrap()
        .finish()
}

fn sql(path: &std::path::Path, statements: &str) {
    let connection = Connection::open(path).unwrap();
    connection.execute_batch(statements).unwrap();
}

/// El error, en texto, o `correcto`.
fn said<T>(result: Result<T, StoreError>) -> String {
    match result {
        Ok(_) => "correcto".into(),
        Err(error) => format!("{error:?}"),
    }
}

fn number(bytes: &[u8], at: usize, width: usize) -> usize {
    bytes[at..at + width]
        .iter()
        .fold(0, |value, byte| value << 8 | usize::from(*byte))
}

/// Hace que dos punteros de una página interior lleven a la misma página.
#[test]
fn a_tree_with_a_repeated_child_is_corrupt_on_open() {
    let folder = Folder::new();
    let path = folder.file("a.zka");
    let text: String = (0..2000).map(|line| format!("{line}\n")).collect();
    let mut store = Store::create(&path).unwrap();
    store.publish("a", &lines(&text)).unwrap();
    drop(store);
    let mut bytes = std::fs::read(&path).unwrap();
    let page = number(&bytes, 16, 2);
    // Una página interior de índice (tipo 2), como las de las tablas sin `rowid`.
    let start = (page..bytes.len())
        .step_by(page)
        .find(|start| bytes[*start] == 2 && number(&bytes, start + 3, 2) > 0)
        .unwrap();
    let first_cell = start + number(&bytes, start + 12, 2);
    let child: [u8; 4] = bytes[first_cell..first_cell + 4].try_into().unwrap();
    // El puntero de la derecha pasa a repetir el hijo de la primera celda.
    bytes[start + 8..start + 12].copy_from_slice(&child);
    std::fs::write(&path, bytes).unwrap();
    let found = said(Store::open(&path));
    assert!(found.starts_with("Corrupt"), "{found}");
}

/// Un diario huérfano se aplicaría a la base que reciba ese nombre.
#[test]
fn a_destination_with_a_leftover_journal_is_taken() {
    let folder = Folder::new();
    let mut store = Store::create(&folder.file("a.zka")).unwrap();
    store.publish("a", &lines("ab\n")).unwrap();
    for suffix in ["-journal", "-wal", "-shm"] {
        let destination = folder.file("b.zka");
        let leftover = folder.file(&format!("b.zka{suffix}"));
        std::fs::write(&leftover, b"resto").unwrap();
        assert_eq!(
            said(Store::create(&destination)),
            "AlreadyExists",
            "{suffix}"
        );
        assert_eq!(
            said(store.back_up(&destination)),
            "AlreadyExists",
            "{suffix}"
        );
        assert_eq!(std::fs::read(&leftover).unwrap(), b"resto", "{suffix}");
        let expected = ["a.zka".to_owned(), format!("b.zka{suffix}")];
        assert_eq!(folder.names(), expected, "{suffix}");
        std::fs::remove_file(leftover).unwrap();
    }
}

/// Un almacén con las versiones 1 y 2 de `a`, cerrado.
fn two_versions(folder: &Folder) -> std::path::PathBuf {
    let path = folder.file("a.zka");
    let mut store = Store::create(&path).unwrap();
    for text in ["ab\n", "cd\n"] {
        store.publish("a", &lines(text)).unwrap();
    }
    path
}

#[test]
fn a_backup_copies_versions_that_this_program_cannot_read() {
    let folder = Folder::new();
    let path = two_versions(&folder);
    // Otro códec y, como cabe esperar de él, otra forma en sus filas.
    sql(
        &path,
        "UPDATE version SET codec = 2 WHERE version = 1;
         UPDATE manifest SET fingerprint = x'00' WHERE version =
            (SELECT id FROM version WHERE version = 1);",
    );
    let store = Store::open(&path).unwrap();
    assert!(said(store.load("a", 1)).starts_with("Incompatible"));
    assert!(said(store.verify()).starts_with("Incompatible"));
    let copy = folder.file("copia.zka");
    assert_eq!(said(store.back_up(&copy)), "correcto");
    let restored = Store::open(&copy).unwrap();
    assert!(said(restored.load("a", 1)).starts_with("Incompatible"));
    assert_eq!(restored.load("a", 2).unwrap(), lines("cd\n"));
}

#[test]
fn a_corrupt_version_prevails_over_an_incompatible_one() {
    for (incompatible, corrupt) in [(1, 2), (2, 1)] {
        let folder = Folder::new();
        let path = two_versions(&folder);
        sql(
            &path,
            &format!(
                "UPDATE version SET codec = 2 WHERE version = {incompatible};
                 UPDATE version SET digest = zeroblob(32) WHERE version = {corrupt};"
            ),
        );
        let store = Store::open(&path).unwrap();
        let found = said(store.verify());
        assert!(found.starts_with("Corrupt"), "{incompatible}: {found}");
        let found = said(store.back_up(&folder.file("copia.zka")));
        assert!(found.starts_with("Corrupt"), "{incompatible}: {found}");
        assert_eq!(folder.names(), ["a.zka"]);
    }
}

#[test]
fn list_checks_the_documents_against_the_partitions() {
    for change in [
        "UPDATE version SET documents = x'0000000000000009' WHERE version = 1",
        "UPDATE part SET documents = x'0000000000000009' WHERE version =
            (SELECT id FROM version WHERE version = 2)",
        "UPDATE part SET documents = x'ffffffffffffffff'",
    ] {
        let folder = Folder::new();
        let path = two_versions(&folder);
        sql(&path, change);
        let found = said(Store::open(&path).unwrap().list());
        assert!(found.starts_with("Corrupt"), "{change}: {found}");
    }
}

#[test]
fn a_version_zero_is_corrupt() {
    let folder = Folder::new();
    let path = two_versions(&folder);
    sql(&path, "UPDATE version SET version = 0 WHERE version = 1");
    let store = Store::open(&path).unwrap();
    for (operation, found) in [
        ("cargar", said(store.load("a", 0))),
        ("listar", said(store.list())),
        ("verificar", said(store.verify())),
    ] {
        assert!(found.starts_with("Corrupt"), "{operation}: {found}");
    }
}

#[test]
fn a_version_past_the_last_numbered_is_corrupt() {
    let folder = Folder::new();
    let path = two_versions(&folder);
    sql(&path, "UPDATE corpus SET last_version = 1");
    let mut store = Store::open(&path).unwrap();
    for (operation, found) in [
        ("publicar", said(store.publish("a", &lines("ab\n")))),
        ("listar", said(store.list())),
        ("verificar", said(store.verify())),
    ] {
        assert!(found.starts_with("Corrupt"), "{operation}: {found}");
    }
}

#[test]
fn a_schema_format_that_sqlite_does_not_read_is_corrupt() {
    let folder = Folder::new();
    let path = two_versions(&folder);
    let mut bytes = std::fs::read(&path).unwrap();
    // Cabecera de SQLite: número de formato del esquema, de 1 a 4.
    bytes[44..48].copy_from_slice(&5_u32.to_be_bytes());
    std::fs::write(&path, bytes).unwrap();
    let found = said(Store::open(&path));
    assert!(found.starts_with("Corrupt"), "{found}");
}

/// Filas que quedaron sin su versión chocan con las de la siguiente, que recibe
/// el mismo identificador de fila.
#[test]
fn a_constraint_broken_by_tampered_rows_is_corrupt() {
    let folder = Folder::new();
    let path = two_versions(&folder);
    sql(
        &path,
        "PRAGMA foreign_keys = OFF; DELETE FROM version WHERE version = 2;",
    );
    let mut store = Store::open(&path).unwrap();
    let found = said(store.publish("a", &lines("cd\n")));
    assert!(found.starts_with("Corrupt"), "{found}");
}

/// SQLite no abre rutas de más de 512 bytes, que el sistema sí admite. El
/// temporal, de nombre corto, todavía cabe.
#[test]
fn nothing_is_left_at_a_path_that_cannot_be_opened() {
    let folder = Folder::new();
    let mut store = Store::create(&folder.file("a.zka")).unwrap();
    store.publish("a", &lines("ab\n")).unwrap();
    let deep = folder.file(&"d".repeat(150)).join("d".repeat(150));
    std::fs::create_dir_all(&deep).unwrap();
    let destination = deep.join("n".repeat(200));
    for found in [
        said(store.back_up(&destination)),
        said(Store::create(&destination)),
    ] {
        assert!(found.starts_with("Storage"), "{found}");
        assert_eq!(std::fs::read_dir(&deep).unwrap().count(), 0, "{found}");
    }
}
