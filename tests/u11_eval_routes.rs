//! U11-B: la ruta de cada grafema.

mod u11_eval_common;
use u11_eval_common::{board, evaluate, exact, metric, shift, text};
use zka_core::evaluation::{Metric, Options, ShiftHand};
use zka_core::keyboard::{Fingering, Keyboard, Letters, Preset};
use zka_core::keyboard::Finger::{Li, Lp, Rp};

/// T-094.1.
#[test]
fn a_capital_is_the_shift_of_the_other_hand_and_the_key() {
    let board = board(&[
        ("C01", Lp, text("a")),
        ("C04", Li, text("b")),
        ("B11", Rp, shift()),
    ]);
    let found = evaluate(&board, "Ab", &Options::default());
    assert_eq!(found.route("A"), Some(vec!["B11", "C01"]));
    assert_eq!(found.activations().unwrap().count(), Some(3));
    assert_eq!(found.graphemes().unwrap().count(), Some(2));
    assert_eq!(exact(found.keys_per_grapheme()), (3, 2));
    assert_eq!(metric(&found, Metric::Alternation), (1, 2));
    assert_eq!(metric(&found, Metric::Redirect), (0, 1));
}

fn iso() -> Keyboard {
    Preset::Iso
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap()
        .0
}

fn shifting(shift: ShiftHand) -> Options {
    Options {
        shift,
        ..Options::default()
    }
}

/// T-094.3.
#[test]
fn a_modifier_needs_a_finger_of_its_own() {
    let both = board(&[
        ("C01", Lp, text("a")),
        ("B99", Lp, shift()),
        ("B11", Rp, shift()),
    ]);
    let found = evaluate(&both, "aA", &Options::default());
    assert_eq!(found.route("A"), Some(vec!["B11", "C01"]));
    let found = evaluate(&both, "aA", &shifting(ShiftHand::Left));
    assert_eq!(found.route("A"), Some(vec!["B11", "C01"]));
    assert_eq!(found.fallbacks().unwrap().count(), Some(1));
    let only = board(&[("C01", Lp, text("a")), ("B99", Lp, shift())]);
    let found = evaluate(&only, "aA", &Options::default());
    assert_eq!(found.route("A"), None);
    assert_eq!(found.graphemes().unwrap().count(), Some(1));
}

/// ABC: Shift se pulsa en cada letra.
#[test]
fn shift_is_pressed_for_each_letter() {
    let found = evaluate(&iso(), "ABC", &Options::default());
    assert_eq!(found.activations().unwrap().count(), Some(6));
    assert_eq!(exact(found.keys_per_grapheme()), (6, 3));
}

#[test]
fn the_preferred_shift_is_the_one_asked_for() {
    for (shift, key, fallbacks) in [
        (ShiftHand::Opposite, "B11", 0),
        (ShiftHand::Right, "B11", 0),
        // A está en el meñique izquierdo, como el Shift izquierdo.
        (ShiftHand::Left, "B11", 1),
    ] {
        let found = evaluate(&iso(), "A", &shifting(shift));
        assert_eq!(found.route("A"), Some(vec![key, "C01"]), "{shift:?}");
        assert_eq!(found.fallbacks().unwrap().count(), Some(fallbacks));
    }
}
