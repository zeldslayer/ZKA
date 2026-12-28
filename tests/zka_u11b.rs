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
