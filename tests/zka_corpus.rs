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
