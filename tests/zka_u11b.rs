//! Correcciones de la revisión de U11 (`docs/ENCARGO-U11B.md`).

mod zka_common;
use zka_common::{assert_english, stderr, Dir};

/// Una carpeta con `k.json`, de ese preset con letras de España.
fn with(preset: &str, name: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["keyboard", "new", "k.json", "--preset", preset]);
    dir
}

/// Las filas con las columnas unidas por `|`.
fn cells(output: &str) -> Vec<String> {
    output
        .lines()
        .map(|line| {
            let cells = line.split("  ").map(str::trim);
            let cells: Vec<&str> = cells.filter(|cell| !cell.is_empty()).collect();
            cells.join("|")
        })
        .collect()
}

#[test]
fn what_is_empty_is_two_hyphens_and_a_dot_is_a_character() {
    let dir = with("iso", "vacio");
    dir.ok(&["keyboard", "set", "k.json", "C01", "·"]);
    let shown = dir.ok(&["keyboard", "show", "k.json"]);
    let lines = cells(&shown);
    assert!(
        lines.iter().any(|line| line.starts_with("C01|·|--|--|--|LP|LP|")),
        "{shown}"
    );
    assert!(lines.iter().any(|line| line.starts_with("C13|‹Enter›|--|")));
    let done = dir.ok(&["keyboard", "set", "k.json", "C02", "--clear"]);
    assert!(done.contains("C02 --"), "{done}");
    let done = dir.ok(&["keyboard", "swap", "k.json", "C02", "C03"]);
    assert!(done.contains("C03 --") && !done.contains('·'), "{done}");
    let done = dir.ok(&["keyboard", "finger", "k.json", "C02", "--clear"]);
    assert!(done.contains("C02 --"), "{done}");
    // En el esquema, una tecla sin nada.
    assert!(shown.contains("‹Caps› · s d"), "{shown}");
    let after = dir.ok(&["keyboard", "show", "k.json"]);
    assert!(after.contains("‹Caps› · d -- f"), "{after}");
}

#[test]
fn swapping_one_level_exchanges_what_each_key_does_there() {
    let dir = with("iso", "nivel");
    let row = |id: &str| {
        let shown = cells(&dir.ok(&["keyboard", "show", "k.json"]));
        let found = shown.into_iter().find(|line| line.starts_with(id));
        found.unwrap_or_else(|| panic!("{id}"))
    };
    let swap = |one: &str, other: &str| {
        dir.ok(&["keyboard", "swap", "k.json", one, other, "--level", "shift"])
    };
    // Las mayúsculas implícitas también se intercambian, y vuelven a serlo.
    let before = std::fs::read_to_string(dir.path("k.json")).unwrap();
    swap("C01", "C02");
    assert!(row("C01").starts_with("C01|a|S|"), "{}", row("C01"));
    assert!(row("C02").starts_with("C02|s|A|"), "{}", row("C02"));
    swap("C01", "C02");
    assert_eq!(std::fs::read_to_string(dir.path("k.json")).unwrap(), before);
    swap("E01", "C01");
    assert!(row("E01").starts_with("E01|1|A|"), "{}", row("E01"));
    assert!(row("C01").starts_with("C01|a|!|"), "{}", row("C01"));
    // En `plain`, la mayúscula implícita va con su letra.
    dir.ok(&["keyboard", "swap", "k.json", "C02", "C03", "--level", "plain"]);
    assert!(row("C02").starts_with("C02|d|D|"), "{}", row("C02"));
    assert!(row("C03").starts_with("C03|s|S|"), "{}", row("C03"));
    // Vacío por vacío no cambia nada, y se dice.
    let before = std::fs::read_to_string(dir.path("k.json")).unwrap();
    let done = dir.ok(&["keyboard", "swap", "k.json", "B99", "B11", "--level", "altgr"]);
    assert!(done.contains("no cambia nada"), "{done}");
    let english = dir.ok(&[
        "--lang", "en", "keyboard", "swap", "k.json", "B99", "B11", "--level", "altgr",
    ]);
    assert_english(&english);
    assert_eq!(std::fs::read_to_string(dir.path("k.json")).unwrap(), before);
}

#[test]
fn a_layer_that_does_not_exist_is_said_with_those_that_do() {
    let dir = with("corne", "capa");
    for arguments in [
        &["keyboard", "swap", "k.json", "D01", "D02", "--layer", "nada"][..],
        &["keyboard", "export", "k.json", "o.svg", "--layer", "nada"],
    ] {
        let message = dir.fails(3, arguments);
        assert!(message.contains("nada") && message.contains("signos"), "{message}");
    }
    let message = dir.fails(
        3,
        &["--lang", "en", "keyboard", "swap", "k.json", "D01", "D02", "--layer", "x"],
    );
    assert_english(&message.replace("signos", ""));
    // Sin ninguna capa, se dice.
    let plain = with("iso", "sin-capas");
    let message = plain.fails(3, &["keyboard", "swap", "k.json", "q", "w", "--layer", "x"]);
    assert!(message.contains("no tiene capas"), "{message}");
    // `set` la sigue creando.
    dir.ok(&["keyboard", "set", "k.json", "D01", "1", "--layer", "nada"]);
}
