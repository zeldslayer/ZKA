//! Exportar a KLE y a imagen.

mod common;

use std::fs;

use common::{iso, preset, session, Folder};
use zka_core::keyboard::Preset;
use zka_editor::{Edit, Export, Level, LoadScope, ProblemKind};

#[test]
fn kle_says_what_it_loses_and_can_be_opened_again() {
    let (mut session, _home) = session("exportar");
    let folder = Folder::new("exportar-destino");
    session.open(preset(Preset::Corne)).unwrap();
    let path = folder.join("corne.json");
    let kle = Export::Kle { layer: None };
    // Los avisos de `zka keyboard export f.json corne.json` sobre un corne.
    let notices = session.export(path.clone(), kle.clone(), false).unwrap();
    assert_eq!(
        notices,
        [
            "KLE no guarda los dedos, los reposos ni el pulgar compartido",
            "las capas no caben en KLE: signos",
            "KLE no conserva las teclas muertas, que vuelven como letras: D11 C11",
            "KLE no conserva qué tecla activa cada capa; vuelve como rótulo en: LT3",
        ]
    );
    let problem = session.export(path.clone(), kle, false).unwrap_err();
    assert_eq!(problem.kind, ProblemKind::Exists);
    session.open(zka_editor::Origin::File(path)).unwrap();
    assert_eq!(
        session.view(None, Level::Plain, LoadScope::All).keys.len(),
        42
    );
}

#[test]
fn the_image_is_the_one_the_window_can_paint_and_png_is_written_as_given() {
    let (mut session, _home) = session("imagen");
    let folder = Folder::new("imagen-destino");
    session.open(iso()).unwrap();
    let svg = session.svg(None, true).unwrap();
    assert!(svg.starts_with("<svg") || svg.starts_with("<?xml"));
    let path = folder.join("iso.svg");
    let export = Export::Svg {
        layer: None,
        fingers: true,
    };
    session.export(path.clone(), export, false).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), svg);
    let png = folder.join("iso.png");
    session
        .export(png.clone(), Export::Png(vec![1, 2, 3]), false)
        .unwrap();
    assert_eq!(fs::read(png).unwrap(), [1, 2, 3]);
}

#[test]
fn an_export_never_replaces_the_keyboard_itself_and_needs_a_layer_that_exists() {
    let (mut session, _home) = session("propio");
    let folder = Folder::new("propio-destino");
    let path = folder.join("mio.json");
    session.open(iso()).unwrap();
    session.save_as(path.clone(), false).unwrap();
    let before = fs::read(&path).unwrap();
    let problem = session
        .export(path.clone(), Export::Kle { layer: None }, true)
        .unwrap_err();
    assert_eq!(problem.kind, ProblemKind::Refused);
    assert_eq!(fs::read(&path).unwrap(), before);
    let missing = Export::Kle {
        layer: Some("nada".into()),
    };
    let problem = session
        .export(folder.join("a.json"), missing, false)
        .unwrap_err();
    assert_eq!(problem.message, "no hay ninguna capa: nada");
    let edit = Edit::Clear {
        key: "C01".into(),
        layer: None,
        level: Level::Plain,
    };
    session.edit(edit).unwrap();
    assert!(session.view(None, Level::Plain, LoadScope::All).dirty);
}
