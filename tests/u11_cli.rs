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
