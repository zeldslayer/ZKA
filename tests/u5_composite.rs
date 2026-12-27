//! U5-B: composición de corpus. Contrato de `docs/ENCARGO-U5.md`.

#[allow(dead_code)]
mod u5_common;

use std::collections::BTreeSet;
use std::num::NonZeroU64;

use u5_common::*;
use zka_core::composite::{Composite, CompositeError, Processing};
use zka_core::corpus::{Action, Profile};
use zka_core::identity::Fingerprint;
use zka_core::profile::Uncertainty;
use zka_core::statistics::{Family, Unavailable};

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

/// Los pesos normalizados de `es` y `en` con esos pesos dados.
fn weights(es_weight: f64, en_weight: f64) -> Result<(f64, f64), CompositeError> {
    let components = vec![(es(), es_weight), (en(), en_weight)];
    let mix = Composite::mix(components, Processing::MustMatch)?;
    let [en, es] = mix.members() else {
        panic!("dos miembros");
    };
    assert_eq!(es.given().map(f64::to_bits), Some(es_weight.to_bits()));
    Ok((es.weight().unwrap(), en.weight().unwrap()))
}

#[test]
fn weights_are_normalized_without_overflowing() {
    for (one, other) in [(7.0, 3.0), (0.7, 0.3)] {
        let (es, en) = weights(one, other).unwrap();
        assert!((es - 0.7).abs() <= 0.7 * 1e-15, "{es}");
        assert!((en - 0.3).abs() <= 0.3 * 1e-15, "{en}");
    }
    assert_eq!(weights(1e308, 1e308), Ok((0.5, 0.5)));
    assert_eq!(weights(5e-324, 5e-324), Ok((0.5, 0.5)));
    let (es, en) = weights(-0.0, 1.0).unwrap();
    assert_eq!((es.to_bits(), en), (0.0_f64.to_bits(), 1.0));
}

#[test]
fn unusable_weights_are_refused() {
    let invalid = |name| Err(CompositeError::InvalidWeight(reference(name)));
    assert_eq!(weights(1.0, 5e-324), invalid("en"));
    for weight in [f64::NAN, -1.0, f64::INFINITY] {
        assert_eq!(weights(weight, 1.0), invalid("es"), "{weight}");
        // Manda la primera referencia, no el orden en que se dieron.
        assert_eq!(weights(weight, weight), invalid("en"), "{weight}");
    }
    assert_eq!(weights(0.0, 0.0), Err(CompositeError::NoPositiveWeight));
    assert_eq!(weights(-0.0, 0.0), Err(CompositeError::NoPositiveWeight));
    let nothing = Composite::mix(vec![], Processing::MustMatch);
    assert_eq!(nothing, Err(CompositeError::NoComponents));
    assert_eq!(Composite::sum(vec![]), Err(CompositeError::NoComponents));
    let message = CompositeError::InvalidWeight(reference("en")).to_string();
    assert_eq!(message, "el peso de «en» (versión 1) no es válido");
}

fn empty(name: &str) -> zka_core::composite::Component {
    component(name, corpus(&[]))
}

#[test]
fn an_empty_corpus_cannot_carry_weight() {
    let with_empty = |weight| {
        let components = vec![(es(), 1.0), (empty("vacio"), weight)];
        Composite::mix(components, Processing::MustMatch)
    };
    assert_eq!(
        with_empty(1.0),
        Err(CompositeError::EmptyWithWeight(reference("vacio")))
    );
    let alone = Composite::mix(vec![(es(), 1.0)], Processing::MustMatch).unwrap();
    let ignored = with_empty(0.0).unwrap();
    assert_eq!(ignored.members().len(), 2);
    for family in [N1, N2, skip1()] {
        assert_eq!(bits(&ignored, family), bits(&alone, family));
    }
}

#[test]
fn a_sum_of_empty_corpora_has_undefined_rates() {
    let sum = Composite::sum(vec![empty("a"), empty("b")]).unwrap();
    assert_eq!(sum.counts().unwrap().graphemes(), 0);
    let counted = sum.counts().unwrap().pattern(N1, &["a"]).unwrap();
    assert_eq!(counted.count, Ok(0));
    let rates = sum.pattern(N1, &["a"]).unwrap();
    assert_eq!(rates.per_grapheme, Err(Unavailable::ZeroDenominator));
    assert_eq!(rates.share, Err(Unavailable::ZeroDenominator));
    assert_eq!(sum.family(N1), Err(Unavailable::ZeroDenominator));
    assert!(sum.members().iter().all(|m| m.weight().is_none()));
}

#[test]
fn a_family_without_windows_has_rates_but_no_share() {
    let one = |name, text| component(name, build(configuration(&[N2]), 256, &[text]));
    let components = vec![(one("a", "a"), 1.0), (one("b", "b"), 1.0)];
    let mix = Composite::mix(components, Processing::MustMatch).unwrap();
    let rates = mix.pattern(N2, &["a", "b"]).unwrap();
    assert_eq!(rates.per_grapheme, Ok(0.0));
    assert_eq!(rates.share, Err(Unavailable::ZeroDenominator));
    assert_eq!(mix.family(N2).unwrap().windows_per_grapheme, 0.0);
}

#[test]
fn a_family_needs_every_component_that_takes_part() {
    let only_n1 = |name, texts: &[&str]| component(name, build(configuration(&[N1]), 256, texts));
    let missing = Err(Unavailable::FamilyNotCounted);
    let refused = |composite: &Composite, names: &[&str]| {
        assert_eq!(composite.family(N2), missing);
        let rates = composite.pattern(N2, &["a", "n"]).unwrap();
        assert_eq!(rates.per_grapheme, Err(Unavailable::FamilyNotCounted));
        assert_eq!(rates.share, Err(Unavailable::FamilyNotCounted));
        let names: Vec<_> = names.iter().map(|name| reference(name)).collect();
        assert_eq!(composite.lacking(N2), names.iter().collect::<Vec<_>>());
    };
    // Interviene: no se renormaliza entre los demás.
    let components = vec![(es(), 1.0), (only_n1("x", &["abc"]), 1.0)];
    let mix = Composite::mix(components, Processing::MustMatch).unwrap();
    refused(&mix, &["x"]);
    assert!(mix.family(N1).is_ok());
    assert!(mix.lacking(N1).is_empty());
    // Peso cero: no interviene.
    let components = vec![(es(), 1.0), (only_n1("x", &["abc"]), 0.0)];
    let mix = Composite::mix(components, Processing::MustMatch).unwrap();
    assert!(mix.family(N2).is_ok() && mix.lacking(N2).is_empty());
    let sum = Composite::sum(vec![es(), only_n1("x", &["abc"])]).unwrap();
    refused(&sum, &["x"]);
    assert!(sum.counts().unwrap().family(N2).is_none());
    assert!(sum.counts().unwrap().family(N1).is_some());
    // En la suma, un corpus sin grafemas tampoco interviene.
    let sum = Composite::sum(vec![es(), only_n1("x", &[])]).unwrap();
    assert!(sum.lacking(N2).is_empty());
    assert_eq!(
        sum.counts().unwrap().family(N2),
        es().profile.counts().family(N2)
    );
    // Si no interviene nadie, deciden todos.
    let sum = Composite::sum(vec![empty("a"), only_n1("x", &[])]).unwrap();
    refused(&sum, &["x"]);
}

#[test]
fn different_processing_rules_need_to_be_accepted() {
    let removing = |name, texts: &[&str]| {
        let mut configuration = configuration(&[N1]);
        configuration.processing = Profile::new([("a", Action::Remove)]).unwrap();
        component(name, build(configuration, 256, texts))
    };
    let refused = Err(CompositeError::DifferentProcessing);
    let both = vec![(es(), 1.0), (removing("x", &["abc"]), 1.0)];
    assert_eq!(Composite::mix(both.clone(), Processing::MustMatch), refused);
    assert!(Composite::mix(both, Processing::MayDiffer).is_ok());
    // Precede a los pesos no válidos.
    let invalid = vec![(es(), 1.0), (removing("x", &["abc"]), f64::INFINITY)];
    assert_eq!(Composite::mix(invalid, Processing::MustMatch), refused);
    // Con peso cero no intervienen sus reglas.
    let ignored = vec![(es(), 1.0), (removing("x", &["abc"]), 0.0)];
    assert!(Composite::mix(ignored, Processing::MustMatch).is_ok());
    // La suma las exige iguales a todos, aunque no aporten grafemas.
    assert_eq!(Composite::sum(vec![es(), removing("x", &[])]), refused);
}

#[test]
fn a_reference_cannot_be_repeated() {
    let repeated = Err(CompositeError::Repeated(reference("es")));
    let mix = |weight| {
        let components = vec![(es(), 1.0), (es(), weight)];
        Composite::mix(components, Processing::MustMatch)
    };
    // También con peso cero, y antes que cualquier peso no válido.
    for weight in [1.0, 0.0, f64::NAN] {
        assert_eq!(mix(weight), repeated, "{weight}");
    }
    assert_eq!(Composite::sum(vec![es(), en(), es()]), repeated);
    // Otra versión del mismo corpus es otra referencia.
    let mut other = es();
    other.reference.version = 2;
    assert!(Composite::sum(vec![es(), other]).is_ok());
}

#[test]
fn documents_are_counted_with_and_without_multiplicity() {
    let x = component("x", corpus(&["banana", "banana", "cd"]));
    let sum = Composite::sum(vec![es(), x.clone(), en()]).unwrap();
    assert_eq!(sum.documents(), Some(5));
    assert_eq!(sum.unique_documents(), Some(3));
    // En la mezcla solo cuentan los que intervienen.
    let components = vec![(es(), 1.0), (x.clone(), 1.0), (en(), 0.0)];
    let mix = Composite::mix(components, Processing::MustMatch).unwrap();
    assert_eq!(
        (mix.documents(), mix.unique_documents()),
        (Some(4), Some(2))
    );
    // En la suma cuentan todos, también los documentos sin grafemas.
    let blank = component("vacio", corpus(&[""]));
    let sum = Composite::sum(vec![es(), blank]).unwrap();
    assert_eq!(
        (sum.documents(), sum.unique_documents()),
        (Some(2), Some(2))
    );
    // Sin huellas no se sabe qué comparten dos corpus...
    let bare = component("x", x.profile.without_fingerprints());
    let sum = Composite::sum(vec![es(), bare.clone()]).unwrap();
    assert_eq!((sum.documents(), sum.unique_documents()), (Some(4), None));
    // ...pero uno solo conserva su número de distintos.
    let sum = Composite::sum(vec![bare]).unwrap();
    assert_eq!(sum.unique_documents(), Some(2));
}

/// Un corpus con un documento en cada una de `occupied` particiones de `k`.
fn spread(name: &str, k: u32, occupied: usize) -> zka_core::composite::Component {
    let partitions = NonZeroU64::new(k.into()).unwrap();
    let mut taken = BTreeSet::new();
    let texts: Vec<String> = (0..)
        .map(|number| format!("{name} {number}"))
        .filter(|text| taken.insert(Fingerprint::of_segments(&[text]).partition(partitions)))
        .take(occupied)
        .collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let profile = build(configuration(&[N1]), k, &texts);
    assert_eq!(profile.occupied_partitions() as usize, occupied);
    component(name, profile)
}

fn equal_mix(components: Vec<zka_core::composite::Component>) -> Composite {
    let weighted = components.into_iter().map(|c| (c, 1.0)).collect();
    Composite::mix(weighted, Processing::MustMatch).unwrap()
}

#[test]
fn uncertainty_depends_on_the_weakest_component_and_on_overlap() {
    use Uncertainty::{Available, Exploratory, Unavailable};
    let bare = |c: zka_core::composite::Component| {
        component(&c.reference.corpus, c.profile.without_fingerprints())
    };
    let six = |name| spread(name, 256, 6);
    let found = |components| equal_mix(components).uncertainty();
    assert_eq!(found(vec![six("a"), six("b")]), Available);
    assert_eq!(found(vec![six("a"), spread("b", 256, 5)]), Exploratory);
    assert_eq!(found(vec![six("a"), spread("b", 256, 2)]), Exploratory);
    assert_eq!(found(vec![six("a"), spread("b", 256, 1)]), Unavailable);
    // Los mismos documentos en dos componentes.
    let mut copy = six("a");
    copy.reference = reference("copia");
    assert_eq!(found(vec![six("a"), copy.clone()]), Unavailable);
    // Sin huellas no se puede saber; con un solo componente no hace falta.
    assert_eq!(found(vec![six("a"), bare(copy.clone())]), Exploratory);
    assert_eq!(found(vec![bare(six("a"))]), Available);
    // El solapamiento conocido manda sobre el no verificable.
    let third = bare(six("c"));
    assert_eq!(found(vec![six("a"), copy, third]), Unavailable);
    // Quien no interviene no cuenta; si no interviene nadie, no hay nada.
    let components = vec![(six("a"), 1.0), (spread("b", 256, 1), 0.0)];
    let mix = Composite::mix(components, Processing::MustMatch).unwrap();
    assert_eq!(mix.uncertainty(), Available);
    let sum = Composite::sum(vec![empty("a")]).unwrap();
    assert_eq!(sum.uncertainty(), Unavailable);
}

#[test]
fn coherent_folds_need_one_k_or_a_common_divisor() {
    let with = |name, k| component(name, build(configuration(&[N1]), k, &["ab"]));
    let folds = |components, f| equal_mix(components).has_coherent_folds(f);
    let same = || vec![with("a", 10), with("b", 10)];
    assert!(folds(same(), 2) && folds(same(), 3) && folds(same(), 10));
    assert!(!folds(same(), 0) && !folds(same(), 1) && !folds(same(), 11));
    let different = || vec![with("a", 10), with("b", 20)];
    assert!(folds(different(), 2) && folds(different(), 5) && folds(different(), 10));
    assert!(!folds(different(), 3) && !folds(different(), 20));
    // Quien no interviene no cuenta.
    let components = vec![(with("a", 10), 1.0), (with("b", 3), 0.0)];
    let mix = Composite::mix(components, Processing::MustMatch).unwrap();
    assert!(mix.has_coherent_folds(10));
    let sum = Composite::sum(vec![empty("a")]).unwrap();
    assert!(!sum.has_coherent_folds(2));
}

#[test]
fn a_negligible_weight_is_refused_before_any_term_becomes_subnormal() {
    let invalid = Err(CompositeError::InvalidWeight(reference("en")));
    assert_eq!(weights(1.0, 1e-201), invalid);
    // Solo el de peso ínfimo tiene bigramas: la fracción sigue siendo C/T.
    let one = component("x", corpus(&["a"]));
    let components = vec![(one, 1.0), (es(), 1e-199)];
    let mix = Composite::mix(components, Processing::MustMatch).unwrap();
    close(rates(&mix, N2, &["a", "n"]).1, 2.0 / 5.0);
}
