//! Abrir y guardar archivos.

mod common;

use std::fs;

use common::{iso, key, preset, session, Folder};
use zka_core::keyboard::Preset;
use zka_editor::{Edit, Level, LoadScope, Origin, ProblemKind, Session};

fn swap(session: &mut Session, one: &str, other: &str) {
    let edit = Edit::Swap {
        one: one.to_owned(),
        other: other.to_owned(),
        layer: None,
        only: None,
    };
    session.edit(edit).unwrap();
}

fn letters(session: &Session) -> Vec<String> {
    let view = session.view(None, Level::Plain, LoadScope::All);
    view.keys.into_iter().map(|key| key.label).collect()
}

#[test]
fn saving_and_opening_again_gives_the_same_keyboard() {
    let (mut session, _home) = session("guardar");
    let folder = Folder::new("guardar-destino");
    let path = folder.join("mio.json");
    session.open(iso()).unwrap();
    assert_eq!(
        session.save(false).unwrap_err().kind,
        ProblemKind::NeedsPath
    );
    swap(&mut session, "C01", "D01");
    session.save_as(path.clone(), false).unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert!(!view.dirty);
    assert_eq!(view.path.as_deref(), path.to_str());

    swap(&mut session, "C02", "D02");
    session.save(false).unwrap();
    // Deshacer tras guardar vuelve a marcarlo como cambiado.
    session.undo();
    assert!(session.view(None, Level::Plain, LoadScope::All).dirty);
    session.redo();
    assert!(!session.view(None, Level::Plain, LoadScope::All).dirty);
    let written = letters(&session);
    session.open(Origin::File(path)).unwrap();
    assert_eq!(letters(&session), written);
    assert!(!session.view(None, Level::Plain, LoadScope::All).dirty);
    // Nada a medio hacer junto al archivo.
    assert_eq!(folder.files(), ["mio.json"]);
}

#[test]
fn an_existing_file_is_only_replaced_when_asked() {
    let (mut session, _home) = session("pisar");
    let folder = Folder::new("pisar-destino");
    let path = folder.join("otro.json");
    fs::write(&path, "de otro").unwrap();
    session.open(iso()).unwrap();
    let problem = session.save_as(path.clone(), false).unwrap_err();
    assert_eq!(problem.kind, ProblemKind::Exists);
    assert_eq!(fs::read_to_string(&path).unwrap(), "de otro");
    session.save_as(path.clone(), true).unwrap();
    assert!(fs::read_to_string(&path)
        .unwrap()
        .starts_with("{\"format\":\"ZKA-KEYBOARD\""));
}

#[test]
fn a_file_changed_from_outside_is_only_overwritten_with_confirmation() {
    let (mut session, _home) = session("cambiado");
    let folder = Folder::new("cambiado-destino");
    let path = folder.join("mio.json");
    session.open(iso()).unwrap();
    session.save_as(path.clone(), false).unwrap();
    fs::write(&path, "otra cosa").unwrap();
    swap(&mut session, "C01", "D01");
    assert_eq!(session.save(false).unwrap_err().kind, ProblemKind::Changed);
    assert_eq!(fs::read_to_string(&path).unwrap(), "otra cosa");
    assert!(session.view(None, Level::Plain, LoadScope::All).dirty);
    session.save(true).unwrap();
    assert!(!session.view(None, Level::Plain, LoadScope::All).dirty);
    session.save(false).unwrap();
}

#[test]
fn a_database_is_never_written_over() {
    let (mut session, _home) = session("base");
    let folder = Folder::new("base-destino");
    let path = folder.join("datos.zka");
    fs::write(&path, b"SQLite format 3\0resto").unwrap();
    session.open(iso()).unwrap();
    let problem = session.save_as(path.clone(), true).unwrap_err();
    assert_eq!(problem.kind, ProblemKind::Refused);
    assert_eq!(fs::read(&path).unwrap(), b"SQLite format 3\0resto");
}

#[test]
fn a_kle_file_comes_without_fingers_and_is_never_replaced() {
    let (mut session, _home) = session("kle");
    let folder = Folder::new("kle-origen");
    let source = folder.join("kle.json");
    fs::write(&source, r#"[["q","w"],["a","Shift"]]"#).unwrap();
    let notices = session.open(Origin::File(source.clone())).unwrap();
    assert!(
        notices.iter().any(|n| n.contains("faltan los dedos")),
        "{notices:?}"
    );
    assert!(notices.iter().all(|n| !n.contains("zka ")), "{notices:?}");
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(view.keys.len(), 4);
    assert!(view.keys.iter().all(|key| key.finger.is_none()));
    assert!(view.path.is_none() && !view.dirty);
    assert_eq!(
        session.save(false).unwrap_err().kind,
        ProblemKind::NeedsPath
    );
    let problem = session.save_as(source.clone(), true).unwrap_err();
    assert_eq!(problem.kind, ProblemKind::Refused);
    assert_eq!(
        fs::read_to_string(&source).unwrap(),
        r#"[["q","w"],["a","Shift"]]"#
    );
}

#[test]
fn a_file_that_is_no_keyboard_says_why_and_leaves_what_was_open() {
    let (mut session, _home) = session("no-es");
    let folder = Folder::new("no-es-origen");
    let path = folder.join("roto.json");
    fs::write(&path, r#"{"format":"ZKA-KEYBOARD","version":9}"#).unwrap();
    session.open(iso()).unwrap();
    // `zka keyboard show roto.json`.
    let problem = session.open(Origin::File(path.clone())).unwrap_err();
    assert_eq!(
        problem.message,
        format!(
            "{}: este programa no admite esta versión de teclado: 9",
            path.display()
        )
    );
    assert_eq!(session.view(None, Level::Plain, LoadScope::All).name, "iso");
}

#[test]
fn what_a_preset_has_no_place_for_is_said() {
    let (mut session, _home) = session("sin-sitio");
    // `zka keyboard new f.json --preset corne`: «sin sitio: ‹~ muerta›».
    let notices = session.open(preset(Preset::Corne)).unwrap();
    assert_eq!(
        notices,
        ["este teclado no tiene sitio para: ~ (tecla muerta)"]
    );
    assert_eq!(
        key(&session.view(None, Level::Plain, LoadScope::All), "LT3").label,
        "signos"
    );
}

#[test]
fn with_nothing_open_the_view_is_empty() {
    let (mut session, _home) = session("vacia");
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert!(view.keys.is_empty() && !view.dirty && !view.can_undo);
    assert!(!session.undo() && !session.redo());
    assert!(session.save(false).is_err());
}

/// «Guardar como» sobre un enlace escribe en el archivo al que lleva, exista o
/// no, y el enlace sigue siendo un enlace.
#[cfg(unix)]
#[test]
fn saving_as_over_a_link_follows_it() {
    use std::os::unix::fs::symlink;
    let (mut session, _home) = session("enlace-como");
    let folder = Folder::new("enlace-como-destino");
    let real = folder.join("real.json");
    let link = folder.join("enlace.json");
    fs::write(&real, "antes").unwrap();
    symlink("real.json", &link).unwrap();
    session.open(iso()).unwrap();
    session.save_as(link.clone(), true).unwrap();
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert!(fs::read_to_string(&real).unwrap().contains("ZKA-KEYBOARD"));

    let dangling = folder.join("colgado.json");
    symlink("aparece.json", &dangling).unwrap();
    session.save_as(dangling.clone(), true).unwrap();
    assert!(fs::symlink_metadata(&dangling).unwrap().is_symlink());
    assert!(folder.join("aparece.json").is_file());
}

#[test]
fn a_file_that_is_gone_is_said_to_be_gone_not_changed() {
    let (mut session, _home) = session("borrado");
    let folder = Folder::new("borrado-destino");
    let path = folder.join("mio.json");
    session.open(iso()).unwrap();
    session.save_as(path.clone(), false).unwrap();
    swap(&mut session, "C01", "D01");
    fs::remove_file(&path).unwrap();
    let problem = session.save(false).unwrap_err();
    assert_eq!(problem.kind, ProblemKind::Missing);
    assert!(
        problem.message.starts_with("el archivo ya no existe"),
        "{problem}"
    );
    // Si se pide, se escribe de nuevo ahí.
    session.save(true).unwrap();
    assert!(path.is_file());
}

#[test]
fn a_read_only_file_is_not_replaced_and_it_is_said() {
    let (mut session, _home) = session("solo-lectura");
    let folder = Folder::new("solo-lectura-destino");
    let path = folder.join("mio.json");
    session.open(iso()).unwrap();
    session.save_as(path.clone(), false).unwrap();
    swap(&mut session, "C01", "D01");
    let first = fs::read(&path).unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();
    for problem in [
        session.save(false).unwrap_err(),
        session.save_as(path.clone(), true).unwrap_err(),
    ] {
        assert_eq!(problem.kind, ProblemKind::Refused);
        assert!(problem.message.contains("de solo lectura"), "{problem}");
    }
    assert_eq!(fs::read(&path).unwrap(), first);
    assert!(session.view(None, Level::Plain, LoadScope::All).dirty);
}
