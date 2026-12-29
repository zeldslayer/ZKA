//! U13-B2: el proyecto que no se puede tocar tal como está.

mod common;

use std::path::{Path, PathBuf};

use common::{session, Folder};
use rusqlite::Connection;
use zka_editor::{
    ImportInto, ImportProject, ImportRequest, ImportState, ProblemKind, Session, Unit,
};

fn journal(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push("-journal");
    name.into()
}

fn asked(project: ImportProject, source: PathBuf, name: &str) -> ImportRequest {
    ImportRequest {
        project,
        sources: vec![source],
        unit: Some(Unit::File),
        ..ImportRequest::new(ImportInto::new(name))
    }
}

/// Un proyecto con el corpus `t@1`.
fn made(session: &mut Session, folder: &Folder, name: &str) -> PathBuf {
    let text = folder.join("a.txt");
    let many: String = (0x4e00..0x5e00).filter_map(char::from_u32).collect();
    std::fs::write(&text, many).unwrap();
    let path = folder.join(name);
    let new = ImportProject::New(path.clone());
    session.import(asked(new, text, "t")).unwrap();
    session.wait();
    assert_eq!(session.import_progress().state, ImportState::Done);
    session.close_project();
    path
}

/// Como lo deja un proceso que muere al confirmar.
fn halfway(session: &mut Session, folder: &Folder) -> PathBuf {
    let source = made(session, folder, "origen.zka");
    let writing = Connection::open(&source).unwrap();
    writing
        .execute_batch(
            "PRAGMA cache_size = 1; BEGIN IMMEDIATE; UPDATE grapheme SET id = id + 100000;",
        )
        .unwrap();
    let path = folder.join("p.zka");
    std::fs::copy(&source, &path).unwrap();
    std::fs::copy(journal(&source), journal(&path)).unwrap();
    path
}

#[test]
fn a_project_left_halfway_says_so_and_is_recovered_only_when_asked() {
    let (mut session, _home) = session("medias");
    let folder = Folder::new("medias-textos");
    let path = halfway(&mut session, &folder);
    let left = || {
        (
            std::fs::read(&path).unwrap(),
            std::fs::read(journal(&path)).unwrap(),
        )
    };
    let found = left();

    let refused = session.open_project(path.clone()).unwrap_err();
    assert_eq!(refused.kind, ProblemKind::Interrupted);
    let expected = format!(
        "el proyecto quedó a medias al guardar. No borres «p.zka-journal»: dañaría el proyecto. \
         «Recuperar» deshace lo que quedó incompleto: {}",
        path.display()
    );
    assert_eq!(refused.message, expected);
    let other = folder.join("a.txt");
    let existing = asked(ImportProject::Existing(path.clone()), other, "u");
    let refused = session.import(existing).unwrap_err();
    assert_eq!(refused.kind, ProblemKind::Interrupted);
    assert_eq!(left(), found);

    session.recover_project(&path).unwrap();
    assert!(!journal(&path).exists());
    let targets = session.open_project(path).unwrap();
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].label, "t@1");
}

#[test]
fn a_project_another_program_is_writing_is_said_to_be_in_use() {
    let (mut session, _home) = session("ocupado");
    let folder = Folder::new("ocupado-textos");
    let path = made(&mut session, &folder, "p.zka");
    let other = Connection::open(&path).unwrap();
    other
        .execute_batch("BEGIN IMMEDIATE; UPDATE corpus SET name = name;")
        .unwrap();
    assert!(journal(&path).exists());

    let refused = session.open_project(path.clone()).unwrap_err();
    assert_eq!(refused.kind, ProblemKind::Refused);
    let expected = format!(
        "el proyecto está ocupado, lo está usando otro programa: {}",
        path.display()
    );
    assert_eq!(refused.message, expected);
    let refused = session.recover_project(&path).unwrap_err();
    assert_eq!(refused.message, expected);
    other.execute_batch("COMMIT").unwrap();
    session.open_project(path).unwrap();
}

#[test]
fn a_cancelled_import_can_be_waited_for_and_leaves_every_byte() {
    let (mut session, _home) = session("cancela-espera");
    let folder = Folder::new("cancela-espera-textos");
    let path = made(&mut session, &folder, "p.zka");
    let before = std::fs::read(&path).unwrap();
    let big = folder.join("g.txt");
    std::fs::write(&big, "abc de ".repeat(2_000_000)).unwrap();
    let existing = asked(ImportProject::Existing(path.clone()), big, "u");
    session.import(existing).unwrap();
    assert!(session.import_running());
    assert!(session.cancel_import());
    while session.import_running() {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!session.import_saved());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(folder.files(), ["a.txt", "g.txt", "p.zka"]);
}

#[test]
fn a_project_from_an_earlier_version_offers_its_corpora_without_being_touched() {
    let (mut session, _home) = session("antiguo");
    let folder = Folder::new("antiguo-textos");
    let path = folder.join("v2.zka");
    let sample: &[u8] = include_bytes!("../../../tests/data/proyecto-v2.zka");
    std::fs::write(&path, sample).unwrap();

    // Los que dice `zka corpus list` tras migrar una copia.
    let found = session.import_corpora(&path).unwrap();
    let labels: Vec<&str> = found.iter().map(|it| it.label.as_str()).collect();
    assert_eq!(labels, ["en@1", "es@1", "es@2"]);
    assert_eq!(std::fs::read(&path).unwrap(), sample);
    assert_eq!(folder.files(), ["v2.zka"]);

    let text = folder.join("a.txt");
    std::fs::write(&text, "ab").unwrap();
    let mut add = asked(ImportProject::Existing(path), text, "x");
    add.into = ImportInto::Add {
        name: "es".to_owned(),
        version: 2,
    };
    add.migrate = true;
    session.import(add).unwrap();
    session.wait();
    let progress = session.import_progress();
    assert_eq!(progress.state, ImportState::Done, "{:?}", progress.message);
    assert_eq!(progress.target.unwrap().label, "es@3");
}

#[test]
fn if_the_imported_project_cannot_be_opened_the_session_stays_where_it_was() {
    let (mut session, _home) = session("no-reabre");
    let folder = Folder::new("no-reabre-textos");
    let first = made(&mut session, &folder, "a.zka");
    session.open_project(first).unwrap();
    let text = folder.join("b.txt");
    std::fs::write(&text, "ab").unwrap();
    let second = folder.join("b.zka");
    let new = ImportProject::New(second.clone());
    session.import(asked(new, text.clone(), "u")).unwrap();
    session.wait();
    // Otro programa lo toma justo al acabar.
    let other = Connection::open(&second).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let progress = session.import_progress();
    assert_eq!(progress.state, ImportState::Done);
    assert!(progress.project.is_none());
    let expected = format!(
        "lo importado está guardado, pero no se ha podido abrir su proyecto: \
         el proyecto está ocupado, lo está usando otro programa: {}",
        second.display()
    );
    assert_eq!(progress.warnings.last(), Some(&expected));
    // Sigue abierto el de antes.
    assert_eq!(session.table().state, zka_editor::TableState::NoText);
    drop(other);

    let third = folder.join("c.zka");
    let new = ImportProject::New(third.clone());
    session.import(asked(new, text, "u")).unwrap();
    session.wait();
    let progress = session.import_progress();
    let moved = progress.project.unwrap();
    assert_eq!(moved.path, third.display().to_string());
    assert_eq!(moved.chosen.label, "u@1");
    assert_eq!(moved.targets, std::slice::from_ref(&moved.chosen));
    // Una sola vez.
    assert!(session.import_progress().project.is_none());
}

#[test]
fn with_one_file_one_document_a_failure_also_says_the_line() {
    let (mut session, _home) = session("linea");
    let folder = Folder::new("linea-textos");
    // Tres finales de línea distintos antes del byte que no vale.
    let eight = folder.join("b.txt");
    std::fs::write(&eight, b"a\r\nb\rc\nd\xff\n").unwrap();
    // UTF-16 con su marca: un sustituto suelto en la tercera línea.
    let sixteen = folder.join("c.txt");
    let units = [
        0xfeff, 'a' as u16, 10, 'b' as u16, 13, 10, 'c' as u16, 0xd800, 'd' as u16,
    ];
    let bytes: Vec<u8> = units
        .iter()
        .flat_map(|unit: &u16| unit.to_le_bytes())
        .collect();
    std::fs::write(&sixteen, bytes).unwrap();
    for (path, line) in [(eight, 4), (sixteen, 3)] {
        let new = ImportProject::New(folder.join("p.zka"));
        session.import(asked(new, path.clone(), "t")).unwrap();
        session.wait();
        let progress = session.import_progress();
        assert_eq!(progress.state, ImportState::Failed);
        let message = progress.message.unwrap();
        let start = format!("{}, línea {line}: ", path.display());
        assert!(message.starts_with(&start), "{message}");
    }
}

#[test]
fn the_project_is_never_told_before_the_import_is_done() {
    let (mut session, _home) = session("carrera");
    let folder = Folder::new("carrera-textos");
    let text = folder.join("a.txt");
    std::fs::write(&text, "ab").unwrap();
    for round in 0..300 {
        let request = ImportRequest {
            project: ImportProject::New(folder.join(&format!("p{round}.zka"))),
            sources: vec![text.clone()],
            unit: Some(Unit::File),
            ..ImportRequest::new(ImportInto::new("t"))
        };
        session.import(request).unwrap();
        loop {
            let progress = session.import_progress();
            assert_ne!(
                progress.state,
                ImportState::Failed,
                "{:?}",
                progress.message
            );
            if progress.project.is_some() {
                assert_eq!(progress.state, ImportState::Done, "vuelta {round}");
                break;
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn through_a_link_it_is_asked_about_too() {
    let (mut session, _home) = session("enlace");
    let folder = Folder::new("enlace-textos");
    let path = halfway(&mut session, &folder);
    let link = folder.join("enlace.zka");
    std::os::unix::fs::symlink(&path, &link).unwrap();
    let before = std::fs::read(&path).unwrap();

    let refused = session.open_project(link.clone()).unwrap_err();
    assert_eq!(refused.kind, ProblemKind::Interrupted);
    // El diario que no hay que borrar es el del archivo de verdad.
    assert!(
        refused.message.contains("«p.zka-journal»"),
        "{}",
        refused.message
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);

    session.recover_project(&link).unwrap();
    assert!(!journal(&path).exists());
    assert_eq!(session.open_project(link).unwrap().len(), 1);
}
