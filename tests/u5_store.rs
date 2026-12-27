//! U5-D: compuestos guardados como referencias y pesos.

#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod u5_common;

use std::path::{Path, PathBuf};

use common::Folder;
use rusqlite::Connection;
use u5_common::*;
use zka_core::composite::{Component, Composite, Processing, Reference};
use zka_core::corpus::{Action, Profile};
use zka_core::store::{CompositeEntry, Store, StoreError};

/// Un almacén con `es` versión 1 (`banana`) y `en` versión 1 (`abc`).
fn published() -> (Folder, PathBuf, Store) {
    let folder = Folder::new();
    let path = folder.file("a.zka");
    let mut store = Store::create(&path).unwrap();
    for component in [es(), en()] {
        let Component { reference, profile } = component;
        store.publish(&reference.corpus, &profile).unwrap();
    }
    (folder, path, store)
}

fn mix() -> Composite {
    let components = vec![(es(), 0.7), (en(), 0.3)];
    Composite::mix(components, Processing::MustMatch).unwrap()
}

fn sum() -> Composite {
    Composite::sum(vec![es(), en()]).unwrap()
}

fn number(path: &Path, query: &str) -> i64 {
    let connection = Connection::open(path).unwrap();
    connection.query_row(query, [], |row| row.get(0)).unwrap()
}

#[test]
fn a_composite_is_loaded_as_it_was_published() {
    let (_folder, path, mut store) = published();
    assert_eq!(number(&path, "PRAGMA user_version"), 2);
    assert_eq!(store.publish_composite("mezcla", &mix()).unwrap(), 1);
    assert_eq!(store.publish_composite("suma", &sum()).unwrap(), 1);
    assert_eq!(store.publish_composite("mezcla", &sum()).unwrap(), 2);
    assert_eq!(store.load_composite("mezcla", 1).unwrap(), mix());
    assert_eq!(store.load_composite("suma", 1).unwrap(), sum());
    assert_eq!(store.load_composite("mezcla", 2).unwrap(), sum());
    // Con reglas distintas aceptadas y el peso cero con su signo.
    let mut removing = configuration(&[N1]);
    removing.processing = Profile::new([("a", Action::Remove)]).unwrap();
    let x = component("x", build(removing, 256, &["abc"]));
    store.publish("x", &x.profile).unwrap();
    let components = vec![(es(), 1.0), (x, 1.0), (en(), -0.0)];
    let differing = Composite::mix(components, Processing::MayDiffer).unwrap();
    store.publish_composite("distintas", &differing).unwrap();
    let loaded = store.load_composite("distintas", 1).unwrap();
    assert_eq!(loaded, differing);
    let given = loaded.members()[0].given().unwrap();
    assert_eq!(given.to_bits(), (-0.0_f64).to_bits());
    // Los nombres de los compuestos son aparte de los de los corpus.
    assert_eq!(store.publish_composite("es", &sum()).unwrap(), 1);
    // Y no guarda conteos.
    assert_eq!(number(&path, "SELECT count(*) FROM block"), 3 * 3 - 2);
    store.verify().unwrap();
}

#[test]
fn composites_are_listed_by_name_and_version() {
    let (_folder, _path, mut store) = published();
    assert_eq!(store.list_composites().unwrap(), []);
    store.publish_composite("suma", &sum()).unwrap();
    store.publish_composite("mezcla", &mix()).unwrap();
    store.publish_composite("mezcla", &sum()).unwrap();
    let entry = |name: &str, version, weights: [Option<f64>; 2]| CompositeEntry {
        name: name.into(),
        version,
        mixed: weights[0].is_some(),
        components: vec![(reference("en"), weights[0]), (reference("es"), weights[1])],
    };
    let listed = store.list_composites().unwrap();
    assert_eq!(
        listed,
        [
            entry("mezcla", 1, [Some(0.3), Some(0.7)]),
            entry("mezcla", 2, [None, None]),
            entry("suma", 1, [None, None]),
        ]
    );
}

#[test]
fn every_reference_must_exist_with_the_same_content() {
    let (_folder, _path, mut store) = published();
    let mut refused = |composite: Composite, expected: Reference| {
        let found = store.publish_composite("x", &composite);
        let Err(StoreError::ComponentMismatch(found)) = found else {
            panic!("{found:?}");
        };
        assert_eq!(found, expected);
    };
    let alone = |component| Composite::sum(vec![component]).unwrap();
    // No existe el corpus, ni esa versión.
    refused(alone(component("fr", corpus(&["abc"]))), reference("fr"));
    let mut later = es();
    later.reference.version = 2;
    refused(alone(later.clone()), later.reference);
    // Existe, pero con otros documentos, sin huellas o con otro K.
    let other = component("es", corpus(&["cabana"]));
    refused(alone(other), reference("es"));
    let bare = component("es", es().profile.without_fingerprints());
    refused(alone(bare), reference("es"));
    let k = component(
        "es",
        build(configuration(&[N1, N2, skip1()]), 7, &["banana"]),
    );
    refused(Composite::sum(vec![en(), k]).unwrap(), reference("es"));
    // No queda nada a medias.
    assert_eq!(store.list_composites().unwrap(), []);
    // Dos formas Unicode de un nombre son el mismo corpus guardado.
    store.publish("\u{e9}", &es().profile).unwrap();
    let composed = component("\u{e9}", es().profile);
    let decomposed = component("e\u{301}", es().profile);
    let twice = Composite::sum(vec![composed.clone(), decomposed]).unwrap();
    let found = store.publish_composite("x", &twice);
    assert!(
        matches!(found, Err(StoreError::ComponentMismatch(_))),
        "{found:?}"
    );
    store.publish_composite("x", &alone(composed)).unwrap();
}

#[test]
fn a_corpus_version_in_use_cannot_be_deleted() {
    let (_folder, path, mut store) = published();
    store.publish("es", &es().profile).unwrap();
    store.publish_composite("suma", &sum()).unwrap();
    let before = std::fs::read(&path).unwrap();
    let found = store.delete("en", 1);
    assert!(matches!(found, Err(StoreError::InUse)), "{found:?}");
    assert_eq!(std::fs::read(&path).unwrap(), before);
    // Otra versión del mismo corpus está libre.
    store.delete("es", 2).unwrap();
    // Renombrar un corpus no rompe ni cambia el compuesto.
    store.rename("es", "castellano").unwrap();
    let renamed = component("castellano", es().profile);
    let expected = Composite::sum(vec![renamed, en()]).unwrap();
    assert_eq!(store.load_composite("suma", 1).unwrap(), expected);
    assert_eq!(expected.counts(), sum().counts());
    store.verify().unwrap();
}

#[track_caller]
fn refused<T: std::fmt::Debug>(found: Result<T, StoreError>, expected: &str) {
    assert_eq!(format!("{:?}", found.unwrap_err()), expected);
}

#[test]
fn composites_are_renamed_deleted_and_never_renumbered() {
    let (_folder, path, mut store) = published();
    let publish = |store: &mut Store, name: &str| store.publish_composite(name, &sum()).unwrap();
    for name in ["", " a", "a\n"] {
        refused(store.publish_composite(name, &sum()), "InvalidName");
    }
    assert_eq!(publish(&mut store, "a"), 1);
    assert_eq!(publish(&mut store, "a"), 2);
    assert_eq!(publish(&mut store, "b"), 1);
    refused(store.rename_composite("x", "y"), "UnknownProfile");
    refused(store.rename_composite("a", "b"), "NameTaken");
    refused(store.rename_composite("a", " "), "InvalidName");
    store.rename_composite("a", "a").unwrap();
    store.rename_composite("a", "c").unwrap();
    assert_eq!(store.load_composite("c", 2).unwrap(), sum());
    refused(store.load_composite("a", 2), "UnknownProfile");
    refused(store.delete_composite("c", 3), "UnknownProfile");
    store.delete_composite("c", 2).unwrap();
    assert_eq!(publish(&mut store, "c"), 3);
    for version in [1, 3] {
        store.delete_composite("c", version).unwrap();
    }
    assert_eq!(publish(&mut store, "c"), 4);
    // Borrados los compuestos, sus corpus quedan libres, y sin filas sueltas.
    store.delete_composite("c", 4).unwrap();
    store.delete_composite("b", 1).unwrap();
    assert_eq!(number(&path, "SELECT count(*) FROM component"), 0);
    store.delete("es", 1).unwrap();
    store.verify().unwrap();
}
