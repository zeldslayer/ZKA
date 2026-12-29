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
