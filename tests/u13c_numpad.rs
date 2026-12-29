//! U13-C (Q140): el teclado numérico solo cuenta si se pide.

use zka_core::evaluation::{analyze, AnalysisError, Frequencies, Options, ShiftHand};
use zka_core::keyboard::{
    Finger, Function, Keyboard, Legend, Letters, Level, Preset, Recipe, Size, Slot,
};

mod u11_eval_common;
use u11_eval_common::{all_families, counts_of, evaluate};

fn full() -> Keyboard {
    let recipe = Recipe {
        size: Size::Full,
        letters: Letters::Spanish,
        ..Recipe::of(Preset::Iso)
    };
    recipe.build().unwrap().0
}

fn numpad() -> Options {
    Options {
        numpad: true,
        ..Options::default()
    }
}

#[test]
fn by_default_no_numeric_pad_key_is_used_even_when_it_is_shorter() {
    let found = evaluate(&full(), "1*\n", &Options::default());
    assert_eq!(found.route("1").unwrap(), ["E01"]);
    assert_eq!(found.route("*").unwrap(), ["B99", "D12"]);
    assert_eq!(found.route("\n").unwrap(), ["C13"]);
}

#[test]
fn by_default_what_only_the_numeric_pad_writes_is_missing() {
    let mut board = full();
    board
        .set_legend("NUM1", Some(Legend::Text("№".to_owned())))
        .unwrap();
    let found = evaluate(&board, "№", &Options::default());
    assert!(found.route("№").is_none());
    assert!(found.missing().unwrap().contains_key("№"));
    assert_eq!(
        evaluate(&board, "№", &numpad()).route("№").unwrap(),
        ["NUM1"]
    );
}

#[test]
fn when_asked_the_digits_are_typed_with_the_numeric_pad() {
    let found = evaluate(&full(), "0123456789", &numpad());
    for digit in 0..10 {
        let digit = digit.to_string();
        assert_eq!(found.route(&digit).unwrap(), [format!("NUM{digit}")]);
    }
}

#[test]
fn signs_the_decimal_and_enter_stay_in_the_main_block() {
    let found = evaluate(&full(), "/*-+.,\na", &numpad());
    let without = evaluate(&full(), "/*-+.,\na", &Options::default());
    for grapheme in ["/", "*", "-", "+", ".", ",", "\n", "a"] {
        assert_eq!(found.route(grapheme), without.route(grapheme), "{grapheme}");
    }
    assert_eq!(found.route("*").unwrap(), ["B99", "D12"]);
    assert_eq!(found.route("\n").unwrap(), ["C13"]);
}

#[test]
fn a_sign_that_only_the_numeric_pad_writes_uses_it() {
    let mut board = full();
    board
        .set_legend("NUMDIV", Some(Legend::Text("÷".to_owned())))
        .unwrap();
    let found = evaluate(&board, "÷", &numpad());
    assert_eq!(found.route("÷").unwrap(), ["NUMDIV"]);
}

#[test]
fn a_chosen_key_prevails_over_the_numeric_pad() {
    let mut options = numpad();
    options.chosen.insert("1".to_owned(), "E01".to_owned());
    assert_eq!(
        evaluate(&full(), "1", &options).route("1").unwrap(),
        ["E01"]
    );
}

#[test]
fn a_numeric_pad_key_without_finger_leaves_the_main_block() {
    let mut board = full();
    board.assign("NUM1", None::<Finger>).unwrap();
    let found = evaluate(&board, "1", &numpad());
    assert_eq!(found.route("1").unwrap(), ["E01"]);
}

#[test]
fn choosing_a_numeric_pad_key_without_asking_for_the_pad_is_an_error() {
    let mut options = Options::default();
    options.chosen.insert("1".to_owned(), "NUM1".to_owned());
    let counts = counts_of(&["1"], &all_families());
    let error = analyze(&full(), &Frequencies::from_counts(&counts), &options).unwrap_err();
    assert_eq!(error, AnalysisError::NumpadKey("NUM1".to_owned()));
}

/// Encargo U13-C, revisión 6: apagado, el numérico no existe.
#[test]
fn without_asking_a_numeric_pad_key_without_finger_changes_nothing() {
    let mut board = full();
    // Sin nada más que escribir ni que se quede sin dedo.
    for key in board.keys().to_vec() {
        for (slot, _) in board.clone().slots(&key.id) {
            board.set_slot(&key.id, slot, None).unwrap();
        }
    }
    board
        .set_legend("NUM1", Some(Legend::Text("1".to_owned())))
        .unwrap();
    board.assign("NUM1", None::<Finger>).unwrap();
    let counts = counts_of(&["1"], &all_families());
    let found = analyze(
        &board,
        &Frequencies::from_counts(&counts),
        &Options::default(),
    );
    assert!(found.expect("se analiza").route("1").is_none());
}

/// Encargo U13-C, revisión 6: en uso, del numérico solo lo que escribe; ni sus
/// modificadores ni sus capas.
#[test]
fn the_modifiers_and_layers_of_the_numeric_pad_are_not_used() {
    let mut board = full();
    for (id, function) in [
        ("NUMLCK", Function::Shift),
        ("NUMADD", Function::AltGr),
        ("NUMDIV", Function::Layer("extra".to_owned())),
    ] {
        board.set_legend(id, None).unwrap();
        board
            .set_legend(id, Some(Legend::Function(function)))
            .unwrap();
    }
    let layer = Slot::on("extra", Level::Plain);
    // En el bloque principal y en el numérico.
    for (id, text) in [("D01", "→"), ("NUM7", "←")] {
        let text = Legend::Text(text.to_owned());
        board.set_slot(id, layer, Some(text)).unwrap();
    }
    for shift in [ShiftHand::Opposite, ShiftHand::Left, ShiftHand::Right] {
        let options = Options { shift, ..numpad() };
        let written = "APQ@€→←";
        let found = evaluate(&board, written, &options);
        let without = evaluate(
            &board,
            written,
            &Options {
                shift,
                ..Options::default()
            },
        );
        for grapheme in ["A", "P", "Q", "@", "€", "→", "←"] {
            assert_eq!(found.route(grapheme), without.route(grapheme), "{grapheme}");
        }
        assert!(found.route("→").is_none());
    }
    // La capa que solo activa el numérico tampoco vale para una tecla suya.
    let mut held = full();
    held.set_legend("B99", None).unwrap();
    held.set_legend(
        "B99",
        Some(Legend::Function(Function::Layer("extra".to_owned()))),
    )
    .unwrap();
    held.set_slot("NUM7", layer, Some(Legend::Text("←".to_owned())))
        .unwrap();
    assert!(evaluate(&held, "←", &numpad()).route("←").is_none());
}
