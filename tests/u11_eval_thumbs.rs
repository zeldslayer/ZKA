//! U11-B: el escenario de cada pulgar (D-107, que Q180 amplía).

mod u11_eval_common;
use u11_eval_common::{board, evaluate, exact, metric, shift, text};
use zka_core::evaluation::{Metric, Options, Split, Thumbs};
use zka_core::keyboard::Finger::{Lp, Lt, Rt};
use zka_core::keyboard::{Fingering, Hand, Keyboard, Letters, Preset};

fn ansi() -> Keyboard {
    Preset::Ansi
        .build(Letters::Us, Fingering::Traditional)
        .unwrap()
        .0
}

/// T-107.3: cada pulgar por su lado.
#[test]
fn a_shared_thumb_key_brings_both_thumbs() {
    let found = evaluate(&ansi(), "a b", &Options::default());
    let by_thumb = found.by_thumb().expect("aviso");
    assert_eq!(by_thumb.split(), Split::Halves);
    let (left, right) = (by_thumb.left(), by_thumb.right());
    assert_eq!(metric(right, Metric::Alternation), (2, 2));
    assert_eq!(exact(right.hand(Hand::Left)), (2, 3));
    assert_eq!(metric(left, Metric::Alternation), (0, 2));
    assert_eq!(metric(left, Metric::SameHand), (2, 2));
    assert_eq!(exact(left.hand(Hand::Left)), (3, 3));
    assert_eq!(metric(left, Metric::Sfb).1, 2);
    assert_eq!(metric(left, Metric::SfsSame(1)).1, 1);
    assert_eq!(left.unique(), Some((3, 3)));
    assert!(left.by_thumb().is_none());
    // Sin pulsaciones en la tecla compartida no hay nada que repartir.
    assert!(evaluate(&ansi(), "ab", &Options::default())
        .by_thumb()
        .is_none());
}

/// T-107.4, que Q180 cambia: excluir los pulgares del ritmo no quita el reparto.
#[test]
fn excluding_thumbs_still_shares_the_key() {
    let options = Options {
        thumbs: Thumbs::Exclude,
        ..Options::default()
    };
    assert!(evaluate(&ansi(), "a b", &options).by_thumb().is_some());
}

/// T-107.6: con el pulgar izquierdo, `X` no se puede escribir.
#[test]
fn an_invalid_thumb_gives_no_figures_and_changes_nothing() {
    let keys = |shared: bool| {
        let mut built = board(&[("A01", Lt, shift()), ("A03", Rt, text("x"))]);
        built.set_shared_thumb("A03", shared).unwrap();
        built
    };
    let found = evaluate(&keys(true), "X", &Options::default());
    let alone = evaluate(&keys(false), "X", &Options::default());
    assert_eq!(found.hand(Hand::Left), alone.hand(Hand::Left));
    assert_eq!(found.unique(), Some((1, 1)));
    let by_thumb = found.by_thumb().expect("aviso");
    assert_eq!(by_thumb.split(), Split::Right);
    let other = by_thumb.left();
    assert_eq!(other.unique(), Some((0, 1)));
    assert_eq!(other.graphemes().unwrap().count(), Some(0));
    assert_eq!(other.metric(Metric::Alternation), None);
    assert_eq!(other.hand(Hand::Left), None);
    assert_eq!(other.thumbs(), None);
    assert_eq!(other.activations(), None);
    let fixed = board(&[("C01", Lp, text("a"))]);
    assert!(evaluate(&fixed, "a", &Options::default())
        .by_thumb()
        .is_none());
}
