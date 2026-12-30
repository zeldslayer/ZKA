//! Los caracteres que están en más de un sitio (Q127).

mod common;

use common::{iso, key, preset, session};
use zka_core::keyboard::Preset;
use zka_editor::{Edit, Level, LoadScope};

fn text(key: &str, level: Level, text: &str) -> Edit {
    Edit::SetText {
        key: key.to_owned(),
        layer: None,
        level,
        text: text.to_owned(),
    }
}

#[test]
fn a_repeated_character_is_said_with_its_keys_and_marked_on_them() {
    let (mut session, _home) = session("repetido");
    session.open(iso()).unwrap();
    assert!(session
        .view(None, Level::Plain, LoadScope::All)
        .repeated
        .is_empty());
    session.edit(text("C10", Level::Plain, "a")).unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    let [repeat] = &view.repeated[..] else {
        panic!("{:?}", view.repeated);
    };
    assert_eq!(repeat.grapheme, "a");
    // Sin análisis no se afirma cuál se usa.
    assert_eq!(repeat.sentence, "«a» está en 2 teclas: C01 y C10.");
    assert_eq!(repeat.in_use, None);
    assert!(repeat.new);
    for id in ["C01", "C10"] {
        let marked = key(&view, id).repeated.as_ref().unwrap();
        assert_eq!((marked.places, marked.in_use, marked.new), (2, None, true));
    }
    assert!(key(&view, "C02").repeated.is_none());
    session.undo();
    assert!(session
        .view(None, Level::Plain, LoadScope::All)
        .repeated
        .is_empty());
}

/// La «A» implícita de C01 no cuenta; la puesta a mano, sí, también dos veces
/// en la misma tecla.
#[test]
fn only_what_was_put_counts_at_any_level() {
    let (mut session, _home) = session("niveles-repetidos");
    session.open(iso()).unwrap();
    session.edit(text("C10", Level::AltGr, "A")).unwrap();
    assert!(session
        .view(None, Level::Plain, LoadScope::All)
        .repeated
        .is_empty());
    session.edit(text("D01", Level::Shift, "q")).unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(view.repeated[0].sentence, "«q» está 2 veces en D01.");
    session.edit(text("D02", Level::AltGr, "q")).unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(
        view.repeated[0].sentence,
        "«q» está en 2 teclas: D01, D01 (Shift) y D02 (AltGr)."
    );
}

/// Los repetidos de fábrica: ninguno en ansi, iso, jis y ferris; 2 en corne y
/// ortho4x12; 26 en sofle y ergodox (contados en los JSON de `zka keyboard new`).
#[test]
fn what_a_preset_already_repeats_is_not_news() {
    let expected = [
        (Preset::Ansi, 0),
        (Preset::Iso, 0),
        (Preset::Jis, 0),
        (Preset::Corne, 2),
        (Preset::Sofle, 26),
        (Preset::Ferris, 0),
        (Preset::Ergodox, 26),
        (Preset::Ortho4x12, 2),
    ];
    for (which, repeated) in expected {
        let (mut session, _home) = session("fabrica");
        session.open(preset(which)).unwrap();
        let view = session.view(None, Level::Plain, LoadScope::All);
        assert_eq!(view.repeated.len(), repeated, "{}", which.name());
        assert!(view.repeated.iter().all(|repeat| !repeat.new));
    }
}

/// Mover un repetido de sitio no lo hace nuevo; añadirle un sitio, sí.
#[test]
fn a_preset_repeat_becomes_news_only_when_it_grows() {
    let (mut session, _home) = session("crece");
    session.open(preset(Preset::Corne)).unwrap();
    let swap = Edit::Swap {
        one: "B10".into(),
        other: "C01".into(),
        layer: None,
        only: None,
    };
    session.edit(swap).unwrap();
    let new = |session: &zka_editor::Session| {
        let view = session.view(None, Level::Plain, LoadScope::All);
        let new = view.repeated.iter().filter(|repeat| repeat.new);
        new.map(|repeat| repeat.grapheme.clone())
            .collect::<Vec<_>>()
    };
    assert!(new(&session).is_empty());
    session.edit(text("C02", Level::Plain, "-")).unwrap();
    assert_eq!(new(&session), ["-"]);
}

/// La señal fuerte compara con el de fábrica de la misma forma, no con lo
/// guardado: no se apaga al guardar ni al reabrir.
#[test]
fn a_repeat_stays_news_after_saving_and_reopening() {
    let (mut session, _home) = session("sigue-nuevo");
    let folder = common::Folder::new("sigue-nuevo-destino");
    let path = folder.join("mio.json");
    session.open(iso()).unwrap();
    session.edit(text("C10", Level::Plain, "a")).unwrap();
    session.save_as(path.clone(), false).unwrap();
    assert!(session.view(None, Level::Plain, LoadScope::All).repeated[0].new);
    session
        .open(zka_editor::Origin::File(path.clone()))
        .unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert!(view.repeated[0].new);
    assert!(key(&view, "C10").repeated.as_ref().unwrap().new);
}

/// Sin una forma de fábrica que mirar, todo repetido es nuevo. Un corne con una
/// tecla movida ya no es un corne: sus 2 de fábrica cuentan.
#[test]
fn without_a_known_factory_shape_every_repeat_is_news() {
    let (mut session, _home) = session("forma-propia");
    let folder = common::Folder::new("forma-propia-destino");
    let path = folder.join("mio.json");
    session.open(preset(Preset::Corne)).unwrap();
    session.save_as(path.clone(), false).unwrap();
    let written = std::fs::read_to_string(&path).unwrap();
    let mut file: serde_json::Value = serde_json::from_str(&written).unwrap();
    let x = &mut file["geometry"]["keys"][0]["x"];
    *x = serde_json::json!(x.as_f64().unwrap() + 0.25);
    std::fs::write(&path, file.to_string()).unwrap();
    session.open(zka_editor::Origin::File(path)).unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(view.repeated.len(), 2);
    assert!(view.repeated.iter().all(|repeat| repeat.new));
}
