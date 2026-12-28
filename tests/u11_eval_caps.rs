//! U11-B: Bloq Mayús (Q99).

mod u11_eval_common;
use u11_eval_common::{board, counts_of, evaluate, exact, metric, shift, text};
use zka_core::evaluation::{analyze, AnalysisError, Frequencies, Metric, Options};
use zka_core::keyboard::Finger::{Li, Lp, Rp};
use zka_core::keyboard::{Fingering, Function, Keyboard, Legend, Letters, Preset};
use zka_core::statistics::Family;

fn caps() -> Options {
    Options {
        caps_lock: true,
        ..Options::default()
    }
}

fn iso() -> Keyboard {
    Preset::Iso
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap()
        .0
}

fn small() -> Keyboard {
    board(&[
        ("C00", Lp, Legend::Function(Function::Caps)),
        ("C01", Lp, text("a")),
        ("C04", Li, text("b")),
        ("B11", Rp, shift()),
    ])
}

#[test]
fn a_run_of_capitals_is_written_between_two_presses_of_caps() {
    for (written, without, with) in [("ZKA", 6, 5), ("HOLA MUNDO", 19, 14), ("A a A", 7, 7)] {
        for (options, presses) in [(Options::default(), without), (caps(), with)] {
            let found = evaluate(&iso(), written, &options);
            assert_eq!(
                found.activations().unwrap().count(),
                Some(presses),
                "{written}"
            );
        }
    }
    // `[Caps] a b [Caps]`: SFB de Caps con `a`, y una mano.
    let found = evaluate(&small(), "AB", &caps());
    assert_eq!(found.activations().unwrap().count(), Some(4));
    assert_eq!(found.key("C00").unwrap().count(), Some(2));
    assert_eq!(found.key("B11").unwrap().count(), Some(0));
    assert_eq!(metric(&found, Metric::Sfb), (1, 3));
    assert_eq!(metric(&found, Metric::SameHand), (3, 3));
    assert_eq!(found.unique(), Some((2, 2)));
    // Con rachas no hay nada de tres pulsaciones.
    for three in [Metric::OneHand, Metric::SfsSame(1), Metric::Redirect] {
        assert_eq!(found.metric(three), None);
    }
    assert!(found.skip_distances().iter().all(|d| *d != 1));
    assert_eq!(found.metric(Metric::SfsSame(2)), None);
    // Sin rachas, todo como sin la opción.
    let found = evaluate(&small(), "Ab", &caps());
    assert_eq!(found.activations().unwrap().count(), Some(3));
    assert_eq!(exact(found.keys_per_grapheme()), (3, 2));
    assert_eq!(metric(&found, Metric::OneHand), (0, 1));
}

/// Una mayúscula suelta necesita Shift; en racha, no.
#[test]
fn without_a_shift_key_only_the_runs_of_capitals_are_written() {
    let built = board(&[
        ("C00", Lp, Legend::Function(Function::Caps)),
        ("C01", Li, text("a")),
    ]);
    let found = evaluate(&built, "AA A", &caps());
    assert_eq!(found.graphemes().unwrap().count(), Some(2));
    assert_eq!(found.missing().unwrap()["A"].count(), Some(1));
    assert_eq!(found.missing().unwrap()[" "].count(), Some(1));
    assert_eq!(found.unique(), Some((1, 2)));
    assert_eq!(found.activations().unwrap().count(), Some(4));
}

#[test]
fn what_cannot_be_split_without_its_family_is_not_available() {
    use Family::{Bigrams, Trigrams, Unigrams};
    for (families, known) in [
        (&[Unigrams][..], false),
        (&[Unigrams, Bigrams], false),
        (&[Unigrams, Bigrams, Trigrams], true),
    ] {
        let counts = counts_of(&["AB"], families);
        let found = analyze(&small(), &Frequencies::from_counts(&counts), &caps()).unwrap();
        assert_eq!(found.activations().is_some(), known);
        assert_eq!(found.key("C00").is_some(), known);
        assert_eq!(found.metric(Metric::Sfb).is_some(), known);
        assert_eq!(found.graphemes().is_some(), known);
    }
    // Sin mayúsculas que escribir con Bloq Mayús, basta con lo de siempre.
    let counts = counts_of(&["ab"], &[Unigrams]);
    let found = analyze(&small(), &Frequencies::from_counts(&counts), &caps()).unwrap();
    assert_eq!(found.activations().unwrap().count(), Some(2));
}

#[test]
fn caps_lock_needs_a_key_with_a_finger() {
    let counts = counts_of(&["AB"], &[Family::Unigrams]);
    let mut built = small();
    built.assign("C00", None).unwrap();
    let found = analyze(&built, &Frequencies::from_counts(&counts), &caps());
    assert_eq!(found.unwrap_err(), AnalysisError::NoCapsKey);
}
