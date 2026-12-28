//! `compose`, y la estadística de un compuesto.

mod zka_common;
use zka_common::{assert_english, rows, stderr, Dir};

fn two(name: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["corpus", "text", "banana", "banana"]);
    dir.ok(&["corpus", "text", "abc", "abc"]);
    dir
}

fn row(dir: &Dir, target: &str, family: &str, pattern: &str) -> String {
    let arguments = [
        "stats",
        "show",
        target,
        "--family",
        family,
        "--pattern",
        pattern,
    ];
    rows(&dir.ok(&[&arguments[..], &["--plain"]].concat()))[0].clone()
}

#[test]
fn a_mix_weighs_rates_and_has_no_counts() {
    let dir = two("mezcla");
    let summary = dir.ok(&["compose", "mix", "m", "banana=1", "abc=1"]);
    assert_eq!(summary, "m@1 · documentos: 2 · grafemas: —\n");
    assert!(row(&dir, "compose:m", "n1", "a").starts_with("n1|a|||41.66666667|"));
    assert_eq!(
        row(&dir, "compose:m@1", "n2", "an"),
        "n2|a n|||22.22222222|16.66666667"
    );
    assert_eq!(row(&dir, "compose:m", "n1", "z"), "n1|z|||0|0");
    let view = dir.ok(&["stats", "show", "compose:m", "--limit", "1"]);
    assert!(
        view.starts_with("compose:m@1 · n1 · ventanas — ·"),
        "{view}"
    );
    let cells: Vec<_> = view.lines().nth(2).unwrap().split_whitespace().collect();
    assert_eq!(cells, ["a", "—", "41,66666667", "41,66666667"]);
    dir.fails(3, &["stats", "show", "m"]);
    dir.fails(3, &["stats", "show", "compose:m@2"]);
    // Coma o punto en el peso, que va tras el último `=`.
    dir.ok(&["corpus", "text", "x=y", "z"]);
    dir.ok(&["compose", "mix", "p", "banana=0,5", "x=y=1.5"]);
    assert!(row(&dir, "compose:p", "n1", "z").starts_with("n1|z|||75.00000000|"));
}

#[test]
fn a_sum_adds_the_counts() {
    let dir = two("suma");
    let summary = dir.ok(&["compose", "sum", "s", "banana", "abc@1"]);
    assert_eq!(summary, "s@1 · documentos: 2 · grafemas: 9\n");
    assert_eq!(
        row(&dir, "compose:s", "n2", "an"),
        "n2|a n|2|7|28.57142857|22.22222222"
    );
}

#[test]
fn invalid_compositions_publish_nothing() {
    let dir = two("no válidas");
    for (code, arguments) in [
        (2, &["compose", "mix", "m", "banana"][..]),
        (2, &["compose", "mix", "m", "banana=x"]),
        (2, &["compose", "mix", "m"]),
        (2, &["compose", "sum", "m"]),
        (3, &["compose", "mix", "m", "nada=1"]),
        (3, &["compose", "sum", "m", "banana@7"]),
        (4, &["compose", "mix", "m", "banana=-1"]),
        (4, &["compose", "mix", "m", "banana=0", "abc=0"]),
        (4, &["compose", "sum", "m", "banana", "banana@1"]),
    ] {
        dir.fails(code, arguments);
        let english = [&["--lang", "en"][..], arguments].concat();
        assert_english(
            &dir.fails(code, &english)
                .replace("banana", "")
                .replace("nada", ""),
        );
    }
    assert_eq!(dir.ok(&["compose", "list"]).lines().count(), 1);
}

#[test]
fn different_rules_and_missing_families_are_reported() {
    let dir = two("reglas");
    dir.ok(&[
        "corpus",
        "text",
        "q",
        "a b",
        "--remove",
        " ",
        "--families",
        "n1",
    ]);
    dir.fails(4, &["compose", "sum", "s", "banana", "q"]);
    dir.fails(4, &["compose", "mix", "m", "banana=1", "q=1"]);
    let output = dir.run(&[
        "compose",
        "mix",
        "m",
        "banana=1",
        "q=1",
        "--allow-different-rules",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("reglas distintas"),
        "{}",
        stderr(&output)
    );
    let message = dir.fails(3, &["stats", "show", "compose:m", "--family", "n2"]);
    assert!(message.contains("q@1"), "{message}");
    assert!(!message.contains("banana@1"), "{message}");
}

#[test]
fn shared_documents_and_small_samples_with_weight_are_warned() {
    let dir = two("avisos");
    dir.ok(&["corpus", "text", "copia", "abc"]);
    let output = dir.run(&["--lang", "en", "compose", "mix", "m", "abc=1", "copia=1"]);
    let notes = stderr(&output);
    for expected in ["in common", "abc@1", "copia@1", "high weight"] {
        assert!(notes.contains(expected), "{expected}: {notes}");
    }
    assert_english(&notes.replace("copia", ""));
}

#[test]
fn composites_are_listed_renamed_and_deleted() {
    let dir = two("gestión de compuestos");
    dir.ok(&["compose", "mix", "m", "banana=0,5", "abc=1"]);
    dir.fails(6, &["compose", "sum", "m", "banana"]);
    dir.ok(&["compose", "sum", "m", "banana", "--new-version"]);
    let list = || {
        let table = dir.ok(&["compose", "list"]);
        let row = |line: &str| line.split_whitespace().collect::<Vec<_>>().join(" ");
        table.lines().skip(1).map(row).collect::<Vec<_>>()
    };
    assert_eq!(
        list(),
        ["m 1 mezcla abc@1=1, banana@1=0,5", "m 2 suma banana@1"]
    );
    assert_english(&dir.ok(&["--lang", "en", "compose", "list"]));
    dir.fails(6, &["corpus", "delete", "abc@1", "--yes"]);
    dir.ok(&["compose", "rename", "m", "n"]);
    let message = dir.fails(2, &["compose", "delete", "n@1"]);
    assert!(
        message.contains("n@1") && message.contains("--yes"),
        "{message}"
    );
    dir.fails(3, &["compose", "delete", "n@3", "--yes"]);
    dir.fails(2, &["compose", "delete", "n", "--yes"]);
    dir.ok(&["compose", "delete", "n@1", "--yes"]);
    assert_eq!(list().len(), 1);
    dir.ok(&["corpus", "delete", "abc@1", "--yes"]);
    dir.ok(&["project", "verify"]);
}

/// El ruido de `f64` no decide ni el redondeo ni el orden de una mezcla.
#[test]
fn mix_rates_are_rounded_and_sorted_at_fourteen_figures() {
    let dir = Dir::new("ruido");
    // 23/40 es 57,5 %: empate, y el par es 58.
    let text = format!("{}{}", "a".repeat(23), "b".repeat(17));
    dir.ok(&["corpus", "text", "c", &text]);
    dir.ok(&["compose", "mix", "uno", "c=1"]);
    for target in ["c", "compose:uno"] {
        let table = dir.ok(&["stats", "show", target, "--plain", "--decimals", "0"]);
        assert_eq!(rows(&table)[0].split('|').nth(4), Some("58"), "{target}");
    }
    // `a` y `c` valen 15 %: manda el patrón.
    dir.ok(&["corpus", "text", "x", "dbbacaabdd"]);
    dir.ok(&["corpus", "text", "y", "dbcbd"]);
    dir.ok(&["compose", "mix", "dos", "x=1", "y=1"]);
    let table = dir.ok(&["stats", "show", "compose:dos", "--plain", "--decimals", "0"]);
    let tied: Vec<String> = rows(&table).split_off(2);
    assert_eq!(tied, ["n1|a|||15|15", "n1|c|||15|15"]);
}

#[test]
fn a_difference_that_is_only_noise_is_zero() {
    let dir = Dir::new("diferencia nula");
    dir.ok(&["corpus", "text", "b", "banana"]);
    dir.ok(&["compose", "mix", "solo", "b=1"]);
    let arguments = ["stats", "compare", "b", "compose:solo", "--family", "n2"];
    let table = dir.ok(&[&arguments[..], &["--plain"]].concat());
    assert_eq!(
        rows(&table),
        [
            "n2|a n|40.00000000|40.00000000|0",
            "n2|b a|20.00000000|20.00000000|0",
            "n2|n a|40.00000000|40.00000000|0",
        ]
    );
}
