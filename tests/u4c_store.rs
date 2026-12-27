//! Correcciones de la revisión de U4. Contrato de `docs/ENCARGO-U4C.md`.

// Cada binario de pruebas usa solo parte de la ayuda común.
#[allow(dead_code)]
mod common;

use common::Folder;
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
