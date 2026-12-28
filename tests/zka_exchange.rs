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
    // Tres patrones por familia, cuatro familias, y tres grafemas: 15.
    let message = dir.fails(4, &import("14"));
    assert!(
        message.contains("14") && message.contains("--max-patterns"),
        "{message}"
    );
    assert!(!dir.path("otro.zka").exists());
    let english = dir.fails(4, &[&["--lang", "en"][..], &import("14")].concat());
    assert!(english.contains("--max-patterns"), "{english}");
    dir.fails(2, &import("muchos"));
    dir.ok(&import("15"));
    for lang in ["es", "en"] {
        let help = dir.ok(&["--lang", lang, "--help"]);
        assert!(
            help.contains("--max-patterns N  (import, text, add, profile import)"),
            "{help}"
        );
    }
}
