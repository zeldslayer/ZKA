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

#[test]
fn the_analysis_uses_the_numeric_pad_only_when_asked() {
    let dir = Dir::new("numérico");
    new(&dir, &["--preset", "iso", "--size", "100"]);
    dir.ok(&["project", "init"]);
    dir.ok(&["corpus", "text", "c", "123"]);
    let analyze = ["keyboard", "analyze", "k.json", "c"];
    let without = dir.ok(&analyze);
    contains(&without, &["Teclado numérico", "no se usa"]);
    let with = dir.ok(&[&analyze[..], &["--numpad"]].concat());
    contains(&with, &["para las cifras"]);
    // Con el numérico, las tres cifras son de la mano derecha.
    assert_ne!(without, with);
    let asked = [&analyze[..], &["--key", "1=NUM1"]].concat();
    contains(&dir.fails(2, &asked), &["NUM1", "--numpad"]);
}

#[test]
fn asking_for_a_numeric_pad_that_is_not_there_is_said() {
    let dir = Dir::new("sin numérico");
    new(&dir, &["--preset", "iso"]);
    dir.ok(&["project", "init"]);
    dir.ok(&["corpus", "text", "c", "123"]);
    let analyze = ["keyboard", "analyze", "k.json", "c"];
    let without = dir.run(&analyze);
    let with = dir.run(&[&analyze[..], &["--numpad"]].concat());
    assert_eq!(with.status.code(), Some(0));
    assert_eq!(with.stdout, without.stdout);
    contains(&stderr(&with), &["no tiene teclado numérico"]);
}

#[test]
fn the_digits_of_the_numeric_pad_are_not_repeated_letters() {
    let dir = Dir::new("repetidas");
    new(&dir, &["--preset", "iso", "--size", "100"]);
    let shown = dir.run(&["keyboard", "show", "k.json"]);
    assert_eq!(shown.status.code(), Some(0));
    assert_eq!(stderr(&shown), "");
    // Nombrar una tecla por lo que escribe sigue dando la del bloque principal.
    dir.ok(&["keyboard", "set", "k.json", "1", "x"]);
    let found = board(&dir, "k.json");
    assert_eq!(found.legend("E01"), Some(&Legend::Text("x".to_owned())));
    assert_eq!(found.legend("NUM1"), Some(&Legend::Text("1".to_owned())));
}

#[test]
fn the_help_in_both_languages_names_what_is_new() {
    let dir = Dir::new("ayuda");
    for lang in ["es", "en"] {
        for arguments in [&["--help"][..], &["keyboard", "--help"]] {
            let help = dir.ok(&[&["--lang", lang][..], arguments].concat());
            contains(&help, &["layouts"]);
        }
        let help = dir.ok(&["--lang", lang, "--help"]);
        contains(&help, &["abnt2", "--size 60|65|75|tkl|100", "--numpad"]);
    }
}

/// Las filas salen de los planos del encargo, parte A: cada tecla en la fila en
/// que empieza, de izquierda a derecha.
#[test]
fn show_draws_the_rows_of_the_bigger_sizes() {
    let dir = Dir::new("esquema");
    let main = [
        "º 1 2 3 4 5 6 7 8 9 0 ' ¡ ‹Backspace›",
        "‹Tab› q w e r t y u i o p ‹` muerta› +",
        "‹Caps› a s d f g h j k l ñ ‹´ muerta› ç ‹Enter›",
        "‹Shift› < z x c v b n m , . - ‹Shift›",
    ];
    let bottom = "‹Ctrl› ‹Win› ‹Alt› ␠ ‹AltGr› ‹Win› ‹Menu› ‹Ctrl›";
    let narrow = "‹Ctrl› ‹Win› ‹Alt› ␠ ‹AltGr› ‹Fn› ‹Ctrl›";
    let functions = "‹Esc› ‹F1› ‹F2› ‹F3› ‹F4› ‹F5› ‹F6› ‹F7› ‹F8› ‹F9› ‹F10› ‹F11› ‹F12›";
    let drawn = |size: &str| {
        let file = format!("{size}.json");
        dir.ok(&["keyboard", "new", &file, "--preset", "iso", "--size", size]);
        let shown = dir.ok(&["keyboard", "show", &file]);
        let rows = shown.split("\n\n").nth(1).unwrap().to_owned();
        rows.lines().map(str::to_owned).collect::<Vec<_>>()
    };
    let rows = |first: Option<String>, ends: [&str; 5], a: &str| {
        let main = main.iter().chain([&a]).zip(ends);
        let main = main.map(|(row, end)| format!("{row}{end}"));
        first.into_iter().chain(main).collect::<Vec<_>>()
    };
    assert_eq!(
        drawn("65"),
        rows(
            None,
            [
                " ‹Supr›",
                " ‹Re Pág›",
                " ‹Av Pág›",
                " ‹↑› ‹Fin›",
                " ‹←› ‹↓› ‹→›"
            ],
            narrow
        )
    );
    assert_eq!(
        drawn("75"),
        rows(
            Some(format!("{functions} ‹Impr› ‹Insert› ‹Supr›")),
            [
                " ‹Inicio›",
                " ‹Re Pág›",
                " ‹Av Pág›",
                " ‹↑› ‹Fin›",
                " ‹←› ‹↓› ‹→›"
            ],
            narrow
        )
    );
    let top = format!("{functions} ‹Impr› ‹Bloq Despl› ‹Pausa›");
    assert_eq!(
        drawn("tkl"),
        rows(
            Some(top.clone()),
            [
                " ‹Insert› ‹Inicio› ‹Re Pág›",
                " ‹Supr› ‹Fin› ‹Av Pág›",
                "",
                " ‹↑›",
                " ‹←› ‹↓› ‹→›"
            ],
            bottom
        )
    );
    assert_eq!(
        drawn("100"),
        rows(
            Some(top),
            [
                " ‹Insert› ‹Inicio› ‹Re Pág› ‹Bloq Num› / * -",
                " ‹Supr› ‹Fin› ‹Av Pág› 7 8 9 +",
                " 4 5 6",
                " ‹↑› 1 2 3 ‹Enter›",
                " ‹←› ‹↓› ‹→› 0 ."
            ],
            bottom
        )
    );
}

/// Encargo U13-C, correcciones 2.
#[test]
fn the_colemak_distributions_are_listed_together() {
    let dir = Dir::new("juntas");
    let listed = cells(&dir.ok(&["keyboard", "layouts"]));
    let names: Vec<&str> = listed
        .iter()
        .filter_map(|row| row.split('|').next())
        .collect();
    let at = names.iter().position(|name| *name == "colemak").unwrap();
    assert_eq!(
        names[at..at + 3],
        ["colemak", "colemak-es", "colemak-latam"]
    );
}

/// Encargo U13-C, revisión 5: por lo que escribe se nombra la tecla del bloque
/// principal; la del numérico, si es la única o por su id.
#[test]
fn a_key_named_by_what_it_writes_is_the_one_of_the_main_block() {
    let dir = Dir::new("principal");
    new(
        &dir,
        &["--preset", "iso", "--letters", "french", "--size", "100"],
    );
    let said = dir.ok(&["keyboard", "finger", "k.json", "1", "LI"]);
    assert!(said.contains("E01"), "{said}");
    dir.ok(&["corpus", "text", "uno", "1"]);
    let found = dir.ok(&["keyboard", "analyze", "k.json", "uno", "--key", "1=1"]);
    assert!(found.contains("1=E01"), "{found}");

    dir.ok(&[
        "keyboard", "new", "es.json", "--preset", "iso", "--size", "100",
    ]);
    for (written, id) in [("*", "D12"), ("/", "E07"), ("NUMMUL", "NUMMUL")] {
        let said = dir.ok(&["keyboard", "finger", "es.json", written, "LI"]);
        assert!(said.contains(id), "{written}: {said}");
    }
}

/// Encargo U13-C, revisión 11: al volver de KLE se avisa de que ya no se sabe
/// qué es del numérico, solo si hay cifras repetidas.
#[test]
fn importing_from_kle_says_the_numeric_pad_is_lost_when_digits_repeat() {
    let dir = Dir::new("kle-numerico");
    for (size, said) in [("100", true), ("60", false)] {
        let board = format!("{size}.json");
        let kle = format!("{size}.kle.json");
        let back = format!("{size}.vuelta.json");
        dir.ok(&["keyboard", "new", &board, "--preset", "iso", "--size", size]);
        dir.ok(&["keyboard", "export", &board, &kle]);
        let done = dir.run(&["keyboard", "import", &kle, &back]);
        let notes = stderr(&done);
        assert!(notes.contains("faltan los dedos"), "{notes}");
        assert_eq!(notes.contains("numérico"), said, "{size}: {notes}");
    }
}
