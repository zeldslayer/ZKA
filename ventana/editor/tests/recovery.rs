//! La copia de recuperación y lo último usado.

mod common;

use std::time::{Duration, Instant};

use common::{iso, key, session, Folder};
use zka_editor::{Edit, Level, LoadScope, Origin, Session};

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

fn only(session: &mut Session) -> zka_editor::Recovery {
    let mut offered = session.recovery().copies;
    assert_eq!(offered.len(), 1, "{offered:?}");
    offered.remove(0)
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
    let offered = only(&mut two);
    assert_eq!(offered.name, "iso");
    assert_eq!(offered.path.as_deref(), path.to_str());
    two.recover(&offered.id).unwrap();
    let view = two.view(None, Level::Plain, LoadScope::All);
    assert_eq!(key(&view, "C01").label, "z");
    assert!(view.dirty);
    assert!(two.recovery().copies.is_empty());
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
    let offered = only(&mut two);
    two.recover(&offered.id).unwrap();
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
    assert!(two.recovery().copies.is_empty());
    drop(one);
    let offered = only(&mut two);
    two.discard_recovery(&offered.id);
    assert!(two.recovery().copies.is_empty());
    assert_eq!(copies(&home).len(), 1);
}

#[test]
fn closing_the_keyboard_discards_its_changes() {
    let (mut session, home) = session("cerrar");
    session.open(iso()).unwrap();
    put(&mut session, "x");
    session.close();
    assert!(copies(&home).is_empty());
    assert!(session
        .view(None, Level::Plain, LoadScope::All)
        .keys
        .is_empty());
}

#[test]
fn without_a_writable_folder_editing_still_works_and_it_is_said() {
    let folder = Folder::new("sin-carpeta");
    let file = folder.join("ocupado");
    std::fs::write(&file, "").unwrap();
    let mut session = Session::new(file);
    session.open(iso()).unwrap();
    assert!(session
        .view(None, Level::Plain, LoadScope::All)
        .warning
        .is_none());
    put(&mut session, "x");
    let view = session.view(None, Level::Plain, LoadScope::All);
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

/// Una sesión que se cierra con cambios sin guardar en C01.
fn left_behind(home: &Folder, text: &str, path: Option<&std::path::Path>) {
    let mut session = Session::new(home.0.clone());
    session.open(iso()).unwrap();
    if let Some(path) = path {
        session.save_as(path.to_path_buf(), true).unwrap();
    }
    put(&mut session, text);
}

#[test]
fn an_unreadable_copy_is_said_and_does_not_hide_the_others() {
    let home = Folder::new("ilegible");
    left_behind(&home, "x", None);
    std::fs::write(home.join("recuperacion-roto.json"), "{").unwrap();
    let mut session = Session::new(home.0.clone());
    let offer = session.recovery();
    assert_eq!(offer.copies.len(), 1);
    let [said] = &offer.unreadable[..] else {
        panic!("{:?}", offer.unreadable);
    };
    assert!(said.contains("recuperacion-roto.json"), "{said}");
    // No se borra: puede que alguien la quiera mirar.
    assert!(home.join("recuperacion-roto.json").is_file());
}

#[test]
fn all_the_copies_are_offered_each_with_its_name_and_time() {
    let home = Folder::new("varias");
    let folder = Folder::new("varias-destino");
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    left_behind(&home, "x", None);
    std::thread::sleep(Duration::from_millis(30));
    let path = folder.join("mio.json");
    left_behind(&home, "y", Some(&path));
    let mut session = Session::new(home.0.clone());
    let offered = session.recovery().copies;
    assert_eq!(offered.len(), 2);
    // La última primero.
    assert_eq!(offered[0].path.as_deref(), path.to_str());
    assert_eq!(offered[1].path, None);
    assert!(offered[1].modified >= before - 1000);
    assert!(offered[0].modified > offered[1].modified);
    // Se recupera la que se diga; la otra sigue ahí.
    session.recover(&offered[1].id).unwrap();
    assert_eq!(
        key(&session.view(None, Level::Plain, LoadScope::All), "C01").label,
        "x"
    );
    assert_eq!(session.recovery().copies.len(), 1);
}

#[test]
fn a_copy_that_says_the_same_as_its_file_is_deleted_without_asking() {
    let home = Folder::new("igual");
    let folder = Folder::new("igual-destino");
    let path = folder.join("mio.json");
    left_behind(&home, "x", Some(&path));
    // Alguien ha dejado en el archivo justo lo que no se guardó.
    let mut other = Session::new(Folder::new("igual-otra").0.clone());
    other.open(iso()).unwrap();
    put(&mut other, "x");
    other.save_as(path.clone(), true).unwrap();
    let mut session = Session::new(home.0.clone());
    assert!(session.recovery().copies.is_empty());
    assert!(copies(&home).is_empty());
}

#[test]
fn with_nothing_offered_nothing_is_discarded() {
    let home = Folder::new("nada-ofrecido");
    left_behind(&home, "x", None);
    let name = copies(&home).remove(0);
    let id = name
        .strip_prefix("recuperacion-")
        .and_then(|it| it.strip_suffix(".json"))
        .unwrap();
    let mut session = Session::new(home.0.clone());
    session.discard_recovery(id);
    assert_eq!(copies(&home).len(), 1);
}

#[test]
fn locks_without_copy_or_owner_are_cleaned_at_startup() {
    let home = Folder::new("cerrojos");
    std::fs::write(home.join("recuperacion-muerta.lock"), "").unwrap();
    left_behind(&home, "x", None);
    let mut alive = Session::new(home.0.clone());
    alive.open(iso()).unwrap();
    put(&mut alive, "y");
    let locks = || {
        let mut files = home.files();
        files.retain(|name| name.ends_with(".lock"));
        files
    };
    assert!(!locks().contains(&"recuperacion-muerta.lock".to_owned()));
    // La de la sesión viva y la de la copia sin dueño se quedan.
    assert_eq!(locks().len(), 2);
}

#[test]
fn a_copy_that_cannot_be_written_is_said_at_once_and_retried() {
    let folder = Folder::new("reintento");
    let home = folder.join("datos");
    let mut session = Session::new(home.clone());
    let (tell, told) = std::sync::mpsc::channel();
    session.set_on_change(Box::new(move || {
        let _ = tell.send(());
    }));
    session.open(iso()).unwrap();
    put(&mut session, "x");
    // La carpeta deja de admitir la copia; el siguiente cambio se escribe
    // más tarde, y al fallar se avisa sin que nadie haga nada.
    std::fs::remove_dir_all(&home).unwrap();
    std::fs::write(&home, "").unwrap();
    put(&mut session, "y");
    told.recv_timeout(Duration::from_secs(8)).unwrap();
    assert!(session
        .view(None, Level::Plain, LoadScope::All)
        .warning
        .is_some());
    // Se arregla: se reintenta solo y el aviso se quita.
    std::fs::remove_file(&home).unwrap();
    told.recv_timeout(Duration::from_secs(8)).unwrap();
    assert!(session
        .view(None, Level::Plain, LoadScope::All)
        .warning
        .is_none());
    let copy = std::fs::read_dir(&home)
        .unwrap()
        .filter_map(Result::ok)
        .find(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with("recuperacion-") && name.ends_with(".json")
        });
    let written = std::fs::read_to_string(copy.unwrap().path()).unwrap();
    assert!(written.contains(r#"\"y\""#), "{written}");
}

#[test]
fn forgetting_deletes_the_paths_and_the_copies_nobody_is_using() {
    let home = Folder::new("olvidar");
    left_behind(&home, "x", None);
    std::fs::write(home.join("recuperacion-roto.json"), "{").unwrap();
    let folder = Folder::new("olvidar-destino");
    let mut alive = Session::new(home.0.clone());
    alive.open(iso()).unwrap();
    alive.save_as(folder.join("mio.json"), false).unwrap();
    put(&mut alive, "y");
    let mut session = Session::new(home.0.clone());
    assert!(session.recent().keyboard.is_some());
    session.forget_recent();
    assert!(session.recent().keyboard.is_none());
    // Queda la de la ventana que sigue abierta.
    assert_eq!(copies(&home).len(), 1);
    assert!(read(&home).contains(r#"\"y\""#));
    assert!(session.recovery().copies.is_empty());
}
