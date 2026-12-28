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

#[test]
fn rules_and_families_are_chosen_when_the_corpus_is_created() {
    let dir = Dir::new("reglas");
    let bigrams = |name| {
        let table = dir.ok(&["stats", "show", name, "--plain", "--family", "n2"]);
        rows(&table)
            .iter()
            .map(|row| row.split('|').nth(1).unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    dir.ok(&[
        "corpus", "text", "r", "a b-c", "--remove", " ", "--remove", "-",
    ]);
    assert_eq!(bigrams("r"), ["a b", "b c"]);
    dir.ok(&["corpus", "text", "b", "ab cd", "--boundary", " "]);
    assert_eq!(bigrams("b"), ["a b", "c d"]);
    dir.write("a.txt", "a b");
    dir.ok(&["corpus", "import", "i", "a.txt", "--remove", " "]);
    assert_eq!(bigrams("i"), ["a b"]);
    dir.ok(&["corpus", "text", "f", "abcd", "--families", "n1,s2"]);
    assert_eq!(
        rows(&dir.ok(&["stats", "show", "f", "--family", "s2", "--plain"])).len(),
        1
    );
    dir.fails(3, &["stats", "show", "f", "--family", "n2"]);
    for arguments in [
        &["--remove", "ab"][..],
        &["--remove", "a", "--boundary", "a"],
        &["--families", "n4"],
        &["--families", ""],
        &["--partitions", "0"],
        &["--partitions", "65537"],
        &["--max-patterns", "many"],
        &["--lines"],
    ] {
        let mut all = vec!["corpus", "text", "x", "a"];
        all.extend(arguments);
        dir.fails(2, &all);
    }
    dir.fails(4, &["corpus", "text", "x", "abc", "--max-patterns", "2"]);
    dir.write("tres.txt", "a\n\nbcdefgh\n");
    let arguments = [
        "--lang", "en", "corpus", "import", "x", "tres.txt", "--lines",
    ];
    let message = dir.fails(4, &[&arguments[..], &["--max-patterns", "8"]].concat());
    assert!(message.contains("tres.txt, line 3:"), "{message}");
    assert!(message.contains("--max-patterns"), "{message}");
}

#[test]
fn a_failure_of_the_whole_file_names_no_line() {
    let dir = Dir::new("archivo entero");
    dir.write("le.txt", b"\xff\xfea\0");
    dir.write("a.txt", "a\n");
    dir.ok(&["corpus", "text", "s", "a", "--no-fingerprints"]);
    let english = |arguments: &[&str]| {
        let message = dir.fails(4, &[&["--lang", "en"][..], arguments].concat());
        assert!(!message.contains(", line"), "{message}");
    };
    english(&[
        "corpus",
        "import",
        "c",
        "le.txt",
        "--lines",
        "--encoding",
        "utf-8",
    ]);
    english(&["corpus", "add", "s", "a.txt", "--lines"]);
}

/// PowerShell parte `n1,n2` en dos argumentos: también vale `+`.
#[test]
fn families_can_be_joined_with_a_plus_sign() {
    let dir = Dir::new("familias con más");
    dir.ok(&["corpus", "text", "f", "abcd", "--families", "n1+n2+n3+s1"]);
    dir.ok(&["corpus", "text", "g", "abcd", "--families=n1+s2,n2"]);
    let report = dir.ok(&["profile", "show", "f"]);
    assert!(
        report.contains("n1 (4), n2 (3), n3 (2), s1 (2)"),
        "{report}"
    );
    let report = dir.ok(&["profile", "show", "g"]);
    assert!(report.contains("n1 (4), n2 (3), s2 (1)"), "{report}");
    for families in ["n1+", "n1++n2", "n1 n2"] {
        dir.fails(2, &["corpus", "text", "x", "a", "--families", families]);
    }
    for lang in ["es", "en"] {
        let help = dir.ok(&["--lang", lang, "--help"]);
        assert!(help.contains("n1+n2+n3+s1"), "{help}");
    }
}

#[test]
fn a_subfolder_named_like_a_text_file_is_ignored() {
    let dir = Dir::new("subcarpeta txt");
    std::fs::create_dir_all(dir.path("carpeta/x.txt")).unwrap();
    dir.write("carpeta/a.txt", "a");
    let summary = dir.ok(&["corpus", "import", "c", "carpeta"]);
    assert_eq!(summary, "c@1 · documentos: 1 · grafemas: 1\n");
}

/// Un enlace roto no se salta en silencio. Crear enlaces en Windows pide
/// permisos.
#[cfg(unix)]
#[test]
fn a_text_entry_that_cannot_be_read_as_a_file_is_an_error() {
    let dir = Dir::new("enlace roto");
    std::fs::create_dir(dir.path("carpeta")).unwrap();
    dir.write("carpeta/a.txt", "a");
    std::os::unix::fs::symlink("no está", dir.path("carpeta/roto.txt")).unwrap();
    let message = dir.fails(1, &["corpus", "import", "c", "carpeta"]);
    assert!(message.contains("roto.txt"), "{message}");
    assert!(!dir.path("proyecto de prueba.zka").exists());
    // Un enlace bueno vale como el archivo al que lleva.
    std::fs::remove_file(dir.path("carpeta/roto.txt")).unwrap();
    std::os::unix::fs::symlink("a.txt", dir.path("carpeta/b.txt")).unwrap();
    let summary = dir.ok(&["corpus", "import", "c", "carpeta"]);
    assert!(summary.contains("documentos: 2"), "{summary}");
}
