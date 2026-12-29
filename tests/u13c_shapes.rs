//! U13-C, parte A: la forma ABNT2 y los tamaños.

use zka_core::keyboard::{Finger, Fingering, Keyboard, Legend, Letters, Preset};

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
