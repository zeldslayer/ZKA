//! La copia de recuperación y lo último usado.

mod common;

use std::time::{Duration, Instant};

use common::{iso, key, session, Folder};
use zka_editor::{Edit, Level, Origin, Session};

fn put(session: &mut Session, text: &str) {
    let edit = Edit::SetText {
        key: "C01".into(),
        layer: None,
        level: Level::Plain,
        text: text.into(),
    };
    session.edit(edit).unwrap();
}

fn copies(home: &Folder) -> Vec<String> {
    let mut files = home.files();
    files.retain(|name| name.starts_with("recuperacion-") && name.ends_with(".json"));
    files
}

fn read(home: &Folder) -> String {
    let [name] = &copies(home)[..] else {
        panic!("{:?}", home.files());
    };
    std::fs::read_to_string(home.join(name)).unwrap()
}

#[test]
fn a_copy_exists_only_while_there_are_unsaved_changes() {
    let (mut session, home) = session("copia");
    let folder = Folder::new("copia-destino");
    session.open(iso()).unwrap();
    assert!(copies(&home).is_empty());
    put(&mut session, "x");
    assert_eq!(copies(&home).len(), 1);
    session.undo();
    assert!(copies(&home).is_empty());
    session.redo();
    assert_eq!(copies(&home).len(), 1);
    session.save_as(folder.join("mio.json"), false).unwrap();
    assert!(copies(&home).is_empty());
}

#[test]
fn a_later_change_reaches_the_copy_after_a_few_seconds_and_not_before() {
    let (mut session, home) = session("ritmo");
    session.open(iso()).unwrap();
    put(&mut session, "x");
    let first = read(&home);
    put(&mut session, "y");
    assert_eq!(read(&home), first);
    let since = Instant::now();
    while read(&home) == first && since.elapsed() < Duration::from_secs(8) {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_ne!(read(&home), first);
}

#[test]
fn what_was_not_saved_is_offered_the_next_time_and_recovered() {
    let home = Folder::new("volver");
    let folder = Folder::new("volver-destino");
    let path = folder.join("mio.json");
    let mut one = Session::new(home.0.clone());
    one.open(iso()).unwrap();
    one.save_as(path.clone(), false).unwrap();
    put(&mut one, "x");
    put(&mut one, "z");
    // Se cierra sin guardar: lo último llega a la copia.
    drop(one);

    let mut two = Session::new(home.0.clone());
    let offered = two.recovery().unwrap();
    assert_eq!(offered.name, "iso");
    assert_eq!(offered.path.as_deref(), path.to_str());
    two.recover().unwrap();
    let view = two.view(None, Level::Plain);
    assert_eq!(key(&view, "C01").label, "z");
    assert!(view.dirty);
    assert!(two.recovery().is_none());
    assert_eq!(copies(&home).len(), 1);
    // El archivo no ha cambiado por fuera: se guarda sin preguntar.
    two.save(false).unwrap();
    assert!(copies(&home).is_empty());
}

#[test]
fn a_file_changed_after_the_crash_is_not_overwritten_without_asking() {
    let home = Folder::new("volver-cambiado");
    let folder = Folder::new("volver-cambiado-destino");
    let path = folder.join("mio.json");
    let mut one = Session::new(home.0.clone());
    one.open(iso()).unwrap();
    one.save_as(path.clone(), false).unwrap();
    put(&mut one, "x");
    drop(one);
    std::fs::write(&path, "otra cosa").unwrap();
    let mut two = Session::new(home.0.clone());
    two.recover().unwrap();
    let problem = two.save(false).unwrap_err();
    assert_eq!(problem.kind, zka_editor::ProblemKind::Changed);
}

#[test]
fn two_windows_do_not_take_or_overwrite_each_others_copy() {
    let home = Folder::new("dos");
    let mut one = Session::new(home.0.clone());
    let mut two = Session::new(home.0.clone());
    one.open(iso()).unwrap();
    two.open(iso()).unwrap();
    put(&mut one, "x");
    put(&mut two, "y");
    assert_eq!(copies(&home).len(), 2);
    // La de una ventana abierta no se ofrece.
    assert!(two.recovery().is_none());
    drop(one);
    assert!(two.recovery().is_some());
    two.discard_recovery();
    assert!(two.recovery().is_none());
    assert_eq!(copies(&home).len(), 1);
}

#[test]
fn closing_the_keyboard_discards_its_changes() {
    let (mut session, home) = session("cerrar");
    session.open(iso()).unwrap();
    put(&mut session, "x");
    session.close();
    assert!(copies(&home).is_empty());
    assert!(session.view(None, Level::Plain).keys.is_empty());
}

#[test]
fn without_a_writable_folder_editing_still_works_and_it_is_said() {
    let folder = Folder::new("sin-carpeta");
    let file = folder.join("ocupado");
    std::fs::write(&file, "").unwrap();
    let mut session = Session::new(file);
    session.open(iso()).unwrap();
    assert!(session.view(None, Level::Plain).warning.is_none());
    put(&mut session, "x");
    let view = session.view(None, Level::Plain);
    assert_eq!(key(&view, "C01").label, "x");
    let warning = view.warning.unwrap();
    assert!(warning.contains("recuperación"), "{warning}");
}

#[test]
fn the_last_keyboard_and_project_are_remembered_until_forgotten() {
    let (mut session, home) = session("recientes");
    let folder = Folder::new("recientes-destino");
    assert!(session.recent().keyboard.is_none());
    session.open(iso()).unwrap();
    let path = folder.join("mio.json");
    session.save_as(path.clone(), false).unwrap();
    let project = folder.join("p.zka");
    zka_core::store::Store::create(&project).unwrap();
    session.open_project(project.clone()).unwrap();
    drop(session);

    let mut again = Session::new(home.0.clone());
    let recent = again.recent();
    assert_eq!(recent.keyboard, Some(path.clone()));
    assert_eq!(recent.project, Some(project));
    again.forget_recent();
    assert!(again.recent().keyboard.is_none() && again.recent().project.is_none());
    again.open(Origin::File(path.clone())).unwrap();
    assert_eq!(again.recent().keyboard, Some(path));
}
