//! U13-B: publicar lo importado en una sola transacción.

#[allow(dead_code)]
mod common;

use common::Folder;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::{Publication, Store, StoreError};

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

/// Muchos tríos distintos: no caben en la memoria intermedia de SQLite.
fn large(from: u32) -> CorpusProfile {
    let mut state = u64::from(from) + 1;
    let text: String = (0..450_000)
        .filter_map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            char::from_u32(0x4e00 + (state >> 40) as u32 % 5_000)
        })
        .collect();
    profile(&text)
}

fn publication(corpus: &str) -> Publication<'_> {
    Publication {
        corpus,
        unused: true,
        migrate: false,
    }
}

#[test]
fn giving_up_before_committing_leaves_every_byte_as_it_was() {
    let folder = Folder::new();
    let path = folder.file("p.zka");
    let mut store = Store::create(&path).unwrap();
    store.publish("a", &large(0)).unwrap();
    store.publish("b", &profile("abc")).unwrap();
    // Con páginas libres, que no se copian al diario.
    store.delete("a", 1).unwrap();
    drop(store);
    let before = std::fs::read(&path).unwrap();
    let dated = || std::fs::metadata(&path).unwrap().modified().unwrap();
    let written = dated();
    let found = Store::publish_at(&path, publication("c"), &large(7), || false);
    assert_eq!(found.unwrap(), None);
    assert!(std::fs::read(&path).unwrap() == before);
    // Nada llegó al archivo, ni para deshacerlo después.
    assert_eq!(dated(), written);
    assert_eq!(folder.names(), ["p.zka"]);
    let found = Store::publish_at(&path, publication("c"), &large(7), || true);
    assert_eq!(found.unwrap().map(|done| done.version), Some(1));
}

#[test]
fn a_name_asked_to_be_new_that_is_taken_changes_nothing() {
    let folder = Folder::new();
    let path = folder.file("p.zka");
    Store::create(&path)
        .unwrap()
        .publish("a", &profile("abc"))
        .unwrap();
    let before = std::fs::read(&path).unwrap();
    let found = Store::publish_at(&path, publication("a"), &profile("abd"), || true);
    assert!(matches!(found, Err(StoreError::NameTaken)));
    assert!(std::fs::read(&path).unwrap() == before);
    let another = Publication {
        unused: false,
        ..publication("a")
    };
    let found = Store::publish_at(&path, another, &profile("abd"), || true);
    assert_eq!(found.unwrap().map(|done| done.version), Some(2));
}

#[test]
fn an_earlier_project_is_only_migrated_when_allowed_and_in_the_same_step() {
    let folder = Folder::new();
    let path = folder.file("v2.zka");
    let sample = std::fs::read("tests/data/proyecto-v2.zka").unwrap();
    std::fs::write(&path, &sample).unwrap();
    let refused = Store::publish_at(&path, publication("nuevo"), &profile("abc"), || true);
    assert!(matches!(refused, Err(StoreError::Outdated)));
    let allowed = || Publication {
        migrate: true,
        ..publication("nuevo")
    };
    let given_up = Store::publish_at(&path, allowed(), &profile("abc"), || false);
    assert_eq!(given_up.unwrap(), None);
    assert!(std::fs::read(&path).unwrap() == sample);
    let done = Store::publish_at(&path, allowed(), &profile("abc"), || true);
    assert!(done.unwrap().unwrap().migrated);
    Store::open(&path).unwrap().verify().unwrap();
}
