//! U7-C: la estadística externa en el intercambio, por la biblioteca.

use std::path::{Path, PathBuf};

use zka_core::exchange::{Document, ExchangeError, ReadLimits};
use zka_core::external::{ExternalProfile, Table, TableBuilder, Values};
use zka_core::statistics::Family;
use zka_core::store::{Arrival, Published, Selection, Store, StoreError};

/// Un proyecto vacío y propio, que se borra al terminar.
struct Project {
    store: Option<Store>,
    path: PathBuf,
}

impl Project {
    fn new(name: &str) -> Self {
        let file = format!("u7-externa-{name}-{}.zka", std::process::id());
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

fn pattern(graphemes: &str) -> Vec<String> {
    graphemes.chars().map(String::from).collect()
}

fn singles() -> Table {
    let mut table = TableBuilder::new(Family::Unigrams, Values::Percentages);
    for (found, percent) in [("t", "9.10"), ("e", "12.5")] {
        table
            .percent(pattern(found), percent.parse().unwrap())
            .unwrap();
    }
    table.finish(false).unwrap()
}

fn pairs() -> Table {
    let values = Values::Counts { total: Some(10) };
    let mut table = TableBuilder::new(Family::Bigrams, values);
    table.count(pattern("th"), 3).unwrap();
    table.count(pattern("he"), 1).unwrap();
    table.finish(false).unwrap()
}

fn profile() -> ExternalProfile {
    let source = Some("Autor, CC0".to_owned());
    ExternalProfile::new(source, vec![pairs(), singles()]).unwrap()
}

/// El resumen lo calculó aparte un programa en Python desde la forma canónica
/// `ZKA-EXTERNAL/1` de `docs/U7.md`.
const EXTERNAL: &str = concat!(
    r#"{"format":"ZKA-EXCHANGE","version":1,"program":"0.1.0","unicode":"18.0.0","#,
    r#""fingerprint_scheme":"KLS-FP/1","corpora":[],"composite":null,"#,
    r#""external":{"name":"con","version":1,"source":"Autor, CC0","tables":["#,
    r#"{"family":"n1","values":"percentages","total":null,"complete":false,"#,
    r#""patterns":[[["e"],"12.5"],[["t"],"9.1"]]},"#,
    r#"{"family":"n2","values":"counts","total":"10","complete":false,"#,
    r#""patterns":[[["h","e"],"1"],[["t","h"],"3"]]}],"#,
    r#""sha256":"ed5cc87afe926b704a901b7045a904b5f605bc7b1f70e7058c8a4c3721adbc9f"}}"#
);

fn written(document: &Document) -> String {
    let mut bytes = Vec::new();
    document.write(&mut bytes).unwrap();
    String::from_utf8(bytes).unwrap()
}

fn read(text: &str) -> Document {
    Document::read(text.as_bytes(), &ReadLimits::default()).unwrap()
}

fn exported(project: &mut Project, name: &str, version: u32) -> Document {
    let selection = Selection::External(name, version);
    project.store().export(selection, false).unwrap()
}

#[test]
fn external_statistics_are_written_as_in_the_contract_and_read_back() {
    let mut project = Project::new("contrato");
    project.store().publish_external("con", &profile()).unwrap();
    let document = exported(&mut project, "con", 1);
    assert_eq!(written(&document), EXTERNAL);
    assert_eq!(read(EXTERNAL), document);
    assert_eq!(document.external(), Some(("con", 1, &profile())));
    assert_eq!(document.corpora().len(), 0);
    assert_eq!(document.composite(), None);
}

#[test]
fn an_external_part_that_does_not_hold_is_refused() {
    for (change, from, to, place) in [
        (
            "porcentaje con cero de sobra",
            r#""9.1""#,
            r#""9.10""#,
            "external",
        ),
        (
            "porcentaje mayor que 100",
            r#""9.1""#,
            r#""101""#,
            "external",
        ),
        ("suma mayor que 100", r#""9.1""#, r#""99""#, "external"),
        ("conteo no canónico", r#""3""#, r#""03""#, "external"),
        (
            "total en porcentajes",
            r#""total":null"#,
            r#""total":"3""#,
            "external",
        ),
        (
            "total menor",
            r#""total":"10""#,
            r#""total":"3""#,
            "external",
        ),
        (
            "completa sin sumar",
            r#""total":"10","complete":false"#,
            r#""total":"10","complete":true"#,
            "external",
        ),
        ("clase desconocida", r#""counts""#, r#""ranks""#, "external"),
        ("familia desconocida", r#""n2""#, r#""n9""#, "external"),
        ("familia repetida", r#""n2""#, r#""n1""#, "external"),
        (
            "fuera de orden",
            r#"[["e"],"12.5"],[["t"],"9.1"]"#,
            r#"[["t"],"9.1"],[["e"],"12.5"]"#,
            "external",
        ),
        (
            "no es un grafema",
            r#"["h","e"]"#,
            r#"["h","ee"]"#,
            "external",
        ),
        ("longitud", r#"["h","e"]"#, r#"["h"]"#, "external"),
        ("procedencia vacía", r#""Autor, CC0""#, r#""""#, "external"),
        ("otro contenido", r#""Autor, CC0""#, r#""Otro""#, "external"),
        (
            "versión 0",
            r#""name":"con","version":1"#,
            r#""name":"con","version":0"#,
            "external",
        ),
        ("nombre", r#""name":"con""#, r#""name":" con""#, "external"),
        (
            "con corpus",
            r#""composite":null"#,
            r#""composite":{"name":"a","version":1,"mode":"sum","rules_may_differ":false,"components":[],"sha256":""}"#,
            "external",
        ),
    ] {
        assert!(EXTERNAL.contains(from), "{change}");
        let text = EXTERNAL.replacen(from, to, 1);
        match Document::read(text.as_bytes(), &ReadLimits::default()) {
            Err(ExchangeError::Invalid { place: found, .. }) => {
                assert!(found.starts_with(place), "{change}: {found}")
            }
            other => panic!("{change}: {other:?}"),
        }
    }
    for (change, from, to) in [
        (
            "campo de más",
            r#""complete":false,"#,
            r#""complete":false,"x":1,"#,
        ),
        ("sin total", r#""total":null,"#, ""),
        ("sin procedencia", r#""source":"Autor, CC0","#, ""),
        ("cuatro grafemas", r#"["h","e"]"#, r#"["h","e","e","e"]"#),
        ("fila de tres", r#"[["e"],"12.5"]"#, r#"[["e"],"12.5","1"]"#),
    ] {
        assert!(EXTERNAL.contains(from), "{change}");
        let text = EXTERNAL.replacen(from, to, 1);
        let found = Document::read(text.as_bytes(), &ReadLimits::default());
        assert!(
            matches!(found, Err(ExchangeError::Syntax { .. })),
            "{change}: {found:?}"
        );
    }
    let limits = ReadLimits {
        max_patterns: 3,
        ..ReadLimits::default()
    };
    let found = Document::read(EXTERNAL.as_bytes(), &limits);
    assert!(
        matches!(
            found,
            Err(ExchangeError::TooManyPatterns { max_patterns: 3 })
        ),
        "{found:?}"
    );
}

#[test]
fn an_imported_table_is_reused_or_is_a_conflict() {
    let document = read(EXTERNAL);
    let mut project = Project::new("destino");
    let plain = Arrival::default();
    let published = |name: &str, version, reused| {
        Some(Published {
            name: name.into(),
            version,
            reused,
        })
    };
    let imported = project.store().import(&document, &plain).unwrap();
    assert_eq!(imported.external, published("con", 1, false));
    assert_eq!(written(&exported(&mut project, "con", 1)), EXTERNAL);
    let again = project.store().import(&document, &plain).unwrap();
    assert_eq!(again.external, published("con", 1, true));
    project.store().verify().unwrap();

    let other = ExternalProfile::new(None, vec![singles()]).unwrap();
    project.store().publish_external("otra", &other).unwrap();
    let named = Arrival {
        name: Some("otra"),
        new_version: false,
    };
    let found = project.store().import(&document, &named);
    assert!(
        matches!(&found, Err(StoreError::ImportExternalConflict { name }) if name == "otra"),
        "{found:?}"
    );
    assert_eq!(project.store().list_external().unwrap().len(), 2);
    let named = Arrival {
        new_version: true,
        ..named
    };
    let imported = project.store().import(&document, &named).unwrap();
    assert_eq!(imported.external, published("otra", 2, false));
    let missing = project.store().export(Selection::External("con", 2), false);
    assert!(
        matches!(missing, Err(StoreError::UnknownProfile)),
        "{missing:?}"
    );
}
