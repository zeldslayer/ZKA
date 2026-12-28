//! U7-A: el formato de intercambio, por la biblioteca.

use std::path::{Path, PathBuf};

use zka_core::corpus::{Action, Profile};
use zka_core::exchange::{Document, ExchangeError, ReadLimits};
use zka_core::import::{EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::{Selection, Store};

/// Un proyecto vacío y propio, que se borra al terminar.
struct Project {
    store: Option<Store>,
    path: PathBuf,
}

impl Project {
    fn new(name: &str) -> Self {
        let file = format!("u7-{name}-{}.zka", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(file);
        let _ = std::fs::remove_file(&path);
        let store = Some(Store::create(&path).unwrap());
        Self { store, path }
    }

    fn store(&mut self) -> &mut Store {
        self.store.as_mut().unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        // Windows no borra un archivo abierto.
        self.store = None;
        let _ = std::fs::remove_file(&self.path);
    }
}

fn builder() -> ProfileBuilder {
    let skip = Family::Skipgrams(1.try_into().unwrap());
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams, Family::Bigrams, Family::Trigrams, skip],
    };
    let limits = Limits {
        max_grapheme_bytes: 64,
        max_entries: 1000,
    };
    ProfileBuilder::new(configuration, PartitionCount::default(), limits)
}

fn banana() -> CorpusProfile {
    builder().add_text(&["banana"]).unwrap().finish()
}

fn written(document: &Document) -> String {
    let mut bytes = Vec::new();
    document.write(&mut bytes).unwrap();
    String::from_utf8(bytes).unwrap()
}

/// Los campos del ejemplo de `ENCARGO-U7.md` para `banana`, con `invisible` y
/// `rules` vacíos. El resumen lo calculó aparte un programa en Python desde la
/// forma canónica de `U4.md`.
const BANANA: &str = concat!(
    r#"{"format":"ZKA-EXCHANGE","version":1,"program":"0.1.0","unicode":"18.0.0","#,
    r#""fingerprint_scheme":"KLS-FP/1","#,
    r#""corpora":[{"name":"es","version":1,"program":"0.1.0","partition_count":256,"#,
    r#""families":["n1","n2","n3","s1"],"rules":[],"#,
    r#""documents":{"total":"1","unique":"1","files":"0","lines":"0","texts":"1","empty_lines":"0"},"#,
    r#""observations":{"encodings":[{"encoding":"utf-8","documents":"1"}],"byte_order_marks":"0","#,
    r#""line_endings_changed":"0","composition_changed":"0","repaired_documents":"0","#,
    r#""replacements":"0","invisible":[]},"#,
    r#""fingerprints":null,"#,
    r#""totals":{"graphemes":"6","windows":["6","5","4","4"]},"#,
    r#""graphemes":["a","b","n"],"#,
    r#""partitions":[{"index":22,"documents":"1","unique":"1","graphemes":"6","families":["#,
    r#"{"windows":"6","patterns":[[0,"3"],[1,"1"],[2,"2"]]},"#,
    r#"{"windows":"5","patterns":[[0,2,"2"],[1,0,"1"],[2,0,"2"]]},"#,
    r#"{"windows":"4","patterns":[[0,2,0,"2"],[1,0,2,"1"],[2,0,2,"1"]]},"#,
    r#"{"windows":"4","patterns":[[0,0,"2"],[1,2,"1"],[2,2,"1"]]}]}],"#,
    r#""empty_partitions":[[0,21],[23,255]],"#,
    r#""sha256":"c58d6584d9d6048ab52ec62b71f6f8258dc54bd3234e04366614ced2ed57c81f"}],"#,
    r#""composite":null}"#
);

#[test]
fn a_corpus_is_written_as_in_the_contract() {
    let mut project = Project::new("banana");
    project.store().publish("es", &banana()).unwrap();
    let document = project
        .store()
        .export(Selection::Corpus("es", 1), false)
        .unwrap();
    assert_eq!(written(&document), BANANA);
}

fn options() -> Options {
    Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Replace,
        max_text_bytes: 1000,
    }
}

/// Con de todo: reglas de las tres clases y una de grafema largo, líneas
/// repetidas y vacías, invisibles, sustituciones, skipgrams de dos tamaños, K
/// propio y particiones vacías.
fn varied() -> CorpusProfile {
    let rules = [
        ("q\u{303}", Action::Remove),
        (" ", Action::Boundary),
        ("z", Action::Preserve),
    ];
    let configuration = Configuration {
        processing: Profile::new(rules).unwrap(),
        families: [1, 3]
            .map(|between| Family::Skipgrams(between.try_into().unwrap()))
            .into_iter()
            .chain([Family::Unigrams, Family::Bigrams])
            .collect(),
    };
    let limits = Limits {
        max_grapheme_bytes: 64,
        max_entries: 1000,
    };
    let partitions = PartitionCount::new(7).unwrap();
    let source = b"\xef\xbb\xbfe\xcc\x81 za\r\n\n\"\\\t q\xcc\x83a\n\xff\xc2\xa0b\ne\xcc\x81 za\n";
    ProfileBuilder::new(configuration, partitions, limits)
        .add_lines(&source[..], options())
        .unwrap()
        .add_text(&["ab", "ab\u{200b}"])
        .unwrap()
        .finish()
}

fn read(text: &str) -> Document {
    Document::read(text.as_bytes(), &ReadLimits::default()).unwrap()
}

#[test]
fn what_is_read_is_what_was_exported() {
    let mut project = Project::new("vuelta");
    let empty = builder().finish();
    for (name, profile) in [("v", varied()), ("vacío", empty)] {
        project.store().publish(name, &profile).unwrap();
        for fingerprints in [false, true] {
            let selection = Selection::Corpus(name, 1);
            let document = project.store().export(selection, fingerprints).unwrap();
            let text = written(&document);
            assert_eq!(read(&text), document, "{text}");
            assert_eq!(written(&read(&text)), text);
            let again = project.store().export(selection, fingerprints).unwrap();
            assert_eq!(written(&again), text);
            let found = document.corpora().next().unwrap();
            let expected = if fingerprints {
                profile.clone()
            } else {
                profile.without_fingerprints()
            };
            assert_eq!(found.profile, expected);
            assert_eq!(found.profile.folds(3), expected.folds(3));
        }
    }
}

/// El error de leer `BANANA` con un cambio, que tiene que notarse.
fn refused(change: &str, from: &str, to: &str) -> ExchangeError {
    assert!(BANANA.contains(from), "{change}: {from}");
    let text = BANANA.replacen(from, to, 1);
    let found = Document::read(text.as_bytes(), &ReadLimits::default());
    found.expect_err(change)
}

#[test]
fn only_the_fields_of_the_contract_are_read() {
    assert_eq!(written(&read(BANANA)), BANANA);
    for (change, from, to) in [
        (
            "desconocido arriba",
            r#""version":1,"#,
            r#""version":1,"x":1,"#,
        ),
        (
            "desconocido en corpus",
            r#""rules":[],"#,
            r#""rules":[],"path":"a","#,
        ),
        (
            "desconocido en partición",
            r#""index":22,"#,
            r#""index":22,"x":"1","#,
        ),
        ("repetido", r#""version":1,"#, r#""version":1,"version":1,"#),
        (
            "repetido en partición",
            r#""index":22,"#,
            r#""index":22,"index":22,"#,
        ),
        ("falta", r#""unicode":"18.0.0","#, ""),
        ("faltan las huellas", r#""fingerprints":null,"#, ""),
        ("falta el compuesto", r#","composite":null"#, ""),
        ("tipo", r#""total":"1""#, r#""total":1"#),
        ("índice en texto", r#""index":22"#, r#""index":"22""#),
        ("índice con decimales", r#""index":22"#, r#""index":22.0"#),
        (
            "lista por objeto",
            r#"{"graphemes":"6","windows":["6","5","4","4"]}"#,
            r#"["6",["6","5","4","4"]]"#,
        ),
        (
            "lista por bloque",
            r#"{"windows":"6","patterns":[[0,"3"],[1,"1"],[2,"2"]]}"#,
            r#"["6",[[0,"3"],[1,"1"],[2,"2"]]]"#,
        ),
        ("tramo de tres", r#"[23,255]"#, r#"[23,255,1]"#),
        ("patrón sin conteo", r#"[0,"3"]"#, "[0]"),
        ("patrón sin identificadores", r#"[0,"3"]"#, r#"["3"]"#),
        ("patrón con cola", r#"[0,"3"]"#, r#"[0,"3",1]"#),
        (
            "detrás sobra",
            r#""composite":null}"#,
            r#""composite":null}{}"#,
        ),
        ("con marca", r#"{"format""#, "\u{feff}{\"format\""),
    ] {
        let error = refused(change, from, to);
        assert!(
            matches!(error, ExchangeError::Syntax { line: 1, column, .. } if column > 0),
            "{change}: {error:?}"
        );
    }
}

#[test]
fn another_format_or_version_is_not_reinterpreted() {
    for (field, from, to) in [
        ("format", "ZKA-EXCHANGE", "ZKA-OTHER"),
        (
            "version",
            r#""version":1,"program""#,
            r#""version":2,"program""#,
        ),
        ("unicode", "18.0.0", "17.0.0"),
        ("fingerprint_scheme", "KLS-FP/1", "KLS-FP/2"),
    ] {
        let error = refused(field, from, to);
        assert!(
            matches!(&error, ExchangeError::Unsupported { field: found, .. } if *found == field),
            "{field}: {error:?}"
        );
    }
    // Otra versión puede traer otros campos: se dice que es otra versión.
    let newer = BANANA.replacen(
        r#""version":1,"program""#,
        r#""version":2,"new":0,"program""#,
        1,
    );
    let error = Document::read(newer.as_bytes(), &ReadLimits::default()).unwrap_err();
    assert!(
        matches!(
            error,
            ExchangeError::Unsupported {
                field: "version",
                ..
            }
        ),
        "{error:?}"
    );
}

#[test]
fn numbers_and_names_have_one_spelling() {
    for (change, from, to) in [
        ("cero delante", r#""total":"1""#, r#""total":"01""#),
        ("signo", r#""total":"1""#, r#""total":"+1""#),
        ("espacio", r#""total":"1""#, r#""total":" 1""#),
        ("vacío", r#""total":"1""#, r#""total":"""#),
        (
            "más de 64 bits",
            r#""total":"1""#,
            r#""total":"18446744073709551616""#,
        ),
        ("conteo de un patrón", r#"[0,"3"]"#, r#"[0,"03"]"#),
        ("conteo como número", r#"[0,"3"]"#, "[0,3]"),
        ("separación", r#""s1"]"#, r#""s01"]"#),
        ("separación con signo", r#""s1"]"#, r#""s+1"]"#),
        ("separación cero", r#""s1"]"#, r#""s0"]"#),
        (
            "carácter en minúsculas",
            r#""invisible":[]"#,
            r#""invisible":[{"character":"U+00a0","occurrences":"1"}]"#,
        ),
        (
            "carácter corto",
            r#""invisible":[]"#,
            r#""invisible":[{"character":"U+A0","occurrences":"1"}]"#,
        ),
        (
            "carácter largo",
            r#""invisible":[]"#,
            r#""invisible":[{"character":"U+000A0","occurrences":"1"}]"#,
        ),
        (
            "acción",
            r#""rules":[]"#,
            r#""rules":[{"grapheme":"a","action":"Remove"}]"#,
        ),
    ] {
        let error = refused(change, from, to);
        assert!(
            matches!(
                error,
                ExchangeError::Syntax { .. } | ExchangeError::Invalid { .. }
            ),
            "{change}: {error:?}"
        );
        // El resumen no es lo que lo detecta.
        assert!(!error.to_string().contains("resumen"), "{change}: {error}");
    }
}

#[test]
fn a_fingerprint_is_lowercase_hexadecimal() {
    let mut project = Project::new("huella");
    project.store().publish("es", &banana()).unwrap();
    let document = project
        .store()
        .export(Selection::Corpus("es", 1), true)
        .unwrap();
    let text = written(&document);
    let print = "f11eb5ae2d92e71627cd980252b15c2011cfe40b25e98634a306b5c40fda7bdb";
    assert!(text.contains(&format!(
        r#""fingerprints":[{{"sha256":"{print}","copies":"1"}}]"#
    )));
    assert!(text.contains("e27bb284f01e693797f2cb630263435ad24317a69e6e652082dfe03e17fe81a1"));
    for wrong in [
        print.to_uppercase(),
        format!("+{}", &print[1..]),
        print[2..].into(),
    ] {
        let changed = text.replace(print, &wrong);
        let found = Document::read(changed.as_bytes(), &ReadLimits::default());
        let error = found.expect_err(&wrong).to_string();
        assert!(error.contains("huella"), "{wrong}: {error}");
    }
}
