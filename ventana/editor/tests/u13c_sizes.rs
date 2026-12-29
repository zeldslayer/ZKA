//! U13-C: los tamaños nuevos en la sesión.

mod common;

use common::session;
use zka_editor::{Level, Origin};

fn origin(preset: &str, size: &str) -> Origin {
    let written = serde_json::json!({ "preset": { "preset": preset, "size": size } });
    serde_json::from_value(written).unwrap()
}

/// Encargo U13-C, A: teclas esperadas de cada forma y tamaño.
#[test]
fn a_keyboard_is_opened_in_the_size_asked_for() {
    let (mut session, _home) = session("u13c-tamano");
    for (preset, size, keys) in [
        ("iso", "65", 69),
        ("ansi", "75", 84),
        ("abnt2", "tkl", 89),
        ("iso", "100", 105),
    ] {
        session.open(origin(preset, size)).unwrap();
        let view = session.view(None, Level::Plain);
        assert_eq!(view.keys.len(), keys, "{preset} {size}");
    }
}

#[test]
fn a_size_the_shape_has_not_is_refused_with_words() {
    let (mut session, _home) = session("u13c-sin-tamano");
    let problem = session.open(origin("corne", "tkl")).unwrap_err();
    assert!(problem.message.contains("corne"), "{}", problem.message);
}

#[test]
fn the_numeric_pad_does_not_make_repeated_letters() {
    let (mut session, _home) = session("u13c-numerico");
    session.open(origin("iso", "100")).unwrap();
    let view = session.view(None, Level::Plain);
    assert!(view.repeated.is_empty(), "{:?}", view.repeated);
    assert!(view.keys.iter().all(|key| key.repeated.is_none()));
}

/// El ABNT2 de fábrica repite letras; en otro tamaño sigue siendo de fábrica.
#[test]
fn the_bigger_sizes_are_recognised_as_factory_keyboards() {
    let (mut session, _home) = session("u13c-fabrica");
    session.open(origin("abnt2", "60")).unwrap();
    let small: Vec<String> = session
        .view(None, Level::Plain)
        .repeated
        .into_iter()
        .map(|repeat| repeat.grapheme)
        .collect();
    assert!(!small.is_empty());
    for size in ["tkl", "100"] {
        session.open(origin("abnt2", size)).unwrap();
        let view = session.view(None, Level::Plain);
        let found: Vec<&str> = view.repeated.iter().map(|r| r.grapheme.as_str()).collect();
        assert_eq!(found, small, "{size}");
        assert!(view.repeated.iter().all(|repeat| !repeat.new), "{size}");
    }
}
