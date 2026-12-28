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
