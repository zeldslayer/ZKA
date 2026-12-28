//! U11-B: cobertura, lo que interrumpe, ámbitos, cargas y pulgares.

mod u11_eval_common;
use u11_eval_common::{board, evaluate, exact, metric, shift, text};
use zka_core::evaluation::{Metric, Options, Scope, Thumbs};
use zka_core::keyboard::Finger::{Li, Lp, Lr, Rp, Rt};
use zka_core::keyboard::{Finger, Hand};
use zka_core::keyboard::{Fingering, Keyboard, Letters, Preset};

/// a?b con ? inaccesible: no hay ab, y se cubren 2 de 3.
#[test]
fn what_cannot_be_written_interrupts_and_is_counted() {
    let built = board(&[
        ("C01", Lp, text("a")),
        ("C02", Lr, text("b")),
        ("B11", Rp, shift()),
    ]);
    let found = evaluate(&built, "a?b", &Options::default());
    assert_eq!(metric(&found, Metric::SameHand), (0, 0));
    assert_eq!(metric(&found, Metric::OneHand), (0, 0));
    assert_eq!(metric(&found, Metric::SfsOther(1)), (0, 0));
    assert_eq!(found.graphemes().unwrap().count(), Some(2));
    assert_eq!(found.required().unwrap().count(), Some(3));
    assert_eq!(found.unique(), Some((2, 3)));
    let missing: Vec<_> = found.missing().unwrap().iter().collect();
    assert_eq!(missing.len(), 1);
    assert_eq!(
        (missing[0].0.as_str(), missing[0].1.count()),
        ("?", Some(1))
    );
}

/// T-094.6.
#[test]
fn a_skipgram_of_presses_exists_without_one_of_text() {
    let built = board(&[
        ("C01", Lp, text("a")),
        ("C10", Rp, text("b")),
        ("B11", Rp, shift()),
    ]);
    let found = evaluate(&built, "Ab", &Options::default());
    assert_eq!(found.route("A"), Some(vec!["B11", "C01"]));
    assert_eq!(metric(&found, Metric::SfsOther(1)), (1, 1));
    assert_eq!(metric(&found, Metric::SfsSame(1)), (0, 1));
}

#[test]
fn fingers_hands_and_keys_share_the_presses() {
    let built = board(&[
        ("C01", Lp, text("a")),
        ("C04", Li, text("b")),
        ("B11", Rp, shift()),
    ]);
    let found = evaluate(&built, "Abb", &Options::default());
    assert_eq!(exact(found.finger(Li)), (2, 4));
    assert_eq!(exact(found.finger(Rp)), (1, 4));
    assert_eq!(exact(found.finger(Lr)), (0, 4));
    assert_eq!(exact(found.hand(Hand::Left)), (3, 4));
    assert_eq!(exact(found.hand(Hand::Right)), (1, 4));
    assert_eq!(found.key("C04").unwrap().count(), Some(2));
    assert_eq!(found.key("C01").unwrap().count(), Some(1));
}

fn alphabetic() -> Options {
    Options {
        scope: Scope::Alphabetic,
        ..Options::default()
    }
}

fn qwerty() -> Keyboard {
    Preset::Iso
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap()
        .0
}

/// T-098.1 a T-098.3.
#[test]
fn the_alphabetic_scope_leaves_the_rest_as_a_boundary() {
    let found = evaluate(&qwerty(), "a1b", &Options::default());
    assert_eq!(metric(&found, Metric::SameHand).1, 2);
    let found = evaluate(&qwerty(), "a1b", &alphabetic());
    assert_eq!(metric(&found, Metric::SameHand), (0, 0));
    assert_eq!(metric(&found, Metric::OneHand), (0, 0));
    assert_eq!(found.required().unwrap().count(), Some(2));
    assert_eq!(found.missing().unwrap().len(), 0);
    assert_eq!(found.route("1"), None);
    let direct = board(&[("C10", Rp, text("ñ")), ("C01", Lp, text("á"))]);
    let found = evaluate(&direct, "ñá", &alphabetic());
    assert_eq!(metric(&found, Metric::Alternation), (1, 1));
    let found = evaluate(&qwerty(), "A", &alphabetic());
    assert_eq!(found.route("A"), Some(vec!["B11", "C01"]));
    assert_eq!(found.activations().unwrap().count(), Some(2));
    assert_eq!(found.unicode_version(), char::UNICODE_VERSION);
}

fn excluding() -> Options {
    Options {
        thumbs: Thumbs::Exclude,
        ..Options::default()
    }
}

/// T-097.1 a T-097.3.
#[test]
fn excluding_thumbs_only_touches_the_rhythm_of_hands() {
    let built = board(&[
        ("C01", Lp, text("a")),
        ("C04", Li, text("b")),
        ("A03", Rt, text(" ")),
    ]);
    let without = evaluate(&built, "a b", &excluding());
    assert_eq!(metric(&without, Metric::Alternation), (0, 0));
    assert_eq!(without.metric(Metric::Alternation).unwrap().ratio(), None);
    assert_eq!(metric(&without, Metric::OneHand), (0, 0));
    assert_eq!(exact(without.non_thumb_hand(Hand::Left)), (2, 2));
    let with = evaluate(&built, "a b", &Options::default());
    assert_eq!(metric(&with, Metric::Alternation), (2, 2));
    assert_eq!(exact(with.hand(Hand::Left)), (2, 3));
    assert_eq!(exact(with.non_thumb_hand(Hand::Left)), (2, 2));
    assert_eq!(exact(with.thumbs()), (1, 3));
    for found in [
        Metric::Sfb,
        Metric::Skb,
        Metric::SfsSame(1),
        Metric::SfsOther(1),
    ] {
        assert_eq!(metric(&with, found), metric(&without, found), "{found:?}");
    }
    assert_eq!(metric(&without, Metric::Sfb).1, 2);
    for finger in Finger::ALL {
        assert_eq!(with.finger(finger), without.finger(finger));
    }
    assert_eq!(exact(without.keys_per_grapheme()), (3, 3));
}

/// T-108.4.
#[test]
fn with_only_thumbs_the_balance_without_them_is_undefined() {
    let built = board(&[("A03", Rt, text(" "))]);
    let found = evaluate(&built, "  ", &Options::default());
    assert_eq!(exact(found.non_thumb_hand(Hand::Left)), (0, 0));
    assert_eq!(found.non_thumb_hand(Hand::Left).unwrap().ratio(), None);
    assert_eq!(exact(found.thumbs()), (2, 2));
    assert_eq!(exact(found.hand(Hand::Right)), (2, 2));
}
