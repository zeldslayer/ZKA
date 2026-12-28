//! U7-A: el formato de intercambio, por la biblioteca.

use std::path::{Path, PathBuf};

use zka_core::composite::{Component, Composite, Processing, Reference};
use zka_core::corpus::{Action, Profile};
use zka_core::exchange::{Document, ExchangeError, ReadLimits};
use zka_core::import::{EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::{Arrival, Published, Selection, Store, StoreError};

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
    r#""composite":null,"external":null}"#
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
        ("falta la externa", r#","external":null"#, ""),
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
            r#""external":null}"#,
            r#""external":null}{}"#,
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

/// El motivo y el sitio del error de contenido de `text`.
fn content_error(change: &str, text: &str) -> (String, String) {
    let found = Document::read(text.as_bytes(), &ReadLimits::default());
    match found.expect_err(change) {
        ExchangeError::Invalid { place, reason } => (place, reason.to_string()),
        other => panic!("{change}: {other:?}"),
    }
}

#[test]
fn order_indexes_sums_and_ranges_must_hold() {
    const N1: &str = r#"[[0,"3"],[1,"1"],[2,"2"]]"#;
    for (change, from, to, expected) in [
        (
            "índice fuera",
            r#""index":22"#,
            r#""index":300"#,
            "fuera de K",
        ),
        (
            "patrones desordenados",
            N1,
            r#"[[1,"1"],[0,"3"],[2,"2"]]"#,
            "orden",
        ),
        (
            "patrón repetido",
            N1,
            r#"[[0,"3"],[1,"1"],[1,"1"],[2,"2"]]"#,
            "orden",
        ),
        (
            "identificador fuera",
            r#"[2,"2"]]}"#,
            r#"[3,"2"]]}"#,
            "diccionario",
        ),
        ("conteo cero", N1, r#"[[0,"3"],[1,"0"],[2,"2"]]"#, "cero"),
        (
            "longitud de otra familia",
            N1,
            r#"[[0,0,"3"],[1,0,"1"],[2,0,"2"]]"#,
            "grafemas",
        ),
        (
            "longitudes mezcladas",
            N1,
            r#"[[0,"3"],[1,0,"1"],[2,"2"]]"#,
            "grafemas",
        ),
        (
            "ventanas",
            r#""windows":"6","patterns""#,
            r#""windows":"7","patterns""#,
            "suma",
        ),
        (
            "sobra un bloque",
            r#"[2,2,"1"]]}]}]"#,
            r#"[2,2,"1"]]},{"windows":"0","patterns":[]}]}]"#,
            "bloques",
        ),
        (
            "total de grafemas",
            r#""totals":{"graphemes":"6""#,
            r#""totals":{"graphemes":"7""#,
            "totals",
        ),
        (
            "total de ventanas",
            r#"["6","5","4","4"]"#,
            r#"["6","5","4","5"]"#,
            "totals",
        ),
        (
            "falta un total",
            r#"["6","5","4","4"]"#,
            r#"["6","5","4"]"#,
            "totals",
        ),
        (
            "documentos",
            r#""total":"1""#,
            r#""total":"2""#,
            "documentos",
        ),
        (
            "distintos",
            r#""unique":"1","files""#,
            r#""unique":"2","files""#,
            "distintos",
        ),
        (
            "tramos de menos",
            r#"[[0,21],[23,255]]"#,
            r#"[[0,21]]"#,
            "tramos",
        ),
        (
            "tramos solapados",
            r#"[[0,21],[23,255]]"#,
            r#"[[0,22],[23,255]]"#,
            "tramos",
        ),
        (
            "tramo partido",
            r#"[[0,21],[23,255]]"#,
            r#"[[0,10],[11,21],[23,255]]"#,
            "tramos",
        ),
        (
            "tramo enorme",
            r#"[[0,21],[23,255]]"#,
            r#"[[0,4294967295]]"#,
            "tramos",
        ),
        (
            "K",
            r#""partition_count":256"#,
            r#""partition_count":65537"#,
            "particiones",
        ),
        (
            "familias desordenadas",
            r#"["n1","n2","#,
            r#"["n2","n1","#,
            "orden",
        ),
        (
            "diccionario",
            r#"["a","b","n"]"#,
            r#"["b","a","n"]"#,
            "diccionario",
        ),
        (
            "regla sin normalizar",
            r#""rules":[]"#,
            r#""rules":[{"grapheme":"e\u0301","action":"remove"}]"#,
            "reglas",
        ),
        (
            "reglas desordenadas",
            r#""rules":[]"#,
            r#""rules":[{"grapheme":"y","action":"remove"},{"grapheme":"x","action":"remove"}]"#,
            "reglas",
        ),
        (
            "codificación repetida",
            r#"{"encoding":"utf-8","documents":"1"}"#,
            r#"{"encoding":"utf-8","documents":"1"},{"encoding":"utf-8","documents":"1"}"#,
            "orden",
        ),
        (
            "invisibles desordenados",
            r#""invisible":[]"#,
            r#""invisible":[{"character":"U+200B","occurrences":"1"},{"character":"U+00A0","occurrences":"1"}]"#,
            "orden",
        ),
        (
            "huellas vacías",
            r#""fingerprints":null"#,
            r#""fingerprints":[]"#,
            "huellas",
        ),
        ("nombre", r#""name":"es""#, r#""name":" es""#, "nombre"),
        (
            "versión cero",
            r#""name":"es","version":1"#,
            r#""name":"es","version":0"#,
            "versión",
        ),
        (
            "resumen por el programa",
            r#""name":"es","version":1,"program":"0.1.0""#,
            r#""name":"es","version":1,"program":"0.1.1""#,
            "resumen",
        ),
        (
            "resumen por un grafema",
            r#"["a","b","n"]"#,
            r#"["a","b","o"]"#,
            "resumen",
        ),
    ] {
        assert!(BANANA.contains(from), "{change}");
        let (place, reason) = content_error(change, &BANANA.replacen(from, to, 1));
        assert!(place.starts_with("corpora[0]"), "{change}: {place}");
        let found = format!("{place}: {reason}");
        assert!(found.contains(expected), "{change}: {found}");
    }
}

/// El trozo de `text` desde `from` hasta antes de `to`.
fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    let start = text.find(from).unwrap();
    &text[start..start + text[start..].find(to).unwrap()]
}

#[test]
fn partitions_corpora_and_fingerprints_go_in_order_and_once() {
    let mut project = Project::new("orden");
    let profile = builder().add_text(&["banana"]).unwrap();
    let profile = profile.add_text(&["abc"]).unwrap().finish();
    project.store().publish("dos", &profile).unwrap();
    let document = project
        .store()
        .export(Selection::Corpus("dos", 1), true)
        .unwrap();
    let text = written(&document);

    let partitions = between(&text, r#"{"index":"#, r#"],"empty_partitions""#);
    let (first, second) = partitions.split_at(partitions[1..].find(r#"{"index":"#).unwrap() + 1);
    let first = first.trim_end_matches(',');
    for (change, changed) in [
        ("particiones cambiadas", format!("{second},{first}")),
        ("partición repetida", format!("{first},{first},{second}")),
    ] {
        let (_, reason) = content_error(change, &text.replace(partitions, &changed));
        assert!(reason.contains("orden"), "{change}: {reason}");
    }

    let prints = between(&text, r#"{"sha256":"#, r#"],"totals""#);
    let (first, second) = prints.split_once("},").unwrap();
    let swapped = format!("{second},{first}}}");
    let (_, reason) = content_error("huellas", &text.replace(prints, &swapped));
    assert!(reason.contains("orden"), "{reason}");

    let corpus = between(&text, r#"{"name":"#, r#"],"composite""#);
    for (change, changed) in [
        ("sin corpus", String::new()),
        (
            "dos corpus sin compuesto",
            format!(
                "{corpus},{}",
                corpus.replace(r#""name":"dos""#, r#""name":"tres""#)
            ),
        ),
    ] {
        let (place, _) = content_error(change, &text.replace(corpus, &changed));
        assert_eq!(place, "corpora", "{change}");
    }
}

#[test]
fn reading_stops_at_its_limits() {
    let within = |max_bytes, max_patterns| {
        let limits = ReadLimits {
            max_bytes,
            max_patterns,
        };
        Document::read(BANANA.as_bytes(), &limits)
    };
    let size = BANANA.len() as u64;
    // Todas las listas cuentan: 1 corpus, 4 familias, 1 codificación, 4 totales
    // de ventanas, 3 grafemas, 1 partición con 4 bloques, 12 patrones y 2
    // tramos vacíos.
    assert!(within(size, 32).is_ok());
    let found = within(size - 1, 32);
    assert!(
        matches!(found, Err(ExchangeError::TooLarge { max_bytes }) if max_bytes == size - 1),
        "{found:?}"
    );
    for max_patterns in [31, 2, 0] {
        let found = within(size, max_patterns);
        assert!(
            matches!(found, Err(ExchangeError::TooManyPatterns { .. })),
            "{found:?}"
        );
    }
    // Un archivo sin fin no se lee entero.
    let endless = std::io::Read::chain(&br#"{"format":""#[..], std::io::repeat(b'x'));
    let limits = ReadLimits {
        max_bytes: 100_000,
        max_patterns: 10,
    };
    let found = Document::read(endless, &limits);
    assert!(
        matches!(found, Err(ExchangeError::TooLarge { .. })),
        "{found:?}"
    );
}

#[test]
fn a_failure_to_read_is_not_a_bad_file() {
    struct Broken;
    impl std::io::Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::PermissionDenied.into())
        }
    }
    let found = Document::read(Broken, &ReadLimits::default());
    assert!(matches!(found, Err(ExchangeError::Io(_))), "{found:?}");
}

fn component(name: &str, profile: &CorpusProfile) -> Component {
    Component {
        reference: Reference {
            corpus: name.into(),
            version: 1,
        },
        profile: profile.clone(),
    }
}

/// `banana` como `es` y `varied` como `en`, mezclados 70/30, y sumados dos
/// corpus con las mismas reglas.
fn composites(project: &mut Project) {
    let (es, en) = (banana(), varied());
    let abc = builder().add_text(&["abc"]).unwrap().finish();
    let store = project.store();
    for (name, profile) in [("es", &es), ("en", &en), ("abc", &abc)] {
        store.publish(name, profile).unwrap();
    }
    let weighted = vec![(component("es", &es), 70.0), (component("en", &en), 30.0)];
    let mix = Composite::mix(weighted, Processing::MayDiffer).unwrap();
    store.publish_composite("mezcla", &mix).unwrap();
    let sum = Composite::sum(vec![component("es", &es), component("abc", &abc)]).unwrap();
    store.publish_composite("suma", &sum).unwrap();
}

#[test]
fn a_composite_travels_with_its_components() {
    let mut project = Project::new("compuesto");
    composites(&mut project);
    for (name, expected) in [
        (
            "mezcla",
            r#"],"composite":{"name":"mezcla","version":1,"mode":"mix","rules_may_differ":true,"components":[{"corpus":"en","version":1,"weight":"30"},{"corpus":"es","version":1,"weight":"70"}],"sha256":"5fdc13722b0b8579043ea21fbf146e8525147c6a7da2824a835d912a1062304c"},"external":null}"#,
        ),
        (
            "suma",
            r#"],"composite":{"name":"suma","version":1,"mode":"sum","rules_may_differ":false,"components":[{"corpus":"abc","version":1,"weight":null},{"corpus":"es","version":1,"weight":null}],"sha256":"8a37fa08913afbecc754270649d1917c3f40711268dab931f05e3b3b153cdd1a"},"external":null}"#,
        ),
    ] {
        let selection = Selection::Composite(name, 1);
        let document = project.store().export(selection, false).unwrap();
        let text = written(&document);
        assert!(text.ends_with(expected), "{text}");
        assert_eq!(read(&text), document);
        assert_eq!(written(&read(&text)), text);
        assert_eq!(document.composite(), Some((name, 1)));
        assert_eq!(document.corpora().len(), 2);
    }
}

#[test]
fn a_composite_that_does_not_hold_is_refused() {
    let mut project = Project::new("compuesto roto");
    composites(&mut project);
    let mut exported = |name| {
        let selection = Selection::Composite(name, 1);
        written(&project.store().export(selection, false).unwrap())
    };
    let (mix, sum) = (exported("mezcla"), exported("suma"));
    const EN: &str = r#"{"corpus":"en","version":1,"weight":"30"}"#;
    const ES: &str = r#"{"corpus":"es","version":1,"weight":"70"}"#;
    let swapped = format!("{ES},{EN}");
    for (change, text, from, to, expected) in [
        ("modo", &mix, r#""mode":"mix""#, r#""mode":"other""#, "modo"),
        (
            "nombre",
            &mix,
            r#""name":"mezcla""#,
            r#""name":"""#,
            "nombre",
        ),
        (
            "versión",
            &mix,
            r#""name":"mezcla","version":1"#,
            r#""name":"mezcla","version":0"#,
            "versión",
        ),
        (
            "orden",
            &mix,
            &format!("{EN},{ES}"),
            swapped.as_str(),
            "orden",
        ),
        (
            "componente repetido",
            &mix,
            EN,
            &format!("{EN},{EN}"),
            "orden",
        ),
        (
            "sin ese corpus",
            &mix,
            r#""corpus":"en","version":1"#,
            r#""corpus":"em","version":1"#,
            "corpus",
        ),
        ("corpus sobrante", &mix, &format!(",{ES}"), "", "corpus"),
        ("sin componentes", &mix, &format!("{EN},{ES}"), "", "corpus"),
        (
            "peso con ceros",
            &mix,
            r#""weight":"30""#,
            r#""weight":"30.0""#,
            "peso",
        ),
        (
            "peso exponencial",
            &mix,
            r#""weight":"30""#,
            r#""weight":"3e1""#,
            "peso",
        ),
        (
            "peso negativo",
            &mix,
            r#""weight":"30""#,
            r#""weight":"-30""#,
            "peso",
        ),
        (
            "peso infinito",
            &mix,
            r#""weight":"30""#,
            r#""weight":"inf""#,
            "peso",
        ),
        (
            "peso nulo en mezcla",
            &mix,
            r#""weight":"30""#,
            r#""weight":null"#,
            "peso",
        ),
        (
            "peso en suma",
            &sum,
            r#""weight":null"#,
            r#""weight":"1""#,
            "peso",
        ),
        (
            "reglas declaradas iguales",
            &mix,
            r#""rules_may_differ":true"#,
            r#""rules_may_differ":false"#,
            "reglas",
        ),
        (
            "suma con reglas distintas",
            &sum,
            r#""rules_may_differ":false"#,
            r#""rules_may_differ":true"#,
            "reglas",
        ),
    ] {
        assert!(text.contains(from), "{change}");
        let (place, reason) = content_error(change, &text.replacen(from, to, 1));
        let found = format!("{place}: {reason}");
        assert!(found.contains("composite"), "{change}: {found}");
        assert!(found.contains(expected), "{change}: {found}");
    }
    // El peso es obligatorio aunque sea nulo.
    let missing = sum.replacen(r#","weight":null"#, "", 1);
    let found = Document::read(missing.as_bytes(), &ReadLimits::default());
    assert!(
        matches!(found, Err(ExchangeError::Syntax { .. })),
        "{found:?}"
    );
}

fn published(name: &str, version: u32, reused: bool) -> Published {
    Published {
        name: name.into(),
        version,
        reused,
    }
}

fn exported(project: &mut Project, selection: Selection<'_>) -> Document {
    project.store().export(selection, true).unwrap()
}

const PLAIN: Arrival<'static> = Arrival {
    name: None,
    new_version: false,
};

#[test]
fn an_import_reproduces_the_composite_and_reuses_what_is_there() {
    let mut from = Project::new("origen");
    composites(&mut from);
    let document = exported(&mut from, Selection::Composite("mezcla", 1));
    let mut to = Project::new("destino");
    let imported = to.store().import(&document, &PLAIN).unwrap();
    assert_eq!(
        imported.corpora,
        [published("en", 1, false), published("es", 1, false)]
    );
    assert_eq!(imported.composite, Some(published("mezcla", 1, false)));
    let selection = Selection::Composite("mezcla", 1);
    assert_eq!(written(&exported(&mut to, selection)), written(&document));
    to.store().verify().unwrap();

    let again = to.store().import(&document, &PLAIN).unwrap();
    assert_eq!(
        again.corpora,
        [published("en", 1, true), published("es", 1, true)]
    );
    assert_eq!(again.composite, Some(published("mezcla", 1, true)));
    // Un corpus suelto también se reutiliza, sea cual sea su versión.
    let alone = exported(&mut from, Selection::Corpus("es", 1));
    to.store().publish("es", &varied()).unwrap();
    let again = to.store().import(&alone, &PLAIN).unwrap();
    assert_eq!(again.corpora, [published("es", 1, true)]);
    assert_eq!(again.composite, None);
    assert_eq!(to.store().list().unwrap().len(), 3);
}

#[test]
fn a_taken_name_is_a_conflict_that_publishes_nothing() {
    let mut from = Project::new("conflicto origen");
    composites(&mut from);
    let document = exported(&mut from, Selection::Composite("mezcla", 1));
    let mut to = Project::new("conflicto destino");
    // `es` es otra cosa; `en`, que va antes, no debe quedar publicado.
    to.store().publish("es", &varied()).unwrap();
    let before = (to.store().list().unwrap(), std::fs::read(&to.path).unwrap());
    let found = to.store().import(&document, &PLAIN);
    assert!(
        matches!(&found, Err(StoreError::ImportConflict { composite: false, name }) if name == "es"),
        "{found:?}"
    );
    assert_eq!(to.store().list().unwrap(), before.0);
    assert_eq!(std::fs::read(&to.path).unwrap(), before.1);

    let wanted = Arrival {
        new_version: true,
        ..PLAIN
    };
    let imported = to.store().import(&document, &wanted).unwrap();
    assert_eq!(
        imported.corpora,
        [published("en", 1, false), published("es", 2, false)]
    );
    let composite = to.store().load_composite("mezcla", 1).unwrap();
    let references: Vec<_> = composite
        .members()
        .iter()
        .map(|member| member.component().reference.to_string())
        .collect();
    assert_eq!(references, ["«en» (versión 1)", "«es» (versión 2)"]);

    // El compuesto también: el mismo nombre con otros pesos.
    let weighted = vec![(component("es", &banana()), 1.0)];
    let other = Composite::mix(weighted, Processing::MustMatch).unwrap();
    from.store().publish_composite("mezcla", &other).unwrap();
    let changed = exported(&mut from, Selection::Composite("mezcla", 2));
    let found = to.store().import(&changed, &PLAIN);
    assert!(
        matches!(&found, Err(StoreError::ImportConflict { composite: true, name }) if name == "mezcla"),
        "{found:?}"
    );
    let imported = to.store().import(&changed, &wanted).unwrap();
    assert_eq!(imported.composite, Some(published("mezcla", 2, false)));
    assert_eq!(imported.corpora, [published("es", 2, true)]);
}

#[test]
fn a_given_name_is_for_the_composite_or_else_for_the_corpus() {
    let mut from = Project::new("nombre origen");
    composites(&mut from);
    let mut to = Project::new("nombre destino");
    let named = Arrival {
        name: Some("otro"),
        ..PLAIN
    };
    let document = exported(&mut from, Selection::Composite("suma", 1));
    let imported = to.store().import(&document, &named).unwrap();
    assert_eq!(
        imported.corpora,
        [published("abc", 1, false), published("es", 1, false)]
    );
    assert_eq!(imported.composite, Some(published("otro", 1, false)));
    let document = exported(&mut from, Selection::Corpus("es", 1));
    let imported = to.store().import(&document, &named).unwrap();
    assert_eq!(imported.corpora, [published("otro", 1, false)]);
    let wrong = Arrival {
        name: Some(" otro"),
        ..PLAIN
    };
    let found = to.store().import(&document, &wrong);
    assert!(matches!(&found, Err(StoreError::InvalidName)), "{found:?}");
}

/// Dos versiones de un corpus en el mismo compuesto no chocan entre sí, y si
/// son idénticas siguen siendo dos componentes.
#[test]
fn two_versions_of_a_corpus_arrive_as_two() {
    let mut from = Project::new("dos versiones origen");
    for profile in [banana(), varied(), banana()] {
        from.store().publish("v", &profile).unwrap();
    }
    let version = |version, profile| Component {
        reference: Reference {
            corpus: "v".into(),
            version,
        },
        profile,
    };
    for (name, other) in [("distintas", varied()), ("iguales", banana())] {
        let second = if name == "iguales" { 3 } else { 2 };
        let weighted = vec![(version(1, banana()), 1.0), (version(second, other), 2.0)];
        let mix = Composite::mix(weighted, Processing::MayDiffer).unwrap();
        from.store().publish_composite(name, &mix).unwrap();
        let document = exported(&mut from, Selection::Composite(name, 1));
        let mut to = Project::new(name);
        let imported = to.store().import(&document, &PLAIN).unwrap();
        assert_eq!(
            imported.corpora,
            [published("v", 1, false), published("v", 2, false)],
            "{name}"
        );
        let again = to.store().import(&document, &PLAIN).unwrap();
        assert_eq!(
            again.corpora,
            [published("v", 1, true), published("v", 2, true)]
        );
        assert_eq!(again.composite, Some(published(name, 1, true)));
    }
}
