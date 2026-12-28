//! `corpus list`, `rename` y `delete`.

mod zka_common;
use zka_common::{assert_english, rows, Dir};

#[test]
fn corpora_are_listed_renamed_and_deleted() {
    let dir = Dir::new("gestión");
    dir.ok(&["corpus", "text", "b", "banana"]);
    dir.ok(&["corpus", "text", "a", "x"]);
    let list = || {
        let table = dir.ok(&["corpus", "list"]);
        let row = |line: &str| line.split_whitespace().collect::<Vec<_>>().join(" ");
        table.lines().skip(1).map(row).collect::<Vec<_>>()
    };
    assert_eq!(list(), ["a 1 1 1", "b 1 1 6"]);
    assert_english(&dir.ok(&["--lang", "en", "corpus", "list"]));

    dir.fails(6, &["corpus", "rename", "a", "b"]);
    dir.fails(3, &["corpus", "rename", "z", "y"]);
    dir.ok(&["corpus", "rename", "a", "c"]);
    assert_eq!(list(), ["b 1 1 6", "c 1 1 1"]);

    // Sin `--yes` no borra y dice qué borraría.
    let message = dir.fails(2, &["--lang", "en", "corpus", "delete", "b@1"]);
    assert!(
        message.contains("b@1") && message.contains("--yes"),
        "{message}"
    );
    assert!(message.contains('6'), "{message}");
    assert_english(&message);
    assert_eq!(list().len(), 2);
    dir.fails(2, &["corpus", "delete", "b", "--yes"]);
    dir.fails(3, &["corpus", "delete", "b@2", "--yes"]);
    dir.fails(3, &["corpus", "delete", "b@2"]);
    dir.ok(&["corpus", "delete", "b@1", "--yes"]);
    assert_eq!(list(), ["c 1 1 1"]);
    let table = dir.ok(&["stats", "show", "c", "--plain"]);
    assert_eq!(rows(&table), ["n1|x|1|1|100.00000000|100.00000000"]);
}

#[test]
fn documents_are_added_as_a_new_version_with_the_corpus_rules() {
    let dir = Dir::new("añadir");
    dir.write("uno.txt", "c d");
    dir.write("dos.txt", "e\nf\n");
    dir.fails(3, &["corpus", "add", "a", "uno.txt"]);
    dir.fails(3, &["corpus", "strip-fingerprints", "a"]);
    assert!(!dir.path("proyecto de prueba.zka").exists());
    dir.ok(&["corpus", "text", "a", "a b", "--remove", " "]);
    let summary = dir.ok(&["corpus", "add", "a", "uno.txt"]);
    assert_eq!(summary, "a@2 · documentos: 2 · grafemas: 4\n");
    // Desde la versión indicada, no desde la última.
    let summary = dir.ok(&["corpus", "add", "a@1", "dos.txt", "--lines"]);
    assert_eq!(summary, "a@3 · documentos: 3 · grafemas: 4\n");
    dir.fails(3, &["corpus", "add", "b", "uno.txt"]);
    dir.fails(3, &["corpus", "add", "a@9", "uno.txt"]);
    dir.fails(2, &["corpus", "add", "a", "uno.txt", "--remove", "c"]);
    dir.fails(4, &["corpus", "add", "a", "uno.txt", "--max-patterns", "1"]);
}

#[test]
fn a_corpus_without_fingerprints_accepts_no_more_documents() {
    let dir = Dir::new("sin huellas");
    dir.write("uno.txt", "c");
    dir.ok(&["corpus", "text", "a", "ab"]);
    let summary = dir.ok(&["corpus", "strip-fingerprints", "a"]);
    assert_eq!(summary, "a@2 · documentos: 1 · grafemas: 2\n");
    let message = dir.fails(4, &["--lang", "en", "corpus", "add", "a", "uno.txt"]);
    assert!(message.contains("fingerprints"), "{message}");
    assert_english(&message.replace("uno.txt", ""));
    dir.ok(&["corpus", "add", "a@1", "uno.txt"]);
    // La opción al crear hace lo mismo.
    dir.ok(&["corpus", "text", "b", "ab", "--no-fingerprints"]);
    dir.fails(4, &["corpus", "add", "b", "uno.txt"]);
}
