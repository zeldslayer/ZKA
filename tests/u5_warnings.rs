//! U5-C: advertencias de representatividad (TP-025).

#[allow(dead_code)]
mod u5_common;

use u5_common::*;
use zka_core::composite::{Component, Composite, Processing};
use zka_core::corpus::{Action, Profile};
use zka_core::profile::CorpusProfile;
use zka_core::representativeness::{CompositeWarning, Thresholds, Warning};

/// Un documento con `graphemes` veces `a`.
fn sized(graphemes: usize) -> CorpusProfile {
    build(configuration(&[N1]), 256, &[&"a".repeat(graphemes)])
}

#[test]
fn a_corpus_warns_about_its_size_concentration_and_repetitions() {
    let thresholds = Thresholds::default();
    assert_eq!(
        thresholds,
        Thresholds {
            small_sample: 10_000,
            high_weight: 0.20,
            concentration: 0.50
        }
    );
    // Un solo documento: toda su muestra está en una partición.
    let all = |graphemes| Warning::HighConcentration {
        largest: graphemes,
        graphemes,
    };
    let small = Warning::SmallSample { graphemes: 9_999 };
    assert_eq!(sized(9_999).warnings(&thresholds), [small, all(9_999)]);
    assert_eq!(sized(10_000).warnings(&thresholds), [all(10_000)]);
    // Sin grafemas no hay muestra que describir.
    assert_eq!(corpus(&[]).warnings(&thresholds), []);
    assert_eq!(corpus(&[""]).warnings(&thresholds), []);
    // Dos particiones iguales: la mayor es el 50 %.
    let lax = Thresholds {
        small_sample: 0,
        ..thresholds
    };
    let halves = corpus(&["ab", "cd"]);
    assert_eq!(halves.occupied_partitions(), 2);
    let half = Warning::HighConcentration {
        largest: 2,
        graphemes: 4,
    };
    assert_eq!(halves.warnings(&lax), [half]);
    let thirds = corpus(&["ab", "cd", "ef"]);
    assert_eq!(thirds.occupied_partitions(), 3);
    assert_eq!(thirds.warnings(&lax), []);
    // Repetidos, también sin huellas.
    let repeated = corpus(&["ab", "cd", "ef", "ef", "cd", "ab"]);
    let warning = Warning::RepeatedDocuments {
        documents: 6,
        unique: 3,
    };
    assert_eq!(repeated.warnings(&lax), [warning]);
    assert_eq!(repeated.without_fingerprints().warnings(&lax), [warning]);
}

fn own(name: &str, warning: Warning) -> CompositeWarning {
    CompositeWarning::Component {
        reference: reference(name),
        warning,
    }
}

fn mix(components: Vec<(Component, f64)>) -> Composite {
    Composite::mix(components, Processing::MayDiffer).unwrap()
}

/// Solo la muestra pequeña: la concentración no puede alcanzar el umbral.
fn only_size() -> Thresholds {
    Thresholds {
        concentration: 2.0,
        ..Thresholds::default()
    }
}

#[test]
fn a_small_sample_with_a_high_weight_is_warned_twice() {
    let small = || component("a", sized(100));
    let big = || component("b", sized(10_000));
    let size = own("a", Warning::SmallSample { graphemes: 100 });
    let high = |weight| CompositeWarning::SmallSampleHighWeight {
        reference: reference("a"),
        graphemes: 100,
        weight,
    };
    let found = |one, other| {
        let composite = mix(vec![(small(), one), (big(), other)]);
        composite.warnings(&only_size())
    };
    // El umbral de peso se alcanza con el peso normalizado, 0,2.
    assert_eq!(found(1.0, 4.0), [size.clone(), high(0.2)]);
    assert_eq!(found(199.0, 801.0), std::slice::from_ref(&size));
    // Con peso cero no se advierte de él.
    assert_eq!(found(0.0, 1.0), []);
    // En la suma directa no hay pesos que advertir.
    let sum = Composite::sum(vec![small()]).unwrap();
    assert_eq!(sum.warnings(&only_size()), [size]);
}

#[test]
fn composite_warnings_come_in_a_fixed_order() {
    let mut removing = configuration(&[N1]);
    removing.processing = Profile::new([("z", Action::Remove)]).unwrap();
    let c = component("c", build(removing, 256, &["ab", "cd", "x"]));
    let a = component("a", corpus(&["ab", "cd", "cd"]));
    let b = component("b", corpus(&["ab", "q"]).without_fingerprints());
    let d = component("d", corpus(&["cd", "r"]));
    let ignored = component("e", corpus(&["ab"]).without_fingerprints());
    let components = vec![(d, 1.0), (ignored, 0.0), (c, 1.0), (b, 1.0), (a, 1.0)];
    let lax = Thresholds {
        small_sample: 0,
        ..only_size()
    };
    let overlap = |one, other, documents| CompositeWarning::Overlap {
        one: reference(one),
        other: reference(other),
        documents,
    };
    let repeated = Warning::RepeatedDocuments {
        documents: 3,
        unique: 2,
    };
    assert_eq!(
        mix(components).warnings(&lax),
        [
            own("a", repeated),
            CompositeWarning::DifferentProcessing,
            overlap("a", "c", 2),
            overlap("a", "d", 1),
            overlap("c", "d", 1),
            CompositeWarning::UnverifiableOverlap {
                reference: reference("b")
            },
        ]
    );
    // Con un solo corpus no hay solapamiento que verificar.
    let bare = component("b", corpus(&["ab"]).without_fingerprints());
    let alone = Composite::sum(vec![bare]).unwrap();
    assert_eq!(alone.warnings(&lax), []);
}

#[test]
fn rounding_does_not_hide_a_threshold_that_is_reached() {
    // El corpus pequeño es `a`; los otros dos son grandes y distintos.
    let warned = |weights: [f64; 3]| {
        let big = |name, letter: &str| {
            let text = letter.repeat(10_000);
            component(name, build(configuration(&[N1]), 256, &[&text]))
        };
        let components = vec![
            (component("a", sized(100)), weights[0]),
            (big("b", "b"), weights[1]),
            (big("c", "c"), weights[2]),
        ];
        let warnings = mix(components).warnings(&only_size());
        let high =
            |w: &CompositeWarning| matches!(w, CompositeWarning::SmallSampleHighWeight { .. });
        warnings.iter().any(high)
    };
    for weights in [[20.0, 70.0, 10.0], [20.0, 76.0, 4.0], [0.2, 0.12, 0.68]] {
        assert!(warned(weights), "{weights:?}");
    }
    assert!(!warned([19.9, 80.1, 0.0]));
    // 3 de 10 grafemas alcanzan 0,1 × 3, que en coma flotante es algo más.
    let thresholds = Thresholds {
        small_sample: 0,
        concentration: 0.1 * 3.0,
        ..Thresholds::default()
    };
    let corpus = corpus(&["abc", "de", "fg", "hij"]);
    assert_eq!(corpus.occupied_partitions(), 4);
    let reached = Warning::HighConcentration {
        largest: 3,
        graphemes: 10,
    };
    assert_eq!(corpus.warnings(&thresholds), [reached]);
}
