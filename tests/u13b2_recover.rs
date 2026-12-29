//! U13-B2, punto 1: un proyecto que quedó a medias.

#[allow(dead_code)]
mod common;

use std::path::{Path, PathBuf};

use common::Folder;
use rusqlite::Connection;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::{Store, StoreError};

fn profile(text: &str) -> CorpusProfile {
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams, Family::Trigrams],
    };
    let limits = zka_core::import::Limits {
        max_grapheme_bytes: 65_536,
        max_entries: 10_000_000,
    };
    let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
    builder.add_text(&[text]).unwrap().finish()
}

fn journal(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push("-journal");
    name.into()
}

/// Lo que deja un proceso que muere a mitad de confirmar: la base ya cambiada en
/// parte y su diario al lado. Se copia mientras la escritura sigue abierta.
fn halfway(folder: &Folder) -> (PathBuf, Vec<u8>) {
    let source = folder.file("origen.zka");
    let mut store = Store::create(&source).unwrap();
    let text: String = (0x4e00..0x5e00).filter_map(char::from_u32).collect();
    store.publish("t", &profile(&text)).unwrap();
    drop(store);
    let before = std::fs::read(&source).unwrap();
    let writing = Connection::open(&source).unwrap();
    writing
        .execute_batch(
            "PRAGMA cache_size = 1; BEGIN IMMEDIATE; UPDATE grapheme SET id = id + 100000;",
        )
        .unwrap();
    let path = folder.file("p.zka");
    std::fs::copy(&source, &path).unwrap();
    std::fs::copy(journal(&source), journal(&path)).unwrap();
    assert_ne!(std::fs::read(&path).unwrap(), before, "no llegó a la base");
    (path, before)
}

#[test]
fn a_project_left_halfway_is_told_apart_and_is_not_touched_by_looking() {
    let folder = Folder::new();
    let (path, _) = halfway(&folder);
    let left = |path: &Path| {
        (
            std::fs::read(path).unwrap(),
            std::fs::read(journal(path)).unwrap(),
        )
    };
    let found = left(&path);
    assert!(Store::interrupted_at(&path).unwrap());
    assert_eq!(left(&path), found);
}

#[test]
fn recovering_undoes_what_was_left_halfway() {
    let folder = Folder::new();
    let (path, before) = halfway(&folder);
    Store::recover_at(&path).unwrap();
    assert!(!journal(&path).exists());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!Store::interrupted_at(&path).unwrap());
    Store::open(&path).unwrap().verify().unwrap();
}

#[test]
fn another_program_writing_is_busy_and_nothing_is_recovered() {
    let folder = Folder::new();
    let path = folder.file("p.zka");
    drop(Store::create(&path).unwrap());
    let other = Connection::open(&path).unwrap();
    other
        .execute_batch("BEGIN IMMEDIATE; INSERT INTO corpus(name, last_version) VALUES ('x', 0);")
        .unwrap();
    assert!(journal(&path).exists());
    let before = std::fs::read(journal(&path)).unwrap();
    let started = std::time::Instant::now();
    let found = Store::interrupted_at(&path);
    assert!(matches!(found, Err(StoreError::Busy)), "{found:?}");
    // Se espera lo de siempre.
    assert!(started.elapsed().as_secs() >= 4);
    let found = Store::recover_at(&path);
    assert!(matches!(found, Err(StoreError::Busy)), "{found:?}");
    assert_eq!(std::fs::read(journal(&path)).unwrap(), before);
    other.execute_batch("COMMIT").unwrap();
    assert!(!Store::interrupted_at(&path).unwrap());
}
