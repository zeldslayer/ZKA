//! U11-B: la ruta de cada grafema.

mod u11_eval_common;
use u11_eval_common::{board, evaluate, exact, metric, shift, text};
use zka_core::evaluation::{Metric, Options};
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
