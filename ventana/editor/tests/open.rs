//! Abrir un teclado y verlo.

mod common;

use common::{iso, key, session};
use zka_editor::{LegendKind, Level, LoadScope};

/// `zka keyboard new f.json --preset iso && zka keyboard show f.json`.
#[test]
fn a_preset_is_shown_with_its_letters_fingers_and_shape() {
    let (mut session, _home) = session("abrir");
    let notices = session.open(iso()).unwrap();
    assert!(notices.is_empty());
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(view.name, "iso");
    assert!(view.layers.is_empty());
    assert!(!view.dirty && !view.can_undo && !view.can_redo);
    let a = key(&view, "C01");
    assert_eq!((a.label.as_str(), a.kind), ("a", LegendKind::Text));
    assert_eq!(a.finger.as_ref().unwrap().code, "LP");
    assert_eq!(a.finger.as_ref().unwrap().name, "Meñique izquierdo (LP)");
    assert_eq!(key(&view, "A03").label, "␠");
    let shift = key(&view, "B99");
    assert_eq!(
        (shift.label.as_str(), shift.kind),
        ("Shift", LegendKind::Function)
    );
    let dead = key(&view, "C11");
    assert_eq!((dead.label.as_str(), dead.kind), ("´", LegendKind::Dead));
    // El Enter de ISO ocupa dos filas: tiene segundo rectángulo.
    assert!(key(&view, "C13").extra.is_some());

    let shifted = session.view(None, Level::Shift, LoadScope::All);
    assert_eq!(key(&shifted, "C01").label, "A");
    assert!(key(&shifted, "C01").implicit);
    // La tecla que se mantiene sigue rotulada en cualquier nivel.
    assert_eq!(key(&shifted, "B99").label, "Shift");
}
