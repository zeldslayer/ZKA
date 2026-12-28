//! `profile export` y `profile import`.

mod zka_common;
use zka_common::{assert_english, stderr, Dir};

/// Los archivos de la carpeta, sin contar el proyecto.
fn files(dir: &Dir) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(&dir.0)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| !name.ends_with(".zka"))
        .collect();
    names.sort();
    names
}

fn read(dir: &Dir, name: &str) -> String {
    std::fs::read_to_string(dir.path(name)).unwrap()
}

#[test]
fn a_profile_is_exported_and_says_what_the_file_holds() {
    let dir = Dir::new("exportar");
    dir.ok(&["corpus", "text", "es", "banana"]);
    let output = dir.run(&["profile", "export", "es", "año.json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let note = stderr(&output);
    for expected in ["n-gramas", "revelar", "sin huellas"] {
        assert!(note.contains(expected), "{expected}: {note}");
    }
    let text = read(&dir, "año.json");
    assert!(
        text.starts_with(r#"{"format":"ZKA-EXCHANGE","version":1,"#),
        "{text}"
    );
    assert!(text.contains(r#""fingerprints":null"#), "{text}");

    let output = dir.run(&[
        "--lang",
        "en",
        "profile",
        "export",
        "es@1",
        "con.json",
        "--with-fingerprints",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let note = stderr(&output);
    assert!(note.contains("with fingerprints"), "{note}");
    assert_english(&note.replace("con.json", ""));
    assert!(read(&dir, "con.json").contains(r#""fingerprints":[{"sha256":""#));

    dir.ok(&["compose", "sum", "s", "es"]);
    dir.ok(&["profile", "export", "compose:s", "s.json"]);
    assert!(read(&dir, "s.json").contains(r#""composite":{"name":"s""#));
}

#[test]
fn an_existing_file_is_only_replaced_on_request_and_a_failure_leaves_nothing() {
    let dir = Dir::new("escritura");
    dir.ok(&["corpus", "text", "es", "banana"]);
    dir.write("x.json", "otro");
    let message = dir.fails(6, &["profile", "export", "es", "x.json"]);
    assert!(
        message.contains("x.json") && message.contains("--overwrite"),
        "{message}"
    );
    assert_eq!(read(&dir, "x.json"), "otro");
    dir.ok(&["profile", "export", "es", "x.json", "--overwrite"]);
    assert!(read(&dir, "x.json").starts_with('{'));

    dir.fails(3, &["profile", "export", "nada", "y.json"]);
    dir.fails(3, &["profile", "export", "nada", "x.json", "--overwrite"]);
    dir.fails(1, &["profile", "export", "es", "no existe/y.json"]);
    std::fs::create_dir(dir.path("carpeta")).unwrap();
    dir.fails(6, &["profile", "export", "es", "carpeta"]);
    dir.fails(1, &["profile", "export", "es", "carpeta", "--overwrite"]);
    assert_eq!(files(&dir), ["carpeta", "x.json"]);
}

/// La orden sobre otro proyecto.
fn other<'a>(arguments: &[&'a str]) -> Vec<&'a str> {
    [&["--project", "otro.zka"][..], arguments].concat()
}

/// Exporta desde el proyecto de siempre un compuesto `m` de `es` y `abc`.
fn exported(dir: &Dir) {
    dir.ok(&["corpus", "text", "es", "banana"]);
    dir.ok(&["corpus", "text", "abc", "abc"]);
    dir.ok(&["compose", "mix", "m", "es=70", "abc=30"]);
    dir.ok(&["profile", "export", "compose:m", "m.json"]);
    dir.ok(&["profile", "export", "es", "es.json"]);
}

#[test]
fn an_exported_file_is_imported_into_another_project() {
    let dir = Dir::new("importar");
    exported(&dir);
    let out = dir.ok(&other(&["profile", "import", "m.json"]));
    assert_eq!(
        out,
        "abc@1 · documentos: 1 · grafemas: 3\nes@1 · documentos: 1 · grafemas: 6\ncompose:m@1\n"
    );
    dir.ok(&other(&["profile", "export", "compose:m", "vuelta.json"]));
    assert_eq!(read(&dir, "vuelta.json"), read(&dir, "m.json"));

    let out = dir.ok(&other(&["profile", "import", "es.json"]));
    assert_eq!(out, "es@1: ya estaba, idéntico\n");
    let out = dir.ok(&other(&["--lang", "en", "profile", "import", "es.json"]));
    assert_eq!(out, "es@1: already there, identical\n");

    // El nombre `es` con otro contenido.
    dir.ok(&["corpus", "text", "es", "bandana", "--new-version"]);
    dir.ok(&["profile", "export", "es", "otra.json"]);
    let message = dir.fails(6, &other(&["profile", "import", "otra.json"]));
    assert!(
        message.contains("es") && message.contains("--new-version"),
        "{message}"
    );
    let english = dir.fails(
        6,
        &other(&["--lang", "en", "profile", "import", "otra.json"]),
    );
    assert_english(&english.replace(" es ", " "));
    let out = dir.ok(&other(&["profile", "import", "otra.json", "--new-version"]));
    assert!(out.starts_with("es@2 · "), "{out}");
    let out = dir.ok(&other(&[
        "profile",
        "import",
        "otra.json",
        "--name",
        "nuevo",
    ]));
    assert!(out.starts_with("nuevo@1 · "), "{out}");
    let out = dir.ok(&other(&["profile", "import", "m.json", "--name=m2"]));
    assert!(out.ends_with("compose:m2@1\n"), "{out}");
    dir.ok(&other(&["project", "verify"]));
}

#[test]
fn a_file_that_cannot_be_imported_publishes_nothing() {
    let dir = Dir::new("importar mal");
    exported(&dir);
    let good = read(&dir, "es.json");
    dir.write(
        "campo.json",
        good.replacen(r#""rules":[]"#, r#""rules":[],"x":1"#, 1),
    );
    dir.write(
        "suma.json",
        good.replacen(r#""graphemes":"6""#, r#""graphemes":"7""#, 1),
    );
    dir.write(
        "versión.json",
        good.replacen(r#""version":1,"#, r#""version":2,"#, 1),
    );
    dir.write("vacío.json", "");
    for (file, spanish, english) in [
        ("campo.json", "columna", "column"),
        ("suma.json", "corpora[0]", "corpora[0]"),
        ("versión.json", "no admite", "does not support"),
        ("vacío.json", "intercambio", "exchange"),
    ] {
        let message = dir.fails(4, &other(&["profile", "import", file]));
        assert!(
            message.contains(file) && message.contains(spanish),
            "{message}"
        );
        let message = dir.fails(4, &other(&["--lang", "en", "profile", "import", file]));
        assert!(message.contains(english), "{message}");
    }
    dir.fails(1, &other(&["profile", "import", "no está.json"]));
    for name in ["x@2", "compose:x", " x"] {
        dir.fails(2, &other(&["profile", "import", "es.json", "--name", name]));
    }
    assert!(!dir.path("otro.zka").exists());
}

#[test]
fn the_help_names_the_commands_and_their_options() {
    let dir = Dir::new("ayuda del intercambio");
    for lang in ["es", "en"] {
        let help = dir.ok(&["--lang", lang, "--help"]);
        for expected in [
            "export ",
            "import ",
            "--overwrite",
            "--with-fingerprints",
            "--name",
        ] {
            assert!(help.contains(expected), "{expected}: {help}");
        }
        for group in ["profile", "project"] {
            let help = dir.ok(&["--lang", lang, group]);
            assert!(
                help.contains("export ") && help.contains("import "),
                "{help}"
            );
        }
    }
}

#[test]
fn the_limit_of_patterns_of_an_import_can_be_changed() {
    let dir = Dir::new("límite de patrones");
    dir.ok(&["corpus", "text", "es", "banana"]);
    dir.ok(&["profile", "export", "es", "es.json"]);
    let import =
        |limit: &'static str| other(&["profile", "import", "es.json", "--max-patterns", limit]);
    // Los 12 patrones, los 3 grafemas y los demás elementos de lista: 32.
    let message = dir.fails(4, &import("31"));
    assert!(
        message.contains("31") && message.contains("--max-patterns"),
        "{message}"
    );
    assert!(!dir.path("otro.zka").exists());
    let english = dir.fails(4, &[&["--lang", "en"][..], &import("31")].concat());
    assert!(english.contains("--max-patterns"), "{english}");
    dir.fails(2, &import("muchos"));
    dir.ok(&import("32"));
    for lang in ["es", "en"] {
        let help = dir.ok(&["--lang", lang, "--help"]);
        assert!(
            help.contains("--max-patterns N  (import, text, add, profile import)"),
            "{help}"
        );
    }
}

#[test]
fn what_is_wrong_in_an_exchange_file_is_said_in_both_languages() {
    let dir = Dir::new("detalle");
    exported(&dir);
    let (one, mix) = (read(&dir, "es.json"), read(&dir, "m.json"));
    let changed = |file: &str, from: &str, to: &str| {
        assert!(file.contains(from), "{from}");
        file.replacen(from, to, 1)
    };
    for (name, content, spanish, english) in [
        (
            "a.json",
            changed(
                &one,
                r#""name":"es","version":1"#,
                r#""name":"es","version":0"#,
            ),
            "la versión 0 no existe",
            "there is no version 0",
        ),
        (
            "b.json",
            changed(&one, r#""documents":"1"}]"#, r#""documents":"2"}]"#),
            "las codificaciones no suman los documentos",
            "the encodings do not add up to the documents",
        ),
        (
            "c.json",
            changed(
                &one,
                r#""rules":[]"#,
                r#""rules":[{"grapheme":"xy","action":"remove"}]"#,
            ),
            "la regla no es un solo grafema",
            "not a single grapheme",
        ),
        (
            "d.json",
            changed(&mix, r#""weight":"30""#, r#""weight":"0""#).replacen(
                r#""weight":"70""#,
                r#""weight":"0""#,
                1,
            ),
            "ningún peso es positivo",
            "no weight is positive",
        ),
        (
            "e.json",
            changed(&one, r#""total":"1""#, r#""total":"01""#),
            "número no canónico",
            "number not in canonical form",
        ),
        (
            "f.json",
            changed(&one, r#"[2,"2"]"#, r#"[5000000000,"2"]"#),
            "identificador fuera",
            "identifier out of range",
        ),
        (
            "g.json",
            changed(&one, r#"[2,"2"]"#, r#"["2"]"#),
            "de 1 a 3 identificadores",
            "1 to 3 identifiers",
        ),
    ] {
        dir.write(name, content);
        let message = dir.fails(4, &other(&["profile", "import", name]));
        assert!(message.contains(spanish), "{message}");
        let message = dir.fails(4, &other(&["--lang", "en", "profile", "import", name]));
        assert!(message.contains(english), "{message}");
        assert_english(&message.replace(name, ""));
    }
    // El texto del lector de JSON se cita tal cual, con lo demás en su idioma.
    dir.write("h.json", changed(&one, r#""rules":[]"#, r#""rules":{}"#));
    let message = dir.fails(4, &other(&["profile", "import", "h.json"]));
    assert!(
        message.contains("el lector de JSON dice «invalid type: map"),
        "{message}"
    );
    let message = dir.fails(4, &other(&["--lang", "en", "profile", "import", "h.json"]));
    assert!(
        message.contains("the JSON reader says \"invalid type: map"),
        "{message}"
    );
    assert_english(&message);
}

#[test]
fn external_statistics_travel_to_another_project() {
    let from = Dir::new("externa origen");
    from.write("t.csv", "pattern,share_percent\ne,12.5\nt,9.1\n");
    from.ok(&["stats", "import", "es", "t.csv", "--source", "Autor"]);
    let output = from.run(&["profile", "export", "external:es", "x.json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let note = stderr(&output);
    for expected in ["procedencia", "tablas de n-gramas", "revelar"] {
        assert!(note.contains(expected), "{expected}: {note}");
    }
    assert!(!note.contains("huellas"), "{note}");
    let text = read(&from, "x.json");
    assert!(text.contains(r#""external":{"name":"es""#), "{text}");

    let to = Dir::new("externa destino");
    to.write("x.json", &text);
    let found = to.ok(&["profile", "import", "x.json"]);
    assert_eq!(found, "external:es@1\n");
    let found = to.ok(&["profile", "import", "x.json"]);
    assert_eq!(found, "external:es@1: ya estaba, idéntico\n");
    let shown = to.ok(&["stats", "show", "external:es", "--plain"]);
    assert!(
        shown.contains("n1\te\t\t\t12.50000000\t12.50000000"),
        "{shown}"
    );

    to.write("y.csv", "pattern,share_percent\na,1\n");
    to.ok(&["stats", "import", "otra", "y.csv", "--source", "Autor"]);
    let message = to.fails(6, &["profile", "import", "x.json", "--name", "otra"]);
    assert!(
        message.contains("estadística externa") && message.contains("--new-version"),
        "{message}"
    );
    let found = to.ok(&[
        "--lang",
        "en",
        "profile",
        "import",
        "x.json",
        "--name",
        "otra",
        "--new-version",
    ]);
    assert_eq!(found, "external:otra@2\n");
    to.fails(2, &["profile", "import", "x.json", "--name", "external:z"]);
}
