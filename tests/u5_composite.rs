//! U5-B: composición de corpus. Contrato de `docs/ENCARGO-U5.md`.

#[allow(dead_code)]
mod u5_common;

use u5_common::*;
use zka_core::composite::{Composite, Processing};
use zka_core::statistics::Family;

fn half_and_half() -> Composite {
    let components = vec![(es(), 1.0), (en(), 1.0)];
    Composite::mix(components, Processing::MustMatch).unwrap()
}

/// Tasa por grafema y fracción de un patrón.
#[track_caller]
fn rates(composite: &Composite, family: Family, pattern: &[&str]) -> (f64, f64) {
    let rates = composite.pattern(family, pattern).unwrap();
    (rates.per_grapheme.unwrap(), rates.share.unwrap())
}

#[test]
fn a_mix_weights_the_rates_per_grapheme() {
    let mix = half_and_half();
    assert!(mix.counts().is_none());
    let (rate, share) = rates(&mix, N1, &["a"]);
    close(rate, 5.0 / 12.0);
    close(share, 5.0 / 12.0);
    let (rate, share) = rates(&mix, N2, &["a", "n"]);
    close(rate, 1.0 / 6.0);
    close(share, 2.0 / 9.0);
    assert_eq!(rates(&mix, N2, &["z", "z"]), (0.0, 0.0));
    let bigrams = mix.family(N2).unwrap();
    close(bigrams.windows_per_grapheme, 0.75);
    let an = &bigrams.patterns[&vec!["a".to_owned(), "n".to_owned()]];
    assert_eq!((an.per_grapheme, an.share), rates(&mix, N2, &["a", "n"]));
    assert!(mix.pattern(N2, &["a"]).is_err());
}

#[test]
fn a_direct_sum_adds_the_counts() {
    let sum = Composite::sum(vec![es(), en()]).unwrap();
    let (rate, share) = rates(&sum, N1, &["a"]);
    close(rate, 4.0 / 9.0);
    close(share, 4.0 / 9.0);
    let (rate, share) = rates(&sum, N2, &["a", "n"]);
    close(rate, 2.0 / 9.0);
    close(share, 2.0 / 7.0);
    // Lo mismo que un corpus con todos los documentos.
    let together = corpus(&["banana", "abc"]);
    assert_eq!(sum.counts(), Some(together.counts()));
    close(sum.family(N2).unwrap().windows_per_grapheme, 7.0 / 9.0);
    let weights: Vec<_> = sum
        .members()
        .iter()
        .map(|m| (m.given(), m.weight()))
        .collect();
    assert_eq!(weights, [(None, Some(3.0 / 9.0)), (None, Some(6.0 / 9.0))]);
    assert_eq!(sum.members()[0].component(), &en());
}

/// Un corpus de unigramas de un documento: `frequent` veces `a` y `b` hasta `total`.
fn large(name: &str, frequent: usize, total: usize) -> zka_core::composite::Component {
    let text = "a".repeat(frequent) + &"b".repeat(total - frequent);
    component(name, build(configuration(&[N1]), 256, &[&text]))
}

#[test]
fn fixed_weights_and_sizes_give_different_results() {
    let big = large("grande", 120_000, 1_000_000);
    let small = large("chico", 8_000, 100_000);
    let components = vec![(big.clone(), 50.0), (small.clone(), 50.0)];
    let mix = Composite::mix(components, Processing::MustMatch).unwrap();
    close(rates(&mix, N1, &["a"]).0, 0.10);
    let sum = Composite::sum(vec![big, small]).unwrap();
    close(rates(&sum, N1, &["a"]).0, 128_000.0 / 1_100_000.0);
}

/// Todos los bits de una familia de la mezcla.
fn bits(composite: &Composite, family: Family) -> (u64, Vec<(Vec<String>, u64, u64)>) {
    let rates = composite.family(family).unwrap();
    let patterns = rates
        .patterns
        .into_iter()
        .map(|(pattern, r)| (pattern, r.per_grapheme.to_bits(), r.share.to_bits()));
    (rates.windows_per_grapheme.to_bits(), patterns.collect())
}

#[test]
fn repeating_documents_in_a_corpus_changes_no_bit_of_a_mix() {
    let mixed = |texts: &[&str]| {
        let components = vec![(component("es", corpus(texts)), 0.7), (en(), 0.3)];
        Composite::mix(components, Processing::MustMatch).unwrap()
    };
    let once = mixed(&["banana", "cabana"]);
    for copies in [2, 3, 7] {
        let repeated = mixed(&["banana", "cabana"].repeat(copies));
        for family in [N1, N2, skip1()] {
            assert_eq!(bits(&repeated, family), bits(&once, family), "{copies}");
        }
    }
}
