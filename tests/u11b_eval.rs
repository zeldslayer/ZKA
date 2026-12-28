//! Correcciones de la revisión de U11 en el cálculo (`docs/ENCARGO-U11B.md`).

mod u11_eval_common;
use u11_eval_common::{board, evaluate, exact, shift, text};
use zka_core::evaluation::{Metric, Options, Scope, Unreachable};
use zka_core::keyboard::Finger::{Li, Lp};
use zka_core::keyboard::{Finger, Hand};
use zka_core::keyboard::{Function, Legend, Level, Slot};

#[test]
fn what_cannot_be_typed_says_why_and_its_share_of_what_was_counted() {
    let layer = Legend::Function(Function::Layer("viva".to_owned()));
    let mut built = board(&[
        ("C01", Lp, text("a")),
        ("C02", Li, text("b")),
        ("C03", Lp, shift()),
        ("C04", Li, layer),
        ("C05", Li, text("x")),
    ]);
    built.assign("C02", None).unwrap();
    let on = |name| Slot::on(name, Level::Plain);
    // En una capa sin tecla que la active; con un Shift de su mismo dedo; en
    // AltGr, que no hay; y en una capa cuya tecla es de su mismo dedo.
    built
        .set_slot("C05", on("muerta"), Some(text("c")))
        .unwrap();
    built
        .set_slot("C01", Slot::base(Level::Shift), Some(text("d")))
        .unwrap();
    built
        .set_slot("C05", Slot::base(Level::AltGr), Some(text("e")))
        .unwrap();
    built.set_slot("C05", on("viva"), Some(text("f"))).unwrap();
    let options = Options {
        chosen: [("x".to_owned(), "C05".to_owned())].into(),
        ..Options::default()
    };
    let found = evaluate(&built, "aabcdefz", &options);
    for (grapheme, why) in [
        ("b", Unreachable::NoFinger),
        ("c", Unreachable::IdleLayer),
        ("d", Unreachable::FingerClash),
        ("e", Unreachable::NoModifier),
        ("f", Unreachable::FingerClash),
        ("z", Unreachable::NotOnKeyboard),
    ] {
        assert_eq!(found.why_missing(grapheme), Some(why), "{grapheme}");
        assert_eq!(exact(found.missing_share(grapheme)), (1, 8), "{grapheme}");
    }
    assert_eq!(found.why_missing("a"), None);
    assert!(found.missing_share("a").is_none());
}

#[test]
fn a_chosen_key_that_cannot_be_pressed_is_the_cause() {
    let mut two = board(&[("C01", Lp, text("a")), ("C02", Li, text("a"))]);
    two.assign("C02", None).unwrap();
    let options = Options {
        chosen: [("a".to_owned(), "C02".to_owned())].into(),
        ..Options::default()
    };
    let found = evaluate(&two, "a", &options);
    assert_eq!(found.why_missing("a"), Some(Unreachable::ChosenKey));
}

#[test]
fn the_analysis_gives_the_quotients_that_are_shown() {
    let built = board(&[("C01", Lp, text("a")), ("C02", Li, text("b"))]);
    let options = Options {
        scope: Scope::Alphabetic,
        ..Options::default()
    };
    let found = evaluate(&built, "abaz-", &options);
    // Se piden `abaz`, se escriben `aba` y lo contado son cinco grafemas.
    assert_eq!(exact(found.coverage()), (3, 4));
    assert_eq!(exact(found.unique_coverage()), (2, 3));
    assert_eq!(exact(found.total_coverage()), (3, 5));
    assert_eq!(exact(found.total_load()), (3, 3));
    assert_eq!(exact(found.key_share("C01")), (2, 3));
    assert!(found.key_share("Z9").is_none());
    // Dos parejas de una mano en tres grafemas escritos, por mil.
    assert_eq!(exact(found.per_thousand(Metric::SameHand)), (2000, 3));
}

#[test]
fn the_analysis_lists_the_metrics_that_are_shown() {
    let built = board(&[("C01", Lp, text("a"))]);
    let listed = evaluate(&built, "aaaa", &Options::default()).metrics();
    use Metric::*;
    assert_eq!(listed[..2], [Sfb, Skb]);
    let skips: Vec<Metric> = [1, 2, 3]
        .into_iter()
        .flat_map(|d| [SfsSame(d), SfsOther(d)])
        .collect();
    assert_eq!(listed[2..8], skips[..]);
    assert_eq!(listed.len(), 8 + 24);
    assert_eq!(listed.last(), Some(&CommunityBadRedirect));
}

#[test]
fn a_finger_knows_its_hand_and_its_rank() {
    let hands = Finger::ALL.map(Finger::hand);
    assert_eq!(hands[..5], [Hand::Left; 5]);
    assert_eq!(hands[5..], [Hand::Right; 5]);
    assert_eq!(
        Finger::ALL.map(Finger::rank),
        [0, 1, 2, 3, 4, 4, 3, 2, 1, 0]
    );
}

#[test]
fn a_key_gives_its_outline_and_a_keyboard_its_bounds() {
    let mut built = board(&[("C01", Lp, text("a")), ("C02", Li, text("b"))]);
    let [first, second] = [0, 1].map(|at| built.keys()[at].clone());
    assert_eq!(first.rectangles(10.0), [[-5.0, -5.0, 10.0, 10.0]]);
    assert_eq!(second.rectangles(1.0), [[0.5, -0.5, 1.0, 1.0]]);
    assert_eq!(built.bounds(10.0), [-5.0, -5.0, 15.0, 5.0]);
    built.assign("C01", None).unwrap();
}
