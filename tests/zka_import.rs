//! `corpus import`: archivos, carpetas, líneas, codificaciones y errores.

mod zka_common;
use zka_common::{assert_english, rows, stderr, Dir};

fn patterns(dir: &Dir, name: &str) -> Vec<String> {
    let table = dir.ok(&["stats", "show", name, "--plain", "--sort", "pattern"]);
    let short = |row: &String| row.split('|').skip(1).take(2).collect::<Vec<_>>().join("=");
    rows(&table).iter().map(short).collect()
}

#[test]
fn files_and_folders_become_documents() {
    let dir = Dir::new("archivos");
    dir.write("uno.txt", "aa\n");
    std::fs::create_dir_all(dir.path("carpeta con texto/dentro")).unwrap();
    dir.write("carpeta con texto/b.TXT", "b");
    dir.write("carpeta con texto/c.txt", "c");
    dir.write("carpeta con texto/d.md", "d");
    dir.write("carpeta con texto/dentro/e.txt", "e");
    let summary = dir.ok(&["corpus", "import", "c", "uno.txt", "carpeta con texto"]);
    assert_eq!(summary, "c@1 · documentos: 3 · grafemas: 5\n");
    assert_eq!(patterns(&dir, "c"), ["\\u{a}=1", "a=2", "b=1", "c=1"]);
    dir.fails(6, &["corpus", "import", "c", "uno.txt"]);
    dir.ok(&["corpus", "import", "c", "uno.txt", "--new-version"]);
}

#[test]
fn each_line_can_be_a_document() {
    let dir = Dir::new("líneas");
    dir.write("a.txt", "ab\n\ncd\r\nef");
    let summary = dir.ok(&["corpus", "import", "c", "a.txt", "--lines"]);
    assert_eq!(summary, "c@1 · documentos: 3 · grafemas: 6\n");
}

#[test]
fn the_encoding_is_detected_by_its_mark_or_chosen() {
    let dir = Dir::new("codificación");
    dir.write("le.txt", b"\xff\xfea\0b\0");
    dir.write("be.txt", b"\0a\0b");
    dir.write("ansi.txt", b"a\xf1");
    dir.ok(&["corpus", "import", "le", "le.txt"]);
    dir.ok(&["corpus", "import", "be", "be.txt", "--encoding", "utf-16be"]);
    dir.ok(&[
        "corpus",
        "import",
        "w",
        "ansi.txt",
        "--encoding",
        "windows-1252",
    ]);
    assert_eq!(patterns(&dir, "le"), ["a=1", "b=1"]);
    assert_eq!(patterns(&dir, "be"), ["a=1", "b=1"]);
    assert_eq!(patterns(&dir, "w"), ["a=1", "\u{f1}=1"]);
    dir.fails(
        4,
        &["corpus", "import", "x", "le.txt", "--encoding", "utf-8"],
    );
    dir.fails(4, &["corpus", "import", "x", "ansi.txt"]);
    dir.fails(
        2,
        &["corpus", "import", "x", "le.txt", "--encoding", "latin1"],
    );
    let output = dir.run(&["corpus", "import", "r", "ansi.txt", "--replace-invalid"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("sustituidos: 1"),
        "{}",
        stderr(&output)
    );
    dir.write("nbsp.txt", "a\u{a0}\u{a0}");
    let output = dir.run(&["--lang", "en", "corpus", "import", "i", "nbsp.txt"]);
    assert!(stderr(&output).contains("U+00A0 ×2"), "{}", stderr(&output));
    assert_english(&stderr(&output));
}

#[test]
fn a_failure_says_which_path_and_line_and_publishes_nothing() {
    let dir = Dir::new("fallos");
    dir.write("bien.txt", "uno\n\ndos\n");
    dir.write("mal.txt", b"ab\n\n\ncd\r\nx \xff\n");
    let long = format!("a\n\ne{}\n", "\u{301}".repeat(40_000));
    dir.write("largo.txt", long);
    dir.write("ancho.txt", b"\xff\xfea\0\n\0\n\0b\0\0\xdc\n\0");
    let english = |arguments: &[&str], code, path: &str, line: &str| {
        let mut all = vec!["--lang", "en", "corpus", "import", "c"];
        all.extend(arguments);
        let message = dir.fails(code, &all);
        assert!(message.contains(path), "{message}");
        assert!(message.contains(line), "{message}");
        assert_english(&message.replace(path, ""));
        message
    };
    english(&["bien.txt", "mal.txt", "--lines"], 4, "mal.txt", "line 5:");
    english(
        &["bien.txt", "largo.txt", "--lines"],
        4,
        "largo.txt",
        "line 3:",
    );
    english(&["ancho.txt", "--lines"], 4, "ancho.txt", "line 3:");
    let message = english(&["bien.txt", "mal.txt"], 4, "mal.txt", "byte ");
    assert!(!message.contains("line"), "{message}");
    english(&["bien.txt", "falta.txt"], 1, "falta.txt", "");
    english(&["falta.txt", "--lines"], 1, "falta.txt", "");
    std::fs::create_dir(dir.path("vacía")).unwrap();
    english(&["bien.txt", "vacía"], 4, "vacía", "");
    // Por nombre: el primero que falla es `a`.
    std::fs::create_dir(dir.path("sorted")).unwrap();
    dir.write("sorted/b.txt", b"\xff");
    dir.write("sorted/a.txt", b"\xff");
    english(&["sorted"], 4, "a.txt", "");
    assert!(!dir.path("proyecto de prueba.zka").exists());
}
