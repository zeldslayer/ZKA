//! U13-C, revisión 7: la búsqueda.

use zka_core::keyboard::search;

fn found(text: &str) -> Vec<&'static str> {
    search(text).iter().map(|entry| entry.name).collect()
}

const WITHOUT_NUMPAD: [&str; 4] = ["60", "65", "75", "tkl"];
const QWERTY: [&str; 9] = [
    "spanish",
    "latam",
    "us",
    "us-intl",
    "uk",
    "italian",
    "portuguese",
    "brazilian",
    "japanese",
];

#[test]
fn the_numeric_pad_is_found_with_and_without() {
    for written in [
        "con numérico",
        "CON NUMERICO",
        "teclado numérico",
        "con teclado numérico",
    ] {
        assert_eq!(found(written), ["100"], "{written}");
    }
    assert_eq!(found("sin numérico"), WITHOUT_NUMPAD);
}

#[test]
fn every_qwerty_and_every_size_with_arrows_or_function_keys_is_found() {
    assert_eq!(found("qwerty"), QWERTY);
    for written in ["flechas", "con flechas"] {
        assert_eq!(found(written), ["65", "75", "tkl", "100"], "{written}");
    }
    for written in ["funciones", "con funciones"] {
        assert_eq!(found(written), ["75", "tkl", "100"], "{written}");
    }
}

#[test]
fn the_name_of_a_group_finds_its_options() {
    assert_eq!(found("clásicos"), ["ansi", "iso", "abnt2", "jis"]);
    assert_eq!(found("partidos"), ["corne", "sofle", "ferris", "ergodox"]);
    assert_eq!(found("cuadrícula"), ["ortho4x12"]);
    assert_eq!(found("tamaños"), ["60", "65", "75", "tkl", "100"]);
    assert_eq!(found("idiomas").len(), 11);
    assert_eq!(found("alternativas").len(), 21);
    assert_eq!(found("con pulgar"), ["maltron", "maltron-es"]);
    assert_eq!(found("sin letras"), ["none"]);
}
