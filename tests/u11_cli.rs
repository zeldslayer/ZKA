//! U11-A: la consola con niveles, capas y funciones.

mod zka_common;
use zka_common::{assert_english, stderr, Dir};
use zka_core::keyboard::{Function, Keyboard, Legend, Level, Slot};

fn board(dir: &Dir, name: &str) -> Keyboard {
    Keyboard::from_json(&std::fs::read(dir.path(name)).unwrap()).unwrap()
}

fn text(value: &str) -> Legend {
    Legend::Text(value.to_owned())
}

/// Una carpeta con `k.json`, de ese preset con letras de España.
fn with(preset: &str, name: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["keyboard", "new", "k.json", "--preset", preset]);
    dir
}

const SHIFT: Slot = Slot::base(Level::Shift);
const ALTGR: Slot = Slot::base(Level::AltGr);

#[test]
fn a_key_is_named_by_what_it_writes_on_plain_first_and_then_anywhere() {
    let dir = with("iso", "buscar");
    // `€` solo está en AltGr de la e; `A`, en la mayúscula implícita.
    dir.ok(&["keyboard", "set", "k.json", "€", "x"]);
    assert_eq!(board(&dir, "k.json").legend("D03"), Some(&text("x")));
    dir.ok(&["keyboard", "set", "k.json", "A", "y"]);
    assert_eq!(board(&dir, "k.json").legend("C01"), Some(&text("y")));
    // `_` solo está en un sitio; `/`, en la base de ninguna.
    let done = dir.ok(&["keyboard", "swap", "k.json", "_", "/"]);
    assert!(done.contains("B10") && done.contains("E07"), "{done}");
    // En plain manda plain: `<` está en B00.
    let message = dir.fails(3, &["keyboard", "set", "k.json", "ß", "a"]);
    assert!(message.contains('ß'), "{message}");
}

#[test]
fn set_takes_a_level_a_layer_a_dead_key_or_a_function() {
    let dir = with("iso", "poner");
    let set =
        |arguments: &[&str]| dir.ok(&[&["keyboard", "set", "k.json"][..], arguments].concat());
    let done = set(&["C01", "@", "--level", "altgr"]);
    assert!(done.contains("C01") && done.contains('@'), "{done}");
    assert_eq!(
        board(&dir, "k.json").explicit("C01", ALTGR),
        Some(&text("@"))
    );
    // `--layer base` es la base.
    set(&[
        "C01", "--label", "Fn", "--level", "shift", "--layer", "base",
    ]);
    let label = Legend::Label("Fn".to_owned());
    assert_eq!(board(&dir, "k.json").explicit("C01", SHIFT), Some(&label));
    let done = set(&["C10", "--dead", "~", "--level", "shift"]);
    assert!(done.contains("‹~ muerta›"), "{done}");
    // Vaciar un nivel con mayúscula la anula.
    set(&["C02", "--clear", "--level", "shift"]);
    assert!(board(&dir, "k.json").is_silenced("C02", SHIFT));
    for (name, function) in [
        ("shift", Function::Shift),
        ("altgr", Function::AltGr),
        ("caps", Function::Caps),
        ("enter", Function::Enter),
    ] {
        set(&["A00", "--function", name]);
        let found = board(&dir, "k.json");
        assert_eq!(found.legend("A00"), Some(&Legend::Function(function)));
    }
    // Una capa nueva se dice, al activarla o al poner algo en ella, una vez.
    let done = set(&["A01", "--hold-layer", "signos"]);
    assert!(done.contains("capa creada: signos"), "{done}");
    let done = set(&["C01", "1", "--layer", "signos"]);
    assert!(!done.contains("capa creada"), "{done}");
    let done = set(&["C01", "2", "--layer", "otra", "--level", "shift-altgr"]);
    assert!(done.contains("capa creada: otra"), "{done}");
    let on = Slot::on("otra", Level::ShiftAltGr);
    assert_eq!(board(&dir, "k.json").explicit("C01", on), Some(&text("2")));
    let english = set(&["C01", "3", "--layer", "nueva", "--lang", "en"]);
    assert!(english.contains("layer created: nueva"), "{english}");
    assert_english(&english);
}

#[test]
fn a_wrong_way_of_setting_a_level_is_refused_and_the_file_stays() {
    let dir = with("iso", "poner mal");
    let before = std::fs::read(dir.path("k.json")).unwrap();
    for (arguments, expected) in [
        (&["C10", "a", "--dead", "´"][..], "--dead"),
        (&["C10", "--dead", "´", "--clear"], "--dead"),
        (
            &["C10", "--function", "enter", "--hold-layer", "a"],
            "--function",
        ),
        (&["C10", "--dead", "a"], "´"),
        (&["C10", "--dead", "´´"], "´"),
        (&["C10", "--function", "layer"], "shift"),
        (&["C10", "a", "--level", "mayus"], "shift-altgr"),
        (&["C10", "a", "--layer", "Signos"], "Signos"),
        (&["C10", "--hold-layer", "base"], "base"),
        (&["E01", "--function", "shift"], "vacíalo"),
        (
            &["E01", "--function", "shift", "--level", "shift"],
            "base/plain",
        ),
        (&["E01", "--hold-layer", "a", "--layer", "b"], "base/plain"),
        (&["B99", "a", "--level", "altgr"], "vacíalo"),
    ] {
        let arguments = [&["keyboard", "set", "k.json"][..], arguments].concat();
        let message = dir.fails(2, &arguments);
        assert!(message.contains(expected), "{arguments:?}: {message}");
        let english = [&["--lang", "en"][..], &arguments].concat();
        let message = dir.fails(2, &english);
        assert_english(&message.replace(['´', '`'], ""));
    }
    assert_eq!(std::fs::read(dir.path("k.json")).unwrap(), before);
}

#[test]
fn swap_moves_a_layer_or_one_level() {
    let dir = with("corne", "intercambiar");
    let swap =
        |arguments: &[&str]| dir.ok(&[&["keyboard", "swap", "k.json"][..], arguments].concat());
    let on = |level| Slot::on("signos", level);
    let done = swap(&["D01", "D02", "--layer", "signos"]);
    assert!(done.contains("D01 (signos) 2, D02 (signos) 1"), "{done}");
    let found = board(&dir, "k.json");
    assert_eq!(found.explicit("D01", on(Level::Plain)), Some(&text("2")));
    assert_eq!(found.legend("D01"), Some(&text("q")));
    let done = swap(&["C01", "C02", "--layer", "signos", "--level", "shift"]);
    assert!(done.contains("C02 (signos shift) |"), "{done}");
    let found = board(&dir, "k.json");
    assert_eq!(found.explicit("C02", on(Level::Shift)), Some(&text("|")));
    assert_eq!(found.explicit("C02", on(Level::Plain)), Some(&text("#")));
    let done = swap(&["D01", "D02", "--level", "shift"]);
    assert!(done.contains("D01 (shift) Q, D02 (shift) W"), "{done}");
    let before = std::fs::read(dir.path("k.json")).unwrap();
    for arguments in [
        &["D01", "B00", "--layer", "signos"][..],
        &["D01", "D02", "--layer", "No"],
        &["D01", "D02", "--level", "no"],
    ] {
        dir.fails(
            2,
            &[&["keyboard", "swap", "k.json"][..], arguments].concat(),
        );
    }
    assert_eq!(std::fs::read(dir.path("k.json")).unwrap(), before);
}
