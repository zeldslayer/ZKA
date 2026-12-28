//! `stats show`: familias, orden, filtros y paginación.

mod zka_common;
use zka_common::{assert_english, rows, Dir};

/// Patrón y conteo de cada fila de `stats show c --plain`.
fn show(dir: &Dir, arguments: &[&str]) -> Vec<String> {
    let mut all = vec!["stats", "show", "c", "--plain"];
    all.extend(arguments);
    let table = dir.ok(&all);
    let short = |row: &String| row.split('|').skip(1).take(2).collect::<Vec<_>>().join("=");
    rows(&table).iter().map(short).collect()
}

fn corpus(name: &str, text: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["corpus", "text", "c", text]);
    dir
}

#[test]
fn rows_are_sorted_and_paged_with_ties_by_pattern() {
    let dir = corpus("orden", "ccbbaaad");
    assert_eq!(show(&dir, &[]), ["a=3", "b=2", "c=2", "d=1"]);
    assert_eq!(show(&dir, &["--ascending"]), ["d=1", "b=2", "c=2", "a=3"]);
    assert_eq!(
        show(&dir, &["--sort", "pattern"]),
        ["a=3", "b=2", "c=2", "d=1"]
    );
    assert_eq!(show(&dir, &["--limit", "2"]), ["a=3", "b=2"]);
    assert_eq!(
        show(&dir, &["--offset", "1", "--limit", "2"]),
        ["b=2", "c=2"]
    );
    assert_eq!(show(&dir, &["--offset", "9"]), [""; 0]);
    let many: String = ('a'..='y').collect();
    dir.ok(&["corpus", "text", "c", &many, "--new-version"]);
    // La tabulada da todo si no se pide un límite; la de leer, 20 filas.
    assert_eq!(show(&dir, &[]).len(), 25);
    assert_eq!(show(&dir, &["--limit", "20"]).len(), 20);
    assert_eq!(show(&dir, &["--offset", "3"]).len(), 22);
    let view = dir.ok(&["stats", "show", "c"]);
    assert!(view.contains("mostrados 20 de 25"), "{view}");
    let compared = dir.ok(&["stats", "compare", "c", "c", "--plain"]);
    assert_eq!(rows(&compared).len(), 25);
    let compared = dir.ok(&["stats", "compare", "c", "c"]);
    assert!(compared.contains("mostrados 20 de 25"), "{compared}");
    let view = dir.ok(&["stats", "show", "c", "--offset", "22"]);
    assert!(view.contains("mostrados 3 de 25"), "{view}");
}

#[test]
fn patterns_are_looked_up_literally_or_by_code_points() {
    let dir = corpus("filtros", "cafe\u{301} q");
    assert_eq!(show(&dir, &["--pattern", "e\u{301}"]), ["\u{e9}=1"]);
    assert_eq!(show(&dir, &["--pattern", "U+00E9"]), ["\u{e9}=1"]);
    assert_eq!(
        show(&dir, &["--family", "n2", "--pattern", "U+0020 U+0071"]),
        ["\\u{20} q=1"]
    );
    // Posible y no observado: conteo cero.
    let zero = dir.ok(&["stats", "show", "c", "--pattern", "z", "--plain"]);
    assert_eq!(rows(&zero), ["n1|z|0|6|0|0"]);
    assert_eq!(
        show(&dir, &["--family", "n2", "--contains", "a"]),
        ["a f=1", "c a=1"]
    );
    assert_eq!(
        show(&dir, &["--family", "n2", "--contains", "U+0061"]),
        ["a f=1", "c a=1"]
    );
    assert_eq!(show(&dir, &["--contains", "*"]), [""; 0]);
    for arguments in [
        ["--pattern", "ab"],
        ["--pattern", ""],
        ["--pattern", "U+D800"],
        ["--contains", "ab"],
        ["--sort", "difference"],
        ["--limit", "-1"],
        ["--offset", "x"],
        ["--family", "n4"],
        ["--family", "s0"],
    ] {
        dir.fails(2, &["stats", "show", "c", arguments[0], arguments[1]]);
    }
}

#[test]
fn an_uncounted_family_is_missing_and_an_empty_one_has_no_rows() {
    let dir = corpus("familias", "ab");
    let message = dir.fails(3, &["--lang", "en", "stats", "show", "c", "--family", "s2"]);
    assert!(message.contains("s2"), "{message}");
    assert_english(&message);
    assert_eq!(show(&dir, &["--family", "n3"]), [""; 0]);
    assert_eq!(show(&dir, &["--family", "n3", "--pattern", "abc"]), [""; 0]);
    let view = dir.ok(&["stats", "show", "c", "--family", "n3"]);
    assert!(view.starts_with("c@1 · n3 · ventanas 0"), "{view}");
    assert!(view.contains("mostrados 0 de 0"), "{view}");
}

#[test]
fn spaces_controls_and_invisibles_are_visible() {
    let dir = corpus("invisibles", "a b\u{a0}\\\tx\u{200d}");
    let mut patterns = show(&dir, &[]);
    patterns.sort();
    assert_eq!(
        patterns,
        [
            "\\u{20}=1",
            "\\u{5c}=1",
            "\\u{9}=1",
            "\\u{a0}=1",
            "a=1",
            "b=1",
            "x\\u{200d}=1",
        ]
    );
    // La tabulación es un control, pero no uno de los invisibles de la lectura.
    assert_eq!(show(&dir, &["--invisible"]), ["x\\u{200d}=1", "\\u{a0}=1"]);
    let view = dir.ok(&["stats", "show", "c"]);
    for visible in [
        "\n␠ ",
        "\n[U+00A0] ",
        "\n[U+0009] ",
        "\nx[U+200D] ",
        "\n\\ ",
    ] {
        assert!(view.contains(visible), "{visible}: {view}");
    }
    let skipgrams = dir.ok(&["stats", "show", "c", "--family", "s1"]);
    assert!(skipgrams.contains("\na … b "), "{skipgrams}");
}
