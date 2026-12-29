//! U13-C, parte C: la consola.

mod zka_common;
use zka_common::{assert_english, stderr, Dir};
use zka_core::keyboard::{Keyboard, Legend};

fn board(dir: &Dir, name: &str) -> Keyboard {
    Keyboard::from_json(&std::fs::read(dir.path(name)).unwrap()).unwrap()
}

fn contains(message: &str, expected: &[&str]) {
    for part in expected {
        assert!(message.contains(part), "{part}: {message}");
    }
}

/// Las filas de una tabla alineada, con las columnas unidas por `|`.
fn cells(table: &str) -> Vec<String> {
    table
        .lines()
        .map(|line| {
            let columns = line.split("  ").map(str::trim);
            let columns: Vec<&str> = columns.filter(|cell| !cell.is_empty()).collect();
            columns.join("|")
        })
        .collect()
}

const NEW: [&str; 3] = ["keyboard", "new", "k.json"];

fn new(dir: &Dir, options: &[&str]) -> String {
    dir.ok(&[&NEW[..], options].concat())
}

#[test]
fn a_keyboard_is_made_with_a_size_and_a_distribution() {
    let dir = Dir::new("tamaño");
    let done = new(
        &dir,
        &["--preset", "iso", "--size", "tkl", "--letters", "latam"],
    );
    contains(&done, &["88", "latam"]);
    let found = board(&dir, "k.json");
    assert_eq!(found.keys().len(), 88);
    assert_eq!(found.legend("D11"), Some(&Legend::Dead('´')));
}

#[test]
fn a_combination_that_does_not_exist_says_which_ones_do() {
    let dir = Dir::new("no combina");
    for (options, expected) in [
        (
            &["--preset", "iso", "--letters", "maltron"][..],
            &["maltron", "iso", "corne sofle ferris ergodox"][..],
        ),
        (
            &["--preset", "abnt2", "--size", "65"],
            &["abnt2", "65", "60 tkl 100"],
        ),
        (&["--preset", "corne", "--size", "tkl"], &["corne", "60"]),
        (
            &["--preset", "iso", "--size", "96"],
            &["--size", "60|65|75|tkl|100"],
        ),
    ] {
        let arguments = [&NEW[..], options].concat();
        contains(&dir.fails(2, &arguments), expected);
        let english = [&["--lang", "en"][..], &arguments].concat();
        assert_english(&dir.fails(2, &english));
    }
    assert!(!dir.path("k.json").exists());
}

#[test]
fn the_presets_say_their_sizes() {
    let dir = Dir::new("tamaños de fábrica");
    let listed = cells(&dir.ok(&["keyboard", "presets"]));
    assert_eq!(listed.len(), 10);
    assert_eq!(
        listed[0],
        "nombre|teclas|desplazamiento|partido|letras|tamaños"
    );
    for row in [
        "iso|62|filas|no|spanish|60 65 75 tkl 100",
        "abnt2|63|filas|no|brazilian|60 tkl 100",
        "corne|42|columnas|sí|spanish|60",
    ] {
        assert!(listed.iter().any(|line| line == row), "{row}: {listed:?}");
    }
    let english = dir.ok(&["--lang", "en", "keyboard", "presets"]);
    assert_english(&english);
    assert!(english.contains("sizes"));
}

#[test]
fn the_distributions_are_listed_and_searched_without_a_project() {
    let dir = Dir::new("distribuciones");
    let listed = cells(&dir.ok(&["keyboard", "layouts"]));
    assert_eq!(listed[0], "nombre|qué es|grupo|teclados");
    assert_eq!(listed.len(), 36);
    let maltron = "maltron|Maltron (inglés)|Con pulgar|corne sofle ferris ergodox";
    assert!(listed.iter().any(|line| line == maltron), "{listed:?}");
    for (written, name) in [
        ("azerty", "french"),
        ("ALEMÁN", "german"),
        ("aleman", "german"),
    ] {
        let found = cells(&dir.ok(&["keyboard", "layouts", written]));
        assert_eq!(found.len(), 2, "{written}: {found:?}");
        assert!(found[1].starts_with(&format!("{name}|")), "{found:?}");
    }
    let english = dir.ok(&["--lang", "en", "keyboard", "layouts", "german"]);
    contains(&english, &["name", "German (QWERTZ)", "Languages"]);
    // Las formas y los tamaños no son distribuciones.
    let none = dir.run(&["keyboard", "layouts", "tkl"]);
    assert_eq!(none.status.code(), Some(0));
    assert_eq!(cells(&String::from_utf8_lossy(&none.stdout)).len(), 1);
    contains(&stderr(&none), &["tkl"]);
    assert!(!dir.path("proyecto de prueba.zka").exists());
}
