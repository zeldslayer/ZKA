//! U5-D: compuestos guardados como referencias y pesos.

#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod u5_common;

use std::path::{Path, PathBuf};

use common::Folder;
use rusqlite::Connection;
use u5_common::*;
use zka_core::composite::{Component, Composite, Processing};
use zka_core::corpus::{Action, Profile};
use zka_core::store::{CompositeEntry, Store};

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
