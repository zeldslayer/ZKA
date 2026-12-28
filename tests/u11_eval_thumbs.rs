//! U11-B: el escenario con el pulgar contrario (D-107).

mod u11_eval_common;
use u11_eval_common::{board, evaluate, exact, metric, shift, text};
use zka_core::evaluation::{Metric, Options, Thumbs};
use zka_core::keyboard::Finger::{Lp, Lt, Rt};
use zka_core::keyboard::{Fingering, Hand, Keyboard, Letters, Preset};

fn ansi() -> Keyboard {
    Preset::Ansi
        .build(Letters::Us, Fingering::Traditional)
        .unwrap()
        .0
}

/// T-107.3.
#[test]
fn a_shared_thumb_key_brings_the_other_thumb() {
    let found = evaluate(&ansi(), "a b", &Options::default());
    assert_eq!(metric(&found, Metric::Alternation), (2, 2));
    assert_eq!(exact(found.hand(Hand::Left)), (2, 3));
    let other = found.other_thumb().expect("aviso");
    assert!(other.is_comparable());
    assert_eq!(metric(other, Metric::Alternation), (0, 2));
    assert_eq!(metric(other, Metric::SameHand), (2, 2));
    assert_eq!(exact(other.hand(Hand::Left)), (3, 3));
    assert_eq!(metric(other, Metric::Sfb).1, 2);
    assert_eq!(metric(other, Metric::SfsSame(1)).1, 1);
    assert_eq!(other.unique(), Some((3, 3)));
    assert!(other.other_thumb().is_none());
    // Sin pulsaciones en la tecla compartida no hay nada que comparar.
    assert!(evaluate(&ansi(), "ab", &Options::default())
        .other_thumb()
        .is_none());
}

/// T-107.4.
#[test]
fn excluding_thumbs_gives_no_other_scenario() {
    let options = Options {
        thumbs: Thumbs::Exclude,
        ..Options::default()
    };
    assert!(evaluate(&ansi(), "a b", &options).other_thumb().is_none());
}

/// T-107.6: con el pulgar contrario, `X` no se puede escribir.
#[test]
fn an_invalid_other_thumb_gives_no_figures_and_changes_nothing() {
    let keys = |shared: bool| {
        let mut built = board(&[("A01", Lt, shift()), ("A03", Rt, text("x"))]);
        built.set_shared_thumb("A03", shared).unwrap();
        built
    };
    let found = evaluate(&keys(true), "X", &Options::default());
    let alone = evaluate(&keys(false), "X", &Options::default());
    assert_eq!(found.hand(Hand::Left), alone.hand(Hand::Left));
    assert_eq!(found.unique(), Some((1, 1)));
    let other = found.other_thumb().expect("aviso");
    assert!(!other.is_comparable());
    assert_eq!(other.unique(), Some((0, 1)));
    assert_eq!(other.graphemes().unwrap().count(), Some(0));
    assert_eq!(other.metric(Metric::Alternation), None);
    assert_eq!(other.hand(Hand::Left), None);
    assert_eq!(other.thumbs(), None);
    assert_eq!(other.activations(), None);
    let fixed = board(&[("C01", Lp, text("a"))]);
    assert!(evaluate(&fixed, "a", &Options::default())
        .other_thumb()
        .is_none());
}
