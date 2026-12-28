//! U11-B: lo que depende de una familia que falta no está disponible, y los
//! skipgrams a más distancia.

mod u11_eval_common;
use u11_eval_common::{all_families, board, counts_of, exact, metric, shift, skip, text};
use zka_core::evaluation::{analyze, Analysis, Frequencies, Metric, Options, Scope};
use zka_core::keyboard::Finger::{Lm, Lp, Lr, Rp};
use zka_core::keyboard::{Hand, Keyboard};
use zka_core::statistics::Family;

fn keys() -> Keyboard {
    board(&[
        ("C01", Lp, text("a")),
        ("C02", Lr, text("b")),
        ("C03", Lm, text("c")),
        ("B11", Rp, shift()),
    ])
}

fn with(families: &[Family], written: &str, options: &Options) -> Analysis {
    let counts = counts_of(&[written], families);
    analyze(&keys(), &Frequencies::from_counts(&counts), options).unwrap()
}

#[test]
fn a_missing_family_is_not_zero() {
    use Family::{Bigrams, Trigrams, Unigrams};
    let options = Options::default();
    let found = with(&[Unigrams], "abc", &options);
    assert_eq!(found.activations().unwrap().count(), Some(3));
    assert_eq!(found.metric(Metric::Sfb), None);
    assert_eq!(found.metric(Metric::OneHand), None);
    let found = with(&[Unigrams, Bigrams], "abc", &options);
    assert_eq!(metric(&found, Metric::Sfb), (0, 2));
    assert_eq!(found.metric(Metric::OneHand), None);
    for families in [&[Bigrams, Trigrams][..], &[]] {
        let found = with(families, "abc", &options);
        assert_eq!(found.activations(), None);
        assert_eq!(found.graphemes(), None);
        assert_eq!(found.required(), None);
        assert_eq!(found.missing(), None);
        assert_eq!(found.unique(), None);
        assert_eq!(found.fallbacks(), None);
        assert_eq!(found.finger(Lp), None);
        assert_eq!(found.hand(Hand::Left), None);
        assert_eq!(found.thumbs(), None);
        assert_eq!(found.key("C01"), None);
        assert_eq!(found.keys_per_grapheme(), None);
        assert_eq!(found.metric(Metric::Sfb), None);
        assert_eq!(found.metric(Metric::OneHand), None);
    }
    let found = with(&[Unigrams, Trigrams], "abc", &options);
    assert_eq!(found.metric(Metric::OneHand), None);
}

/// T-094.5.
#[test]
fn farther_skipgrams_need_single_presses_and_nothing_in_between() {
    let far = |written: &str, options: &Options| {
        let found = with(&all_families(), written, options);
        (
            found.metric(Metric::SfsSame(2)).map(|f| exact(Some(f))),
            found.metric(Metric::SfsOther(2)).map(|f| exact(Some(f))),
        )
    };
    let options = Options::default();
    assert_eq!(far("abca", &options), (Some((1, 1)), Some((0, 1))));
    let found = with(&all_families(), "abcab", &options);
    assert_eq!(exact(found.metric(Metric::SfsSame(3))), (0, 1));
    assert_eq!(found.skip_distances(), [1, 2, 3]);
    // Más de una pulsación, algo inaccesible o algo fuera del ámbito.
    assert_eq!(far("abcA", &options), (None, None));
    assert_eq!(far("ab?a", &options), (None, None));
    let alphabetic = Options {
        scope: Scope::Alphabetic,
        ..Options::default()
    };
    assert_eq!(far("ab1a", &alphabetic), (None, None));
    // La distancia 1 es exacta de todos modos.
    let found = with(&all_families(), "ab?a", &options);
    assert_eq!(metric(&found, Metric::SfsSame(1)), (0, 0));
    // Sin la familia.
    let found = with(&[Family::Unigrams, skip(2)], "abca", &options);
    assert_eq!(exact(found.metric(Metric::SfsSame(2))), (1, 1));
    assert_eq!(found.metric(Metric::SfsSame(3)), None);
    assert_eq!(found.skip_distances(), [2]);
}
