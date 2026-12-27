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
