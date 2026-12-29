//! Las listas que la ventana ofrece sin tener nada abierto.

mod common;

use zka_editor::{fingers, presets};

/// Los de fábrica, en el orden de `docs/USO.md`.
#[test]
fn the_presets_are_offered_with_their_names() {
    let offered: Vec<(&str, &str)> = presets()
        .iter()
        .map(|preset| (preset.preset, preset.name))
        .collect();
    assert_eq!(
        offered,
        [
            ("ansi", "ANSI"),
            ("iso", "ISO"),
            ("abnt2", "ABNT2"),
            ("jis", "JIS"),
            ("corne", "Corne"),
            ("sofle", "Sofle"),
            ("ferris", "Ferris"),
            ("ergodox", "ErgoDox"),
            ("ortho4x12", "Cuadrícula 4 × 12"),
        ]
    );
}

#[test]
fn the_ten_fingers_are_offered_from_left_to_right() {
    let offered: Vec<String> = fingers().into_iter().map(|finger| finger.name).collect();
    assert_eq!(
        offered,
        [
            "Meñique izquierdo (LP)",
            "Anular izquierdo (LR)",
            "Corazón izquierdo (LM)",
            "Índice izquierdo (LI)",
            "Pulgar izquierdo (LT)",
            "Pulgar derecho (RT)",
            "Índice derecho (RI)",
            "Corazón derecho (RM)",
            "Anular derecho (RR)",
            "Meñique derecho (RP)",
        ]
    );
}
