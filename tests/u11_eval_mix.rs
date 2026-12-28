//! U11-B: con una mezcla, tasas por grafema; con una suma, conteos.

mod u11_eval_common;
#[allow(dead_code)]
mod u5_common;
use u11_eval_common::{board, exact, metric, text};
use u5_common::{build, component, configuration};
use zka_core::composite::{Composite, Processing};
use zka_core::evaluation::{analyze, Analysis, Fraction, Frequencies, Metric, Options};
use zka_core::keyboard::Finger::{Li, Lp};
use zka_core::keyboard::Keyboard;
use zka_core::statistics::Family;

fn keys() -> Keyboard {
    board(&[("C01", Lp, text("a")), ("C04", Li, text("b"))])
}

fn corpora() -> [zka_core::composite::Component; 2] {
    let families = [Family::Unigrams, Family::Bigrams, Family::Trigrams];
    let corpus = |texts: &[&str]| build(configuration(&families), 4, texts);
    [
        component("x", corpus(&["ab"])),
        component("y", corpus(&["aaaa"])),
    ]
}

fn measured(composite: &Composite) -> Analysis {
    let frequencies = Frequencies::from_composite(composite);
    analyze(&keys(), &frequencies, &Options::default()).unwrap()
}

#[track_caller]
fn close(found: Option<Fraction>, part: f64, whole: f64) {
    let found = found.expect("disponible");
    for (found, expected) in [(found.part, part), (found.whole, whole)] {
        assert_eq!(found.count(), None);
        assert!(
            (found.value() - expected).abs() < 1e-14,
            "{found:?} no es {expected}"
        );
    }
}

/// Con pesos iguales: a 0,75 y b 0,25 por grafema; ab 0,25 y aa 0,375, sobre
/// 0,625 ventanas de dos.
#[test]
fn a_mix_weighs_rates_per_grapheme() {
    let [x, y] = corpora();
    let mix = Composite::mix(vec![(x, 1.0), (y, 1.0)], Processing::MustMatch).unwrap();
    let found = measured(&mix);
    close(found.finger(Li), 0.25, 1.0);
    close(found.keys_per_grapheme(), 1.0, 1.0);
    close(found.metric(Metric::Skb), 0.375, 0.625);
    close(found.metric(Metric::SameHand), 0.625, 0.625);
    // aaa: dos ventanas de cuatro grafemas, a medias.
    close(found.metric(Metric::OneHand), 0.25, 0.25);
    assert_eq!(found.unique(), Some((2, 2)));
    assert_eq!(found.metric(Metric::SfsSame(2)), None);
}

#[test]
fn a_direct_sum_keeps_exact_counts() {
    let sum = Composite::sum(corpora().into()).unwrap();
    let found = measured(&sum);
    assert_eq!(exact(found.finger(Li)), (1, 6));
    assert_eq!(metric(&found, Metric::Skb), (3, 4));
}
