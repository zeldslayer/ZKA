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

#[test]
fn the_full_size_adds_the_numeric_pad_with_its_fingers() {
    let full = sized(Preset::Ansi, Size::from_name("100").unwrap());
    assert_eq!(full.keys().len(), 104);
    assert_eq!(sized(Preset::Iso, Size::Full).keys().len(), 105);
    for (id, x, y, w, h, finger) in [
        ("NUMLCK", 19.0, 0.5, 1.0, 1.0, Finger::Ri),
        ("NUMDIV", 20.0, 0.5, 1.0, 1.0, Finger::Rm),
        ("NUMMUL", 21.0, 0.5, 1.0, 1.0, Finger::Rr),
        ("NUMSUB", 22.0, 0.5, 1.0, 1.0, Finger::Rp),
        ("NUM7", 19.0, 1.5, 1.0, 1.0, Finger::Ri),
        ("NUM8", 20.0, 1.5, 1.0, 1.0, Finger::Rm),
        ("NUM9", 21.0, 1.5, 1.0, 1.0, Finger::Rr),
        ("NUM4", 19.0, 2.5, 1.0, 1.0, Finger::Ri),
        ("NUM5", 20.0, 2.5, 1.0, 1.0, Finger::Rm),
        ("NUM6", 21.0, 2.5, 1.0, 1.0, Finger::Rr),
        ("NUM1", 19.0, 3.5, 1.0, 1.0, Finger::Ri),
        ("NUM2", 20.0, 3.5, 1.0, 1.0, Finger::Rm),
        ("NUM3", 21.0, 3.5, 1.0, 1.0, Finger::Rr),
        ("NUM0", 19.5, 4.5, 2.0, 1.0, Finger::Rt),
        ("NUMDEC", 21.0, 4.5, 1.0, 1.0, Finger::Rr),
        ("NUMADD", 22.0, 2.0, 1.0, 2.0, Finger::Rp),
        ("NUMENT", 22.0, 4.0, 1.0, 2.0, Finger::Rp),
    ] {
        assert_eq!(placed(&full, id), [x, y, w, h], "{id}");
        assert_eq!(full.finger(id), Some(finger), "{id}");
        assert!(full.resting(id).is_empty(), "{id}");
    }
}

#[test]
fn the_numeric_pad_writes_figures_signs_and_the_decimal_of_its_country() {
    let full = sized(Preset::Iso, Size::Full);
    for (id, written) in [
        ("NUM0", "0"),
        ("NUM1", "1"),
        ("NUM5", "5"),
        ("NUM9", "9"),
        ("NUMDIV", "/"),
        ("NUMMUL", "*"),
        ("NUMSUB", "-"),
        ("NUMADD", "+"),
        ("NUMDEC", "."),
    ] {
        assert_eq!(full.legend(id), Some(&text(written)), "{id}");
    }
    let enter = Legend::Function(zka_core::keyboard::Function::Enter);
    assert_eq!(full.legend("NUMENT"), Some(&enter));
    assert_eq!(label(&full, "NUMLCK"), "Bloq Num");
}

#[test]
fn abnt2_full_size_has_a_separator_and_a_shorter_plus() {
    let full = sized(Preset::Abnt2, Size::Full);
    assert_eq!(full.keys().len(), 107);
    assert_eq!(placed(&full, "NUMADD"), [22.0, 1.5, 1.0, 1.0]);
    assert_eq!(placed(&full, "NUMSEP"), [22.0, 2.5, 1.0, 1.0]);
    assert_eq!(full.finger("NUMSEP"), Some(Finger::Rp));
    assert_eq!(full.legend("NUMSEP"), Some(&text(".")));
}

#[test]
fn the_65_size_moves_the_bottom_right_and_adds_arrows_and_a_column() {
    let ansi = sized(Preset::Ansi, Size::from_name("65").unwrap());
    assert_eq!(ansi.keys().len(), 68);
    assert_eq!(sized(Preset::Iso, Size::S65).keys().len(), 69);
    assert_eq!(placed(&ansi, "B11"), [13.125, 3.5, 1.75, 1.0]);
    for (id, x) in [("A04", 10.5), ("A05", 11.5), ("A06", 12.5)] {
        assert_eq!(placed(&ansi, id), [x, 4.5, 1.0, 1.0], "{id}");
    }
    assert_eq!(ansi.position("A07"), None);
    let altgr = Legend::Function(zka_core::keyboard::Function::AltGr);
    assert_eq!(ansi.legend("A04"), Some(&altgr));
    assert_eq!(label(&ansi, "A05"), "Fn");
    assert_eq!(label(&ansi, "A06"), "Ctrl");
    for (id, x, y, rotulo) in [
        ("UP", 14.5, 3.5, "↑"),
        ("LEFT", 13.5, 4.5, "←"),
        ("DOWN", 14.5, 4.5, "↓"),
        ("RGHT", 15.5, 4.5, "→"),
        ("DEL", 15.5, 0.5, "Supr"),
        ("PGUP", 15.5, 1.5, "Re Pág"),
        ("PGDN", 15.5, 2.5, "Av Pág"),
        ("END", 15.5, 3.5, "Fin"),
    ] {
        assert_eq!(placed(&ansi, id), [x, y, 1.0, 1.0], "{id}");
        assert_eq!(label(&ansi, id), rotulo, "{id}");
        assert_eq!(ansi.finger(id), None, "{id}");
    }
}

#[test]
fn the_75_size_is_the_65_with_a_function_row() {
    let ansi = sized(Preset::Ansi, Size::from_name("75").unwrap());
    assert_eq!(ansi.keys().len(), 84);
    assert_eq!(sized(Preset::Iso, Size::S75).keys().len(), 85);
    assert_eq!(placed(&ansi, "F00"), [0.5, -0.5, 1.0, 1.0]);
    assert_eq!(placed(&ansi, "F12"), [12.5, -0.5, 1.0, 1.0]);
    assert_eq!(placed(&ansi, "PSCR"), [13.5, -0.5, 1.0, 1.0]);
    assert_eq!(placed(&ansi, "INS"), [14.5, -0.5, 1.0, 1.0]);
    assert_eq!(placed(&ansi, "DEL"), [15.5, -0.5, 1.0, 1.0]);
    assert_eq!(placed(&ansi, "HOME"), [15.5, 0.5, 1.0, 1.0]);
    assert_eq!(placed(&ansi, "B11"), [13.125, 3.5, 1.75, 1.0]);
    assert_eq!(label(&ansi, "HOME"), "Inicio");
    assert_eq!(label(&ansi, "F00"), "Esc");
}

#[test]
fn a_size_the_shape_does_not_have_is_refused() {
    use zka_core::keyboard::{KeyboardError, Refusal};
    let allowed: [(&str, &[&str]); 9] = [
        ("ansi", &["60", "65", "75", "tkl", "100"]),
        ("iso", &["60", "65", "75", "tkl", "100"]),
        ("abnt2", &["60", "tkl", "100"]),
        ("jis", &["60"]),
        ("corne", &["60"]),
        ("sofle", &["60"]),
        ("ferris", &["60"]),
        ("ergodox", &["60"]),
        ("ortho4x12", &["60"]),
    ];
    for (name, sizes) in allowed {
        let shape = Preset::from_name(name).unwrap();
        for size in Size::ALL {
            let recipe = Recipe {
                size,
                ..Recipe::of(shape)
            };
            let fits = sizes.contains(&size.name());
            assert_eq!(recipe.build().is_ok(), fits, "{name} {}", size.name());
            if !fits {
                let refusal = Refusal::Size { shape, size };
                assert_eq!(recipe.refusal(), Some(refusal));
                let error = KeyboardError::Combination(refusal);
                assert_eq!(recipe.build().unwrap_err(), error);
            }
        }
    }
}
