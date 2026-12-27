//! U5-C: advertencias de representatividad (TP-025).

#[allow(dead_code)]
mod u5_common;

use u5_common::*;
use zka_core::profile::CorpusProfile;
use zka_core::representativeness::{Thresholds, Warning};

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
