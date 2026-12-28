//! U11-B: lo que no se puede analizar.

mod u11_eval_common;
use u11_eval_common::{all_families, board, counts_of, text};
use zka_core::evaluation::{analyze, Analysis, AnalysisError, Frequencies, Options};
use zka_core::keyboard::Finger::Lp;
use zka_core::keyboard::Keyboard;

fn tried(board: &Keyboard, options: &Options) -> Result<Analysis, AnalysisError> {
    let counts = counts_of(&["ab"], &all_families());
    analyze(board, &Frequencies::from_counts(&counts), options)
}

#[test]
fn a_keyboard_that_cannot_type_for_lack_of_fingers_is_an_error() {
    let mut built = board(&[("C01", Lp, text("a")), ("C02", Lp, text("b"))]);
    built.assign("C01", None).unwrap();
    // Con una tecla que sí escribe, lo demás es cobertura.
    assert!(tried(&built, &Options::default()).is_ok());
    built.assign("C02", None).unwrap();
    let found = tried(&built, &Options::default());
    assert_eq!(found.unwrap_err(), AnalysisError::NoFingers);
    // Sin letras no es falta de dedos.
    let mut empty = board(&[("C01", Lp, text("a"))]);
    empty.set_legend("C01", None).unwrap();
    empty.assign("C01", None).unwrap();
    assert!(tried(&empty, &Options::default()).is_ok());
}

#[test]
fn a_chosen_key_must_be_one_of_the_keyboard() {
    let built = board(&[("C01", Lp, text("a"))]);
    let options = Options {
        chosen: [("a".to_owned(), "Z99".to_owned())].into(),
        ..Options::default()
    };
    let found = tried(&built, &options).unwrap_err();
    assert_eq!(found, AnalysisError::UnknownKey("Z99".to_owned()));
    assert_eq!(found.to_string(), "no hay ninguna tecla Z99");
}
