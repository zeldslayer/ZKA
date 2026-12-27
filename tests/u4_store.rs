//! B1: el almacén de perfiles. Contrato de `docs/ENCARGO-U4B.md`.

mod common;

use std::io;
use std::num::NonZeroUsize;

use common::Folder;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use zka_core::corpus::{Action, Profile};
use zka_core::identity::Fingerprint;
use zka_core::import::{EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder, Source};
use zka_core::statistics::Family;
use zka_core::store::{Entry, Store, StoreError};

const OPTIONS: Options = Options {
    encoding: EncodingChoice::Automatic,
    invalid: InvalidPolicy::Reject,
    max_text_bytes: 1 << 24,
};
const LIMITS: Limits = Limits {
    max_grapheme_bytes: 1 << 16,
    max_entries: 1 << 20,
};

fn configuration() -> Configuration {
    Configuration {
        processing: Default::default(),
        families: vec![
            Family::Unigrams,
            Family::Bigrams,
            Family::Trigrams,
            Family::Skipgrams(NonZeroUsize::new(2).unwrap()),
        ],
    }
}

fn source<'a>(bytes: &'a [u8], options: Options) -> Source<impl FnMut() -> io::Result<&'a [u8]>> {
    Source {
        open: move || Ok(bytes),
        options,
    }
}

fn builder(configuration: Configuration, partitions: u32) -> ProfileBuilder {
    let partitions = PartitionCount::new(partitions).unwrap();
    ProfileBuilder::new(configuration, partitions, LIMITS)
}

fn files(configuration: Configuration, partitions: u32, texts: &[&str]) -> CorpusProfile {
    let add = |builder: ProfileBuilder, text: &&str| {
        builder.add_file(source(text.as_bytes(), OPTIONS)).unwrap()
    };
    let start = builder(configuration, partitions);
    texts.iter().fold(start, add).finish()
}

/// El corpus de la tabla del encargo U4-A.
fn table() -> CorpusProfile {
    files(configuration(), 256, &["banana", "ab", "ab", "cd"])
}

/// Un corpus con de todo: reglas de los tres tipos, los tres orígenes, líneas
/// vacías, varias codificaciones, marcas, invisibles y reparaciones.
fn varied() -> CorpusProfile {
    let rules = [
        (",", Action::Remove),
        (" ", Action::Boundary),
        ("x", Action::Preserve),
    ];
    let configuration = Configuration {
        processing: Profile::new(rules).unwrap(),
        ..configuration()
    };
    let repair = Options {
        invalid: InvalidPolicy::Replace,
        ..OPTIONS
    };
    let utf16 = b"\xff\xfea\x00\r\x00\n\x00b\x00";
    builder(configuration, 7)
        .add_file(source(
            b"\xef\xbb\xbfe\xcc\x81, x\r\n\xe2\x80\x8d\xe2\x80\x8b",
            OPTIONS,
        ))
        .and_then(|b| b.add_file(source(b"a\xffb\xfe", repair)))
        .and_then(|b| b.add_file(source(utf16, OPTIONS)))
        .and_then(|b| b.add_lines(&b"ab\n\ncd ab\n"[..], OPTIONS))
        .and_then(|b| b.add_text(&["ba,na na", "", "\u{feff}"]))
        .unwrap()
        .finish()
}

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
    assert_eq!(pragma("user_version"), 2);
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
    sql(&path, "PRAGMA user_version = 3;");
    assert_eq!(
        failure(Store::open(&path)),
        r#"Incompatible { what: "esquema", found: "3" }"#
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

/// Publica en un almacén nuevo, lo cierra, lo vuelve a abrir y carga.
fn round_trip(folder: &Folder, name: &str, profile: &CorpusProfile) -> CorpusProfile {
    let path = folder.file(name);
    let mut store = Store::create(&path).unwrap();
    assert_eq!(store.publish(name, profile).unwrap(), 1);
    drop(store);
    Store::open(&path).unwrap().load(name, 1).unwrap()
}

#[test]
fn a_loaded_profile_equals_the_published_one() {
    let folder = Folder::new();
    let none = Configuration {
        families: vec![],
        ..configuration()
    };
    let cases = [
        ("sin documentos", files(configuration(), 256, &[])),
        ("un documento vacío", files(configuration(), 256, &[""])),
        ("tabla", table()),
        ("familias vacías", files(configuration(), 256, &["a"])),
        ("sin familias", files(none, 256, &["banana"])),
        ("K = 1", files(configuration(), 1, &["banana", "ab"])),
        (
            "K = 65536",
            files(configuration(), 65_536, &["banana", "ab"]),
        ),
        ("de todo", varied()),
    ];
    for (name, profile) in &cases {
        assert_eq!(&round_trip(&folder, name, profile), profile, "{name}");
    }
}

#[test]
fn the_list_describes_each_version_by_name_and_number() {
    let folder = Folder::new();
    let mut store = Store::create(&folder.file("a.zka")).unwrap();
    assert_eq!(store.list().unwrap(), []);
    store
        .publish("zeta", &files(configuration(), 7, &[]))
        .unwrap();
    store.publish("Zeta", &table()).unwrap();
    store
        .publish("Zeta", &files(configuration(), 1, &["ab"]))
        .unwrap();
    let entry = |corpus: &str, version, documents, graphemes, partitions| Entry {
        corpus: corpus.into(),
        version,
        documents,
        graphemes,
        partitions,
    };
    let expected = [
        entry("Zeta", 1, 4, 12, 256),
        entry("Zeta", 2, 1, 2, 1),
        entry("zeta", 1, 0, 0, 7),
    ];
    assert_eq!(store.list().unwrap(), expected);
}

#[test]
fn loading_what_is_not_there_is_an_unknown_profile() {
    let folder = Folder::new();
    let mut store = Store::create(&folder.file("a.zka")).unwrap();
    store.publish("a", &table()).unwrap();
    for (corpus, version) in [("a", 0), ("a", 2), ("b", 1)] {
        let error = store.load(corpus, version).unwrap_err();
        assert_eq!(format!("{error:?}"), "UnknownProfile", "{corpus} {version}");
    }
}

/// Los bloques guardados son los de la tabla del encargo.
#[test]
fn the_stored_blocks_of_banana_match_the_table() {
    let folder = Folder::new();
    let path = folder.file("a.zka");
    let mut store = Store::create(&path).unwrap();
    store
        .publish("a", &files(configuration(), 1, &["banana"]))
        .unwrap();
    let connection = Connection::open(&path).unwrap();
    let query = "SELECT hex(entries) FROM block ORDER BY family LIMIT 3";
    let mut statement = connection.prepare(query).unwrap();
    let blocks: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let expected = [
        "000301010102",
        "000202010001010002",
        "000200020100020101000201",
    ];
    assert_eq!(blocks, expected);
}

fn empty_store(folder: &Folder) -> Store {
    Store::create(&folder.file("a.zka")).unwrap()
}

fn corpora(store: &Store) -> Vec<(String, u32)> {
    let entries = store.list().unwrap().into_iter();
    entries.map(|entry| (entry.corpus, entry.version)).collect()
}

#[test]
fn a_corpus_name_is_compared_in_nfc_and_keeps_its_case() {
    let folder = Folder::new();
    let mut store = empty_store(&folder);
    let profile = table();
    assert_eq!(store.publish("an\u{303}o", &profile).unwrap(), 1);
    assert_eq!(store.publish("a\u{f1}o", &profile).unwrap(), 2);
    assert_eq!(store.publish("A\u{f1}o", &profile).unwrap(), 1);
    let expected = [("A\u{f1}o", 1), ("a\u{f1}o", 1), ("a\u{f1}o", 2)];
    let expected = expected.map(|(name, version)| (name.to_owned(), version));
    assert_eq!(corpora(&store), expected);
    assert_eq!(store.load("an\u{303}o", 2).unwrap(), profile);
}

#[test]
fn a_corpus_name_has_1_to_200_characters_without_controls_or_outer_spaces() {
    let folder = Folder::new();
    let mut store = empty_store(&folder);
    let profile = table();
    let long = "\u{f1}".repeat(201);
    for name in [
        "", " a", "a ", "\u{a0}a", "a\nb", "a\u{0}", "a\u{7f}", &long,
    ] {
        let error = store.publish(name, &profile).unwrap_err();
        assert_eq!(format!("{error:?}"), "InvalidName", "{name:?}");
    }
    assert_eq!(store.list().unwrap(), []);
    // 200 caracteres tras NFC, aunque lleguen como 400.
    for name in ["a b", &long[2..], &"e\u{301}".repeat(200)] {
        assert_eq!(store.publish(name, &profile).unwrap(), 1, "{name:?}");
    }
}

#[test]
fn rename_changes_the_label_of_every_version() {
    let folder = Folder::new();
    let mut store = empty_store(&folder);
    let profile = table();
    for name in ["viejo", "viejo", "otro"] {
        store.publish(name, &profile).unwrap();
    }
    let mut failure = |corpus, name| format!("{:?}", store.rename(corpus, name).unwrap_err());
    assert_eq!(failure("viejo", "otro"), "NameTaken");
    assert_eq!(failure("nadie", "libre"), "UnknownProfile");
    assert_eq!(failure("viejo", " mal"), "InvalidName");
    store.rename("viejo", "viejo").unwrap();
    store.rename("viejo", "an\u{303}o").unwrap();
    let expected = [("a\u{f1}o", 1), ("a\u{f1}o", 2), ("otro", 1)];
    let expected = expected.map(|(name, version)| (name.to_owned(), version));
    assert_eq!(corpora(&store), expected);
    assert_eq!(store.load("a\u{f1}o", 2).unwrap(), profile);
    assert_eq!(store.publish("viejo", &profile).unwrap(), 1);
}

/// Filas que quedan en las tablas que describen versiones.
fn remaining_rows(folder: &Folder) -> Vec<(&'static str, i64)> {
    let connection = Connection::open(folder.file("a.zka")).unwrap();
    let count = |table| {
        let query = format!("SELECT count(*) FROM {table}");
        let rows = connection.query_row(&query, [], |row| row.get(0));
        (table, rows.unwrap())
    };
    [
        "version",
        "rule",
        "family",
        "encoding",
        "invisible",
        "manifest",
        "grapheme",
        "part",
        "block",
    ]
    .map(count)
    .into()
}

#[test]
fn extending_what_was_loaded_publishes_a_second_version() {
    let folder = Folder::new();
    let mut store = empty_store(&folder);
    let first = table();
    store.publish("a", &first).unwrap();
    let loaded = store.load("a", 1).unwrap();
    let second = ProfileBuilder::extending(&loaded, LIMITS)
        .add_file(source(b"xyz", OPTIONS))
        .unwrap()
        .finish();
    assert_eq!(store.publish("a", &second).unwrap(), 2);
    assert_eq!(store.load("a", 1).unwrap(), first);
    assert_eq!(store.load("a", 2).unwrap(), second);
    let texts = ["banana", "ab", "ab", "cd", "xyz"];
    assert_eq!(second, files(configuration(), 256, &texts));
}

#[test]
fn delete_removes_a_version_and_its_number_is_not_used_again() {
    let folder = Folder::new();
    let mut store = empty_store(&folder);
    let profile = varied();
    for _ in 0..2 {
        store.publish("a", &profile).unwrap();
    }
    store.delete("a", 2).unwrap();
    assert_eq!(corpora(&store), [("a".to_owned(), 1)]);
    assert_eq!(store.load("a", 1).unwrap(), profile);
    assert_eq!(store.publish("a", &profile).unwrap(), 3);
    for version in [1, 3] {
        store.delete("a", version).unwrap();
    }
    for (name, rows) in remaining_rows(&folder) {
        assert_eq!(rows, 0, "{name}");
    }
    let error = store.delete("a", 3).unwrap_err();
    assert_eq!(format!("{error:?}"), "UnknownProfile");
    // El corpus sin versiones conserva su nombre y su numeración.
    store.publish("b", &profile).unwrap();
    let error = store.rename("b", "a").unwrap_err();
    assert_eq!(format!("{error:?}"), "NameTaken");
    assert_eq!(store.publish("a", &profile).unwrap(), 4);
}

/// El resumen guardado de la única versión de un almacén.
fn digest(path: &std::path::Path) -> Vec<u8> {
    let connection = Connection::open(path).unwrap();
    let query = "SELECT digest FROM version";
    connection.query_row(query, [], |row| row.get(0)).unwrap()
}

/// Los bytes del formato canónico de `docs/U4.md`, escritos uno a uno.
#[test]
fn the_digest_follows_the_documented_canonical_form() {
    let number = |out: &mut Vec<u8>, value: u64| out.extend(value.to_be_bytes());
    let text = |out: &mut Vec<u8>, value: &[u8]| {
        number(out, value.len() as u64);
        out.extend(value);
    };
    let mut bytes = Vec::new();
    for part in ["ZKA-STORE/1", "KLS-FP/1", "18.0.0"] {
        text(&mut bytes, part.as_bytes());
    }
    number(&mut bytes, 1); // códec
    text(&mut bytes, env!("CARGO_PKG_VERSION").as_bytes());
    number(&mut bytes, 1); // K
                           // Documentos, cinco observaciones y cuatro orígenes.
    for value in [1, 0, 0, 0, 0, 0, 1, 0, 0, 0] {
        number(&mut bytes, value);
    }
    // Sin reglas; una familia; una codificación; sin invisibles; un documento.
    for value in [0, 1, 0, 0, 1, 0, 1, 0, 1] {
        number(&mut bytes, value);
    }
    bytes.extend(Fingerprint::of_segments(&["ab"]).as_bytes());
    number(&mut bytes, 1); // copias
    number(&mut bytes, 2); // diccionario
    text(&mut bytes, b"a");
    text(&mut bytes, b"b");
    // Una partición: índice, documentos, distintos, grafemas y sus ventanas.
    for value in [1, 0, 1, 1, 2, 2] {
        number(&mut bytes, value);
    }
    text(&mut bytes, &[0, 1, 1, 1]);

    let folder = Folder::new();
    let unigrams = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams],
    };
    let mut store = empty_store(&folder);
    store.publish("a", &files(unigrams, 1, &["ab"])).unwrap();
    assert_eq!(digest(&folder.file("a.zka")), Sha256::digest(&bytes)[..]);
}

#[test]
fn equal_profiles_have_the_same_digest_whatever_the_order_of_documents() {
    let folder = Folder::new();
    let orders = [["banana", "ab", "cd"], ["cd", "banana", "ab"]];
    let digests = orders.map(|texts| {
        let path = folder.file(texts[0]);
        let mut store = Store::create(&path).unwrap();
        store
            .publish(texts[0], &files(configuration(), 256, &texts))
            .unwrap();
        digest(&path)
    });
    assert_eq!(digests[0], digests[1]);
}

/// Publica `varied()`, aplica cada cambio a una copia y devuelve lo que dice
/// al cargarla.
fn tampered(changes: &[&str]) -> Vec<(String, String)> {
    let folder = Folder::new();
    empty_store(&folder).publish("a", &varied()).unwrap();
    let load = |change: &&str| {
        let copy = folder.file("copia");
        std::fs::copy(folder.file("a.zka"), &copy).unwrap();
        let connection = Connection::open(&copy).unwrap();
        let changed = connection.execute(change, []).unwrap();
        assert!(changed > 0, "no cambia nada: {change}");
        drop(connection);
        let loaded = Store::open(&copy).unwrap().load("a", 1);
        let found = match loaded {
            Ok(_) => "cargado".into(),
            Err(error) => format!("{error:?}"),
        };
        (change.to_string(), found)
    };
    changes.iter().map(load).collect()
}

#[test]
fn a_change_in_any_table_is_corrupt() {
    let changes = [
        "UPDATE version SET files = x'0000000000000002'",
        "UPDATE version SET empty_lines = x'0000000000000009'",
        "UPDATE version SET partitions = 8",
        "UPDATE version SET program = 'otro'",
        "UPDATE version SET digest = zeroblob(32)",
        "UPDATE version SET documents = x'01'",
        "UPDATE rule SET action = 0 WHERE grapheme = ','",
        "UPDATE rule SET action = 9",
        "DELETE FROM rule WHERE grapheme = 'x'",
        "UPDATE family SET between_graphemes = x'0000000000000003' WHERE kind = 3",
        "DELETE FROM family WHERE position = 3",
        "UPDATE encoding SET documents = x'0000000000000009'",
        "DELETE FROM encoding WHERE encoding = 0",
        "UPDATE invisible SET occurrences = x'0000000000000009'",
        "DELETE FROM invisible",
        "UPDATE manifest SET copies = x'0000000000000009'",
        "UPDATE manifest SET fingerprint = zeroblob(32) WHERE fingerprint =
            (SELECT min(fingerprint) FROM manifest)",
        "DELETE FROM manifest",
        "UPDATE grapheme SET grapheme = 'z' WHERE id = 0",
        "DELETE FROM grapheme WHERE id = 0",
        "UPDATE part SET graphemes = x'0000000000000009'",
        "DELETE FROM part",
        "UPDATE block SET entries = x'00ff' WHERE family = 0",
        "UPDATE block SET windows = x'0000000000000000'",
        "DELETE FROM block WHERE family = 1",
        // Cruza los bloques de unigramas de dos particiones.
        "UPDATE block SET entries = (SELECT other.entries FROM block AS other
            WHERE other.family = 0 AND other.partition <> block.partition
            AND other.entries <> block.entries)
         WHERE family = 0",
    ];
    for (change, found) in tampered(&changes) {
        assert!(found.starts_with("Corrupt"), "{change}: {found}");
    }
}

#[test]
fn another_fingerprint_unicode_or_codec_is_not_reinterpreted() {
    let cases = [
        (
            "UPDATE version SET scheme = 'KLS-FP/2'",
            "huella",
            "KLS-FP/2",
        ),
        ("UPDATE version SET unicode = '19.0.0'", "Unicode", "19.0.0"),
        ("UPDATE version SET codec = 2", "códec", "2"),
    ];
    let found = tampered(&cases.map(|(change, ..)| change));
    for ((change, found), (_, what, value)) in found.into_iter().zip(cases) {
        let expected = format!("Incompatible {{ what: {what:?}, found: {value:?} }}");
        assert_eq!(found, expected, "{change}");
    }
}

/// Publica, aplica el cambio y devuelve lo que dice `verify`.
fn verified(change: &str) -> String {
    let folder = Folder::new();
    let mut store = empty_store(&folder);
    store.publish("a", &varied()).unwrap();
    store.publish("b", &table()).unwrap();
    store.publish("sin versiones", &table()).unwrap();
    store.delete("sin versiones", 1).unwrap();
    drop(store);
    let path = folder.file("a.zka");
    if !change.is_empty() {
        sql(&path, &format!("PRAGMA foreign_keys = OFF; {change};"));
    }
    match Store::open(&path).and_then(|store| store.verify()) {
        Ok(()) => "correcto".into(),
        Err(error) => format!("{error:?}"),
    }
}

#[test]
fn verify_loads_every_profile_and_checks_the_database() {
    assert_eq!(verified(""), "correcto");
    for change in [
        "UPDATE version SET digest = zeroblob(32) WHERE id = 2",
        // Filas huérfanas, que ninguna carga llega a leer.
        "DELETE FROM version WHERE id = 2",
        "UPDATE corpus SET last_version = 0 WHERE name = 'a'",
        "UPDATE corpus SET name = ' a' WHERE name = 'a'",
        "UPDATE corpus SET name = 'an' || char(771) WHERE name = 'a'",
    ] {
        let found = verified(change);
        assert!(found.starts_with("Corrupt"), "{change}: {found}");
    }
    let found = verified("UPDATE version SET codec = 2 WHERE id = 2");
    assert!(found.starts_with("Incompatible"), "{found}");
}

/// Un índice que no coincide con su tabla no se ve cargando los perfiles.
#[test]
fn verify_finds_damage_that_loading_does_not_see() {
    let folder = Folder::new();
    let path = folder.file("a.zka");
    let mut store = Store::create(&path).unwrap();
    store.publish("corpus señalado", &table()).unwrap();
    drop(store);
    let mut bytes = std::fs::read(&path).unwrap();
    let name = "corpus señalado".as_bytes();
    let found: Vec<_> = (0..bytes.len())
        .filter(|at| bytes[*at..].starts_with(name))
        .collect();
    // Una copia en la tabla y otra en su índice: se cambia solo una.
    assert_eq!(found.len(), 2);
    bytes[found[0]] = b'C';
    std::fs::write(&path, bytes).unwrap();
    let failed = Store::open(&path).unwrap().verify();
    assert!(
        matches!(failed, Err(StoreError::Corrupt { .. })),
        "{failed:?}"
    );
}

#[test]
fn a_backup_is_a_verified_copy_that_never_overwrites() {
    let folder = Folder::new();
    let mut store = empty_store(&folder);
    let profile = varied();
    store.publish("a", &profile).unwrap();
    let copy = folder.file("copia de ayer.zka");
    store.back_up(&copy).unwrap();
    assert_eq!(folder.names(), ["a.zka", "copia de ayer.zka"]);
    let restored = Store::open(&copy).unwrap();
    assert_eq!(restored.load("a", 1).unwrap(), profile);

    store.publish("b", &table()).unwrap();
    let before = std::fs::read(&copy).unwrap();
    let error = store.back_up(&copy).unwrap_err();
    assert_eq!(format!("{error:?}"), "AlreadyExists");
    assert_eq!(std::fs::read(&copy).unwrap(), before);
}

#[test]
fn a_failed_backup_leaves_neither_the_copy_nor_a_temporary_file() {
    let folder = Folder::new();
    let mut store = empty_store(&folder);
    store.publish("a", &table()).unwrap();
    sql(
        &folder.file("a.zka"),
        "UPDATE version SET digest = zeroblob(32)",
    );
    let failed = store.back_up(&folder.file("copia.zka")).unwrap_err();
    assert!(matches!(failed, StoreError::Corrupt { .. }), "{failed:?}");
    assert_eq!(folder.names(), ["a.zka"]);
    let nowhere = folder.file("no existe").join("copia.zka");
    let failed = store.back_up(&nowhere).unwrap_err();
    assert!(matches!(failed, StoreError::Storage(_)), "{failed:?}");
    assert_eq!(folder.names(), ["a.zka"]);
}

/// Abre, lista, verifica y carga. Devuelve el perfil si nada falló.
fn read_all(path: &std::path::Path) -> Result<CorpusProfile, StoreError> {
    let store = Store::open(path)?;
    store.list()?;
    store.verify()?;
    store.load("a", 1)
}

#[test]
fn a_truncated_store_is_an_error() {
    let folder = Folder::new();
    empty_store(&folder).publish("a", &varied()).unwrap();
    let bytes = std::fs::read(folder.file("a.zka")).unwrap();
    let cut = folder.file("cortado");
    let lengths = [
        0,
        1,
        16,
        99,
        100,
        512,
        4096,
        bytes.len() / 2,
        bytes.len() - 1,
    ];
    for length in lengths {
        std::fs::write(&cut, &bytes[..length]).unwrap();
        let found = read_all(&cut);
        assert!(
            matches!(
                found,
                Err(StoreError::NotAStore | StoreError::Corrupt { .. })
            ),
            "{length}: {found:?}"
        );
    }
}

/// Un byte alterado en cualquier sitio: error, o el mismo perfil si era un byte
/// sin uso. Nunca pánico ni otro perfil.
#[test]
fn a_flipped_byte_never_yields_another_profile() {
    let folder = Folder::new();
    let profile = varied();
    empty_store(&folder).publish("a", &profile).unwrap();
    let bytes = std::fs::read(folder.file("a.zka")).unwrap();
    let damaged = folder.file("dañado");
    let mut rejected = 0;
    for at in (0..bytes.len()).step_by(23) {
        let mut copy = bytes.clone();
        copy[at] ^= 0xff;
        std::fs::write(&damaged, copy).unwrap();
        match read_all(&damaged) {
            Ok(found) => assert_eq!(found, profile, "byte {at}"),
            Err(_) => rejected += 1,
        }
    }
    assert!(rejected > 100, "{rejected}");
}
