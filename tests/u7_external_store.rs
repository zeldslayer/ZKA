//! La estadística externa guardada: las mismas garantías que un corpus.

mod zka_common;

use std::path::PathBuf;

use rusqlite::Connection;
use zka_common::Dir;
use zka_core::external::{read, ExternalProfile, Kind, ReadOptions, Table};
use zka_core::statistics::Family;
use zka_core::store::{Store, StoreError};

fn tables(text: &str, values: Kind) -> Vec<Table> {
    let options = ReadOptions {
        values: Some(values),
        ..ReadOptions::default()
    };
    read(text.as_bytes(), &options).unwrap()
}

fn profile(source: Option<&str>, text: &str, values: Kind) -> ExternalProfile {
    ExternalProfile::new(source.map(str::to_owned), tables(text, values)).unwrap()
}

/// Porcentajes cuya suma, 100,1, solo cabe por el redondeo.
fn rounded() -> ExternalProfile {
    profile(
        Some("autor"),
        "a;33,30\nb;33,3\nc;33,5\n",
        Kind::Percentages,
    )
}

fn counts() -> ExternalProfile {
    profile(None, "th,3\nhe,1\n", Kind::Counts)
}

fn created(name: &str) -> (Dir, PathBuf, Store) {
    let dir = Dir::new(name);
    let path = dir.path("a.zka");
    let store = Store::create(&path).unwrap();
    (dir, path, store)
}

#[test]
fn an_external_profile_is_published_in_versions_and_loaded_as_it_was() {
    let (dir, path, mut store) = created("externo");
    assert_eq!(store.publish_external("es", &rounded()).unwrap(), 1);
    assert_eq!(store.publish_external("es", &counts()).unwrap(), 2);
    assert_eq!(store.load_external("es", 1).unwrap(), rounded());
    assert_eq!(store.load_external("es", 2).unwrap(), counts());
    let listed = store.list_external().unwrap();
    let found: Vec<_> = listed
        .iter()
        .map(|entry| {
            (
                entry.name.as_str(),
                entry.version,
                entry.tables[0].patterns,
                entry.tables[0].percentages,
            )
        })
        .collect();
    assert_eq!(found, [("es", 1, 3, true), ("es", 2, 2, false)]);
    store.verify().unwrap();
    store.back_up(&dir.path("copia.zka")).unwrap();
    drop(store);
    let copy = Store::open(&dir.path("copia.zka")).unwrap();
    copy.verify().unwrap();
    assert_eq!(copy.load_external("es", 1).unwrap(), rounded());
    drop(copy);

    let mut store = Store::open(&path).unwrap();
    // No hay un corpus con ese nombre: son cosas distintas.
    assert!(store.list().unwrap().is_empty());
    assert!(matches!(
        store.load("es", 1),
        Err(StoreError::UnknownProfile)
    ));
    store.rename_external("es", "en").unwrap();
    assert_eq!(store.load_external("en", 1).unwrap(), rounded());
    store.delete_external("en", 1).unwrap();
    assert!(matches!(
        store.load_external("en", 1),
        Err(StoreError::UnknownProfile)
    ));
    // Su número no se vuelve a usar.
    assert_eq!(store.publish_external("en", &counts()).unwrap(), 3);
    store.verify().unwrap();
}

#[test]
fn a_family_is_added_as_a_new_version() {
    let (_dir, _path, mut store) = created("añadir");
    let unknown = store.extend_external("es", tables("a,1\n", Kind::Counts), None);
    assert!(
        matches!(unknown, Err(StoreError::UnknownProfile)),
        "{unknown:?}"
    );
    store.publish_external("es", &rounded()).unwrap();
    let added = tables("th,3\n", Kind::Counts);
    assert_eq!(store.extend_external("es", added.clone(), None).unwrap(), 2);
    let found = store.load_external("es", 2).unwrap();
    assert_eq!(found.source(), Some("autor"));
    assert_eq!(found.tables()[0], rounded().tables()[0]);
    assert_eq!(found.tables()[1], added[0]);
    assert_eq!(store.load_external("es", 1).unwrap(), rounded());
    // La familia ya está: no se sustituye.
    let again = store.extend_external("es", added, Some("otro".into()));
    assert!(
        matches!(again, Err(StoreError::FamilyPresent(Family::Bigrams))),
        "{again:?}"
    );
    assert_eq!(store.list_external().unwrap().len(), 2);
}

#[test]
fn damaged_external_rows_are_corrupt() {
    for (name, script) in [
        (
            "valor",
            "UPDATE external_row SET value = zeroblob(16) WHERE first = 'a';",
        ),
        ("falta", "DELETE FROM external_row WHERE first = 'a';"),
        (
            "procedencia",
            "UPDATE external_version SET source = 'otra';",
        ),
        ("completa", "UPDATE external_table SET complete = 1;"),
        (
            "grafema",
            "UPDATE external_row SET first = 'aa' WHERE first = 'a';",
        ),
    ] {
        let (_dir, path, mut store) = created(&format!("externo dañado {name}"));
        store.publish_external("es", &rounded()).unwrap();
        drop(store);
        Connection::open(&path)
            .unwrap()
            .execute_batch(script)
            .unwrap();
        let store = Store::open(&path).unwrap();
        for found in [store.load_external("es", 1).map(drop), store.verify()] {
            assert!(
                matches!(found, Err(StoreError::Corrupt { .. })),
                "{name}: {found:?}"
            );
        }
    }
}
