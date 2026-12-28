//! U5-D: compuestos guardados como referencias y pesos.

#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod u5_common;

use std::path::{Path, PathBuf};

use common::Folder;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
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
    assert_eq!(number(&path, "PRAGMA user_version"), 3);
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

/// La forma canónica de `docs/U5.md`, escrita aparte del programa.
fn canonical(mixed: bool, differs: bool, mut parts: Vec<([u8; 32], Option<f64>)>) -> Vec<u8> {
    parts.sort_by_key(|(digest, weight)| (*digest, weight.map(f64::to_bits)));
    let mut bytes = Vec::new();
    bytes.extend(15_u64.to_be_bytes());
    bytes.extend(b"ZKA-COMPOSITE/1");
    for number in [u64::from(mixed), u64::from(differs), parts.len() as u64] {
        bytes.extend(number.to_be_bytes());
    }
    for (digest, weight) in parts {
        bytes.extend(digest);
        bytes.extend(weight.into_iter().flat_map(|w| w.to_bits().to_be_bytes()));
    }
    Sha256::digest(bytes).to_vec()
}

/// El resumen guardado con la versión 1 de ese corpus.
fn corpus_digest(connection: &Connection, name: &str) -> [u8; 32] {
    let query = "SELECT digest FROM version JOIN corpus ON corpus.id = version.corpus
         WHERE name = ?1 AND version = 1";
    connection
        .query_row(query, [name], |row| row.get(0))
        .unwrap()
}

/// Ejecuta SQL ajeno, sin claves ajenas, como quien manipula el archivo.
fn tamper(path: &Path, statements: &str) {
    let connection = Connection::open(path).unwrap();
    connection
        .execute_batch("PRAGMA foreign_keys = OFF;")
        .unwrap();
    connection.execute_batch(statements).unwrap();
}

#[test]
fn the_digest_of_a_composite_follows_the_documented_form() {
    let (_folder, path, mut store) = published();
    store.publish_composite("mezcla", &mix()).unwrap();
    store.publish_composite("suma", &sum()).unwrap();
    drop(store);
    let connection = Connection::open(&path).unwrap();
    let es = corpus_digest(&connection, "es");
    let en = corpus_digest(&connection, "en");
    let stored = |name: &str| -> Vec<u8> {
        let query = "SELECT digest FROM composite_version
             JOIN composite ON composite.id = composite WHERE name = ?1";
        connection
            .query_row(query, [name], |row| row.get(0))
            .unwrap()
    };
    let mixed = canonical(true, false, vec![(es, Some(0.7)), (en, Some(0.3))]);
    assert_eq!(stored("mezcla"), mixed);
    let summed = canonical(false, false, vec![(es, None), (en, None)]);
    assert_eq!(stored("suma"), summed);
}

/// Un almacén con la mezcla `m` manipulada: ni se carga, ni se verifica, ni se
/// respalda.
#[track_caller]
fn corrupted(statements: &str) {
    let (folder, path, mut store) = published();
    store.publish_composite("m", &mix()).unwrap();
    drop(store);
    tamper(&path, statements);
    let store = Store::open(&path).unwrap();
    let corrupt = |found: Result<(), StoreError>| {
        assert!(
            matches!(found, Err(StoreError::Corrupt { .. })),
            "{statements}: {found:?}"
        );
    };
    corrupt(store.load_composite("m", 1).map(drop));
    corrupt(store.verify());
    corrupt(store.back_up(&folder.file("copia.zka")));
    drop(store);
    assert_eq!(folder.names(), ["a.zka"], "{statements}");
}

/// La manipulación, con el resumen del compuesto recalculado.
fn resealed(change: &str, mixed: bool, differs: bool, es: Option<f64>, en: Option<f64>) -> String {
    let (_folder, path, store) = published();
    drop(store);
    let connection = Connection::open(path).unwrap();
    let parts = vec![
        (corpus_digest(&connection, "es"), es),
        (corpus_digest(&connection, "en"), en),
    ];
    let digest = canonical(mixed, differs, parts);
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    format!("{change} UPDATE composite_version SET digest = x'{hex}';")
}

/// Pone ese peso al corpus de fila 2 (`en`), o ninguno.
fn set_en(weight: Option<f64>) -> String {
    let value = weight.map_or("NULL".into(), |w| format!("x'{:016x}'", w.to_bits()));
    format!("UPDATE component SET weight = {value} WHERE version = 2;")
}

#[test]
fn a_tampered_composite_is_corrupt() {
    for statements in [
        "UPDATE composite_version SET digest = zeroblob(32)",
        "UPDATE composite_version SET mixed = 0",
        "UPDATE composite_version SET mixed = 2",
        "UPDATE composite_version SET different_rules = 1",
        "UPDATE component SET weight = x'3ff0000000000000' WHERE version = 2",
        "UPDATE component SET weight = x'00' WHERE version = 2",
        "DELETE FROM component WHERE version = 2",
        "UPDATE component SET version = 9 WHERE version = 2",
    ] {
        corrupted(statements);
    }
    // Sin el nombre o el número no se puede pedir, pero no pasa la verificación.
    for statements in [
        "UPDATE composite SET name = ' m'",
        "UPDATE composite_version SET version = 2",
        "DELETE FROM composite",
    ] {
        let (_folder, path, mut store) = published();
        store.publish_composite("m", &mix()).unwrap();
        drop(store);
        tamper(&path, statements);
        let found = Store::open(&path).unwrap().verify();
        assert!(
            matches!(found, Err(StoreError::Corrupt { .. })),
            "{statements}: {found:?}"
        );
    }
    // Con el resumen recalculado siguen sin valer.
    let en = 0.3;
    for weight in [f64::NAN, -1.0, f64::INFINITY] {
        corrupted(&resealed(
            &set_en(Some(weight)),
            true,
            false,
            Some(0.7),
            Some(weight),
        ));
    }
    corrupted(&resealed(&set_en(None), true, false, Some(0.7), None));
    corrupted(
        &resealed("", true, true, Some(0.7), Some(en))
            .replace("SET digest", "SET different_rules = 1, digest"),
    );
    corrupted(
        &resealed("", false, false, Some(0.7), Some(en))
            .replace("SET digest", "SET mixed = 0, digest"),
    );
}

#[test]
fn an_incompatible_component_is_not_reinterpreted() {
    let (folder, path, mut store) = published();
    store.publish_composite("m", &mix()).unwrap();
    drop(store);
    tamper(&path, "UPDATE version SET codec = 9 WHERE id = 2");
    let store = Store::open(&path).unwrap();
    let incompatible = |found: Result<(), StoreError>| {
        assert!(
            matches!(found, Err(StoreError::Incompatible { .. })),
            "{found:?}"
        );
    };
    incompatible(store.load_composite("m", 1).map(drop));
    incompatible(store.verify());
    store.back_up(&folder.file("copia.zka")).unwrap();
    drop(store);
    // Un compuesto dañado manda sobre un corpus incompatible.
    tamper(&path, "UPDATE composite_version SET digest = zeroblob(32)");
    let store = Store::open(&path).unwrap();
    let found = store.verify();
    assert!(
        matches!(found, Err(StoreError::Corrupt { .. })),
        "{found:?}"
    );
}

#[test]
fn a_store_of_the_previous_schema_is_incompatible() {
    let (_folder, path, store) = published();
    drop(store);
    tamper(&path, "PRAGMA user_version = 1");
    let found = Store::open(&path).map(drop);
    refused(found, r#"Incompatible { what: "esquema", found: "1" }"#);
}

#[test]
fn copies_and_backups_keep_composites() {
    let (folder, _path, mut store) = published();
    // Dos corpus con el mismo contenido y distinto peso.
    store.publish("copia", &es().profile).unwrap();
    let copy = component("copia", es().profile);
    let components = vec![(copy, 2.0), (es(), 1.0)];
    let twins = Composite::mix(components, Processing::MayDiffer).unwrap();
    store.publish_composite("gemelos", &twins).unwrap();
    store.back_up(&folder.file("respaldo.zka")).unwrap();
    drop(store);
    let restored = Store::open(&folder.file("respaldo.zka")).unwrap();
    assert_eq!(restored.load_composite("gemelos", 1).unwrap(), twins);
}

/// Una mezcla `m` en la que el corpus `es`, el primero que se cargaría, es
/// incompatible y además hay un daño que se ve sin leer ningún corpus.
#[track_caller]
fn damage_behind_incompatibility(statements: &str, listed: bool) {
    let (folder, path, mut store) = published();
    store.publish_composite("m", &mix()).unwrap();
    drop(store);
    tamper(&path, "UPDATE version SET codec = 9 WHERE id = 1");
    tamper(&path, statements);
    let store = Store::open(&path).unwrap();
    let corrupt = |found: Result<(), StoreError>| {
        assert!(
            matches!(found, Err(StoreError::Corrupt { .. })),
            "{statements}: {found:?}"
        );
    };
    corrupt(store.load_composite("m", 1).map(drop));
    corrupt(store.verify());
    corrupt(store.back_up(&folder.file("copia.zka")));
    if listed {
        corrupt(store.list_composites().map(drop));
    }
}

#[test]
fn damage_is_not_hidden_by_an_incompatible_corpus() {
    let all = |es: Option<f64>, en: Option<f64>, mixed| {
        let value =
            |w: Option<f64>| w.map_or("NULL".into(), |w| format!("x'{:016x}'", w.to_bits()));
        let change = format!(
            "UPDATE component SET weight = {} WHERE version = 1;
             UPDATE component SET weight = {} WHERE version = 2;",
            value(es),
            value(en)
        );
        resealed(&change, mixed, false, es, en)
    };
    let weights = [
        (Some(0.7), None),
        (Some(0.7), Some(f64::NAN)),
        (Some(0.7), Some(-1.0)),
        (Some(0.7), Some(f64::INFINITY)),
        (Some(0.0), Some(0.0)),
    ];
    for (es, en) in weights {
        damage_behind_incompatibility(&all(es, en, true), false);
    }
    // Una suma con pesos.
    let change = "UPDATE composite_version SET mixed = 0;";
    let summed = resealed(change, false, false, Some(0.7), Some(0.3));
    damage_behind_incompatibility(&summed, false);
    // Sin componentes.
    let empty = canonical(true, false, vec![]);
    let hex: String = empty.iter().map(|b| format!("{b:02x}")).collect();
    let statements =
        format!("DELETE FROM component; UPDATE composite_version SET digest = x'{hex}';");
    damage_behind_incompatibility(&statements, false);
    // El nombre y el número del corpus referido, también al listar.
    for statements in [
        "UPDATE corpus SET name = ' en' WHERE name = 'en'",
        "UPDATE corpus SET last_version = 0 WHERE name = 'en'",
    ] {
        damage_behind_incompatibility(statements, true);
    }
}
