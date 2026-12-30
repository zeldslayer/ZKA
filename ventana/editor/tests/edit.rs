//! Cambiar el teclado, deshacer y rehacer.

mod common;

use common::{iso, key, session};
use zka_editor::{Edit, Finger, LegendKind, Level, LoadScope, ProblemKind, Session};

fn swap(one: &str, other: &str, only: Option<Level>) -> Edit {
    Edit::Swap {
        one: one.to_owned(),
        other: other.to_owned(),
        layer: None,
        only,
    }
}

fn text(key: &str, level: Level, text: &str) -> Edit {
    Edit::SetText {
        key: key.to_owned(),
        layer: None,
        level,
        text: text.to_owned(),
    }
}

#[test]
fn a_swap_can_be_undone_and_redone() {
    let (mut session, _home) = session("deshacer");
    session.open(iso()).unwrap();
    let before = session.view(None, Level::Plain, LoadScope::All);
    session.edit(swap("C01", "D01", None)).unwrap();
    let after = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(
        (
            key(&after, "C01").label.as_str(),
            key(&after, "D01").label.as_str()
        ),
        ("q", "a")
    );
    assert!(after.dirty && after.can_undo && !after.can_redo);

    assert!(session.undo());
    let undone = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(undone.keys, before.keys);
    // Deshacer hasta lo abierto deja de marcarse como cambiado.
    assert!(!undone.dirty && !undone.can_undo && undone.can_redo);
    assert!(!session.undo());

    assert!(session.redo());
    assert_eq!(
        session.view(None, Level::Plain, LoadScope::All).keys,
        after.keys
    );
    assert!(!session.redo());
}

#[test]
fn only_the_level_in_view_is_swapped_when_asked() {
    let (mut session, _home) = session("nivel");
    session.open(iso()).unwrap();
    session
        .edit(swap("E01", "E02", Some(Level::Shift)))
        .unwrap();
    let shift = session.view(None, Level::Shift, LoadScope::All);
    assert_eq!(
        (
            key(&shift, "E01").label.as_str(),
            key(&shift, "E02").label.as_str()
        ),
        ("\"", "!")
    );
    let plain = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(
        (
            key(&plain, "E01").label.as_str(),
            key(&plain, "E02").label.as_str()
        ),
        ("1", "2")
    );
}

#[test]
fn a_change_the_model_rejects_leaves_no_trace_and_says_why() {
    let (mut session, _home) = session("rechazo");
    session.open(iso()).unwrap();
    let before = session.view(None, Level::Plain, LoadScope::All);
    // `zka keyboard set f.json C01 ab`: «zka: una tecla escribe un solo
    // carácter, sin controles: C01».
    let problem = session.edit(text("C01", Level::Plain, "ab")).unwrap_err();
    assert_eq!(problem.kind, ProblemKind::Refused);
    assert_eq!(
        problem.message,
        "una tecla escribe un solo carácter, sin controles: C01"
    );
    // `zka keyboard swap f.json C01 Z99` de una tecla que no hay.
    let problem = session.edit(swap("C01", "Z99", None)).unwrap_err();
    assert_eq!(problem.message, "no hay ninguna tecla: Z99");
    let missing = Edit::Swap {
        one: "C01".into(),
        other: "C02".into(),
        layer: Some("nada".into()),
        only: None,
    };
    let problem = session.edit(missing).unwrap_err();
    assert_eq!(problem.message, "no hay ninguna capa: nada");
    assert_eq!(session.view(None, Level::Plain, LoadScope::All), before);
}

#[test]
fn a_change_that_changes_nothing_is_not_history() {
    let (mut session, _home) = session("nada");
    session.open(iso()).unwrap();
    session.edit(text("C01", Level::Plain, "a")).unwrap();
    session.edit(swap("C01", "C01", None)).unwrap();
    assert!(!session.view(None, Level::Plain, LoadScope::All).can_undo);
}

#[test]
fn levels_fingers_functions_and_layers_are_edited() {
    let (mut session, _home) = session("editar");
    session.open(iso()).unwrap();
    // NFC, como hace `zka keyboard set`: «á» descompuesta.
    session.edit(text("C01", Level::AltGr, "a\u{301}")).unwrap();
    assert_eq!(
        key(&session.view(None, Level::AltGr, LoadScope::All), "C01").label,
        "á"
    );

    // Vaciar un nivel Shift que tenía mayúscula implícita lo anula.
    let clear = Edit::Clear {
        key: "C01".into(),
        layer: None,
        level: Level::Shift,
    };
    session.edit(clear).unwrap();
    assert_eq!(
        key(&session.view(None, Level::Shift, LoadScope::All), "C01").kind,
        LegendKind::Empty
    );

    let dead = Edit::SetDead {
        key: "C10".into(),
        layer: None,
        level: Level::Plain,
        mark: "^".into(),
    };
    session.edit(dead).unwrap();
    assert_eq!(
        key(&session.view(None, Level::Plain, LoadScope::All), "C10").kind,
        LegendKind::Dead
    );

    let label = Edit::SetLabel {
        key: "A00".into(),
        layer: None,
        level: Level::Plain,
        label: "Fn".into(),
    };
    session.edit(label).unwrap();
    assert_eq!(
        key(&session.view(None, Level::Plain, LoadScope::All), "A00").label,
        "Fn"
    );

    let layer = Edit::SetFunction {
        key: "A00".into(),
        layer: None,
        level: Level::Plain,
        function: zka_editor::Function::Layer("nav".into()),
    };
    session.edit(layer).unwrap();
    session
        .edit(Edit::SetText {
            key: "C01".into(),
            layer: Some("nav".into()),
            level: Level::Plain,
            text: "1".into(),
        })
        .unwrap();
    let nav = session.view(Some("nav"), Level::Plain, LoadScope::All);
    assert_eq!(nav.layers, ["nav"]);
    assert_eq!(key(&nav, "C01").label, "1");
    assert_eq!(key(&nav, "A00").label, "nav");

    let finger = |finger, rest, shared| Edit::SetFinger {
        key: "A03".into(),
        finger,
        rest,
        shared,
    };
    session
        .edit(finger(Some(zka_editor::Finger::Lt), true, false))
        .unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(key(&view, "A03").finger.as_ref().unwrap().code, "LT");
    let problem = session
        .edit(finger(Some(zka_editor::Finger::Li), false, true))
        .unwrap_err();
    assert_eq!(problem.kind, ProblemKind::Refused);
    session.edit(finger(None, false, false)).unwrap();
    assert!(
        key(&session.view(None, Level::Plain, LoadScope::All), "A03")
            .finger
            .is_none()
    );
}

/// U13-D: la casilla «La comparten los dos pulgares» se puede quitar.
#[test]
fn a_shared_key_can_stop_being_shared() {
    let (mut session, _folder) = session("compartida");
    session.open(iso()).unwrap();
    let shared = |session: &Session| {
        let detail = session.key("A03", None).unwrap();
        let mut rests = detail.rests.clone();
        rests.sort();
        (detail.shared_thumb, rests)
    };
    let give = |shared| Edit::SetFinger {
        key: "A03".into(),
        finger: Some(Finger::Rt),
        rest: false,
        shared,
    };
    assert_eq!(shared(&session), (true, vec!["LT", "RT"]));
    // Deja de compartirse: el otro pulgar ya no puede reposar ahí.
    session.edit(give(false)).unwrap();
    assert_eq!(shared(&session), (false, vec!["RT"]));
    assert!(session.undo());
    assert_eq!(shared(&session), (true, vec!["LT", "RT"]));
    session.edit(give(false)).unwrap();
    session.edit(give(true)).unwrap();
    assert_eq!(shared(&session), (true, vec!["LT", "RT"]));
    // Si el otro pulgar ya reposa en otra tecla, se queda en ella.
    session.edit(give(false)).unwrap();
    session
        .edit(Edit::SetFinger {
            key: "A02".into(),
            finger: Some(Finger::Lt),
            rest: true,
            shared: false,
        })
        .unwrap();
    session.edit(give(true)).unwrap();
    assert_eq!(shared(&session), (true, vec!["RT"]));
}

/// Probado por el propietario en U13-D: con Alt, la barra y AltGr, los dos
/// pulgares pueden volver a reposar en la barra, cada uno por su lado. Desde
/// U14-A un reposo solo se mueve (Q173).
#[test]
fn each_thumb_rest_moves_on_its_own() {
    let (mut session, _folder) = session("pulgares");
    session.open(iso()).unwrap();
    let rests = |session: &Session, key: &str| session.key(key, None).unwrap().rests;
    let set = |key: &str, finger| Edit::SetRest {
        key: key.into(),
        finger,
    };
    let (alt, bar, altgr) = ("A02", "A03", "A04");
    assert_eq!(rests(&session, bar), ["LT", "RT"]);
    session.edit(set(alt, Finger::Lt)).unwrap();
    session.edit(set(altgr, Finger::Rt)).unwrap();
    assert!(rests(&session, bar).is_empty());
    assert_eq!(rests(&session, alt), ["LT"]);
    assert_eq!(rests(&session, altgr), ["RT"]);
    // La barra la pulsa el derecho; el izquierdo vuelve sin tocar eso.
    session.edit(set(bar, Finger::Lt)).unwrap();
    assert_eq!(rests(&session, bar), ["LT"]);
    assert!(rests(&session, alt).is_empty());
    session.edit(set(bar, Finger::Rt)).unwrap();
    assert_eq!(rests(&session, bar), ["LT", "RT"]);
    assert_eq!(session.key(bar, None).unwrap().finger.unwrap().code, "RT");
    // Marcar donde ya reposa no cambia nada.
    session.edit(set(bar, Finger::Lt)).unwrap();
    assert_eq!(rests(&session, bar), ["LT", "RT"]);
    // Y solo donde ese dedo pulsa.
    let refused = session.edit(set(altgr, Finger::Lt)).unwrap_err();
    assert_eq!(refused.kind, ProblemKind::Refused);
    assert_eq!(rests(&session, bar), ["LT", "RT"]);
    session.edit(set(alt, Finger::Lt)).unwrap();
    let written: Edit =
        serde_json::from_str(r#"{"set_rest":{"key":"A03","finger":"LT"}}"#).unwrap();
    session.edit(written).unwrap();
    assert_eq!(rests(&session, bar), ["LT", "RT"]);
    let removing = r#"{"set_rest":{"key":"A03","finger":"LT","rest":false}}"#;
    assert!(serde_json::from_str::<Edit>(removing).is_err());
}
