//! U13-C, parte A: la forma ABNT2 y los tamaños.

use zka_core::keyboard::{Finger, Fingering, Keyboard, Legend, Letters, Preset, Recipe, Size};

fn text(value: &str) -> Legend {
    Legend::Text(value.to_owned())
}

/// `x`, `y`, ancho y alto de una tecla.
fn placed(keyboard: &Keyboard, id: &str) -> [f64; 4] {
    let at = keyboard.position(id).unwrap_or_else(|| panic!("{id}"));
    let key = &keyboard.keys()[at];
    [key.x, key.y, key.w, key.h]
}

#[test]
fn abnt2_is_the_iso_block_with_b11_and_a_shorter_right_shift() {
    let abnt2 = Preset::from_name("abnt2").expect("abnt2");
    let (built, _) = abnt2
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap();
    assert_eq!(built.keys().len(), 63);
    assert_eq!(placed(&built, "B00"), [1.75, 3.5, 1.0, 1.0]);
    assert_eq!(placed(&built, "B11"), [12.75, 3.5, 1.0, 1.0]);
    assert_eq!(placed(&built, "B12"), [14.125, 3.5, 1.75, 1.0]);
    assert_eq!(built.finger("B11"), Some(Finger::Rp));
    assert_eq!(built.finger("B12"), Some(Finger::Rp));
    let shift = Legend::Function(zka_core::keyboard::Function::Shift);
    assert_eq!(built.legend("B12"), Some(&shift));
    assert_eq!(built.legend("B11"), None);
    assert_eq!(built.legend("C10"), Some(&text("ñ")));
}

fn sized(shape: Preset, size: Size) -> Keyboard {
    let recipe = Recipe {
        size,
        letters: Letters::Spanish,
        ..Recipe::of(shape)
    };
    recipe.build().unwrap().0
}

/// El rótulo de una tecla.
fn label(keyboard: &Keyboard, id: &str) -> String {
    match keyboard.legend(id) {
        Some(Legend::Label(label)) => label.clone(),
        other => panic!("{id}: {other:?}"),
    }
}

#[test]
fn tkl_adds_the_function_and_navigation_keys_without_fingers() {
    let tkl = sized(Preset::Ansi, Size::from_name("tkl").unwrap());
    assert_eq!(tkl.keys().len(), 87);
    assert_eq!(sized(Preset::Iso, Size::Tkl).keys().len(), 88);
    assert_eq!(sized(Preset::Abnt2, Size::Tkl).keys().len(), 89);
    for (id, x, y, rotulo) in [
        ("F00", 0.5, -0.75, "Esc"),
        ("F01", 2.5, -0.75, "F1"),
        ("F04", 5.5, -0.75, "F4"),
        ("F05", 7.0, -0.75, "F5"),
        ("F08", 10.0, -0.75, "F8"),
        ("F09", 11.5, -0.75, "F9"),
        ("F12", 14.5, -0.75, "F12"),
        ("PSCR", 15.75, -0.75, "Impr"),
        ("SLCK", 16.75, -0.75, "Bloq Despl"),
        ("PAUS", 17.75, -0.75, "Pausa"),
        ("INS", 15.75, 0.5, "Insert"),
        ("HOME", 16.75, 0.5, "Inicio"),
        ("PGUP", 17.75, 0.5, "Re Pág"),
        ("DEL", 15.75, 1.5, "Supr"),
        ("END", 16.75, 1.5, "Fin"),
        ("PGDN", 17.75, 1.5, "Av Pág"),
        ("UP", 16.75, 3.5, "↑"),
        ("LEFT", 15.75, 4.5, "←"),
        ("DOWN", 16.75, 4.5, "↓"),
        ("RGHT", 17.75, 4.5, "→"),
    ] {
        assert_eq!(placed(&tkl, id), [x, y, 1.0, 1.0], "{id}");
        assert_eq!(label(&tkl, id), rotulo, "{id}");
        assert_eq!(tkl.finger(id), None, "{id}");
    }
    // El bloque principal no se mueve y conserva sus rótulos.
    assert_eq!(placed(&tkl, "A03"), [6.875, 4.5, 6.25, 1.0]);
    assert_eq!(label(&tkl, "E13"), "Backspace");
}

#[test]
fn no_letters_means_no_labels_either() {
    let recipe = Recipe {
        size: Size::Tkl,
        letters: Letters::None,
        ..Recipe::of(Preset::Ansi)
    };
    let built = recipe.build().unwrap().0;
    assert_eq!(built.legend("F00"), None);
}
