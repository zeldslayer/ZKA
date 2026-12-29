//! U13-B: importar desde la ventana. Las cifras están calculadas a mano.

mod common;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use common::{session, Folder};
use zka_editor::{
    ImportInto, ImportProgress, ImportProject, ImportRequest, ImportState, ProblemKind, Session,
    TableRequest, TableState, Unit,
};

fn write(folder: &Folder, name: &str, bytes: &[u8]) -> PathBuf {
    let path = folder.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn request(project: ImportProject, sources: Vec<PathBuf>, unit: Unit) -> ImportRequest {
    ImportRequest {
        project,
        sources,
        unit: Some(unit),
        ..ImportRequest::new(ImportInto::new("t"))
    }
}

fn imported(session: &mut Session, request: ImportRequest) -> ImportProgress {
    session.import(request).unwrap();
    session.wait();
    let progress = session.import_progress();
    session.wait();
    progress
}

fn state(path: &Path) -> (Vec<u8>, SystemTime) {
    let modified = std::fs::metadata(path).unwrap().modified().unwrap();
    (std::fs::read(path).unwrap(), modified)
}

#[test]
fn a_new_project_gets_the_corpus_and_both_tabs_choose_it() {
    let (mut session, _home) = session("importa");
    let folder = Folder::new("importa-textos");
    write(&folder, "1.txt", b"aaab");
    write(&folder, "2.TXT", b"ab");
    write(&folder, "otro.md", b"zzzz");
    let path = folder.join("p.zka");
    session.explore(TableRequest {
        decimals: 0,
        ..TableRequest::default()
    });
    let new = ImportProject::New(path.clone());
    let progress = imported(
        &mut session,
        request(new, vec![folder.0.clone()], Unit::File),
    );

    assert_eq!(progress.state, ImportState::Done, "{:?}", progress.message);
    assert_eq!((progress.read, progress.total), (6, 6));
    assert_eq!(
        progress.summary.as_deref(),
        Some("t@1 · documentos: 2 · grafemas: 6")
    );
    let created = format!("proyecto creado: {}", path.display());
    assert_eq!(progress.warnings[0], created);
    assert!(progress.warnings[1].starts_with("aviso: "), "{progress:?}");
    assert_eq!(progress.target.unwrap().label, "t@1");
    assert_eq!(folder.files(), ["1.txt", "2.TXT", "otro.md", "p.zka"]);

    let table = session.table();
    assert_eq!(table.state, TableState::Current);
    assert_eq!(table.label.as_deref(), Some("t@1"));
    assert_eq!(table.families, ["n1", "n2", "n3", "s1"]);
    assert_eq!(session.rows(0..1)[0].cells, ["4", "67", "67"]);
}

#[test]
fn one_line_one_document_skips_the_empty_ones_and_adding_makes_a_version() {
    let (mut session, _home) = session("importa-lineas");
    let folder = Folder::new("importa-lineas-textos");
    let lines = write(&folder, "l.txt", b"ab\n\ncd\n");
    let path = folder.join("p.zka");
    let new = ImportProject::New(path);
    let progress = imported(&mut session, request(new, vec![lines], Unit::Line));
    assert_eq!(
        progress.summary.as_deref(),
        Some("t@1 · documentos: 2 · grafemas: 4")
    );

    let more = write(&folder, "m.txt", b"ef");
    let add = ImportRequest {
        into: ImportInto::Add {
            name: "t".to_owned(),
            version: 1,
        },
        ..request(ImportProject::Open, vec![more], Unit::File)
    };
    let progress = imported(&mut session, add);
    assert_eq!(
        progress.summary.as_deref(),
        Some("t@2 · documentos: 3 · grafemas: 6")
    );
    assert_eq!(progress.target.unwrap().label, "t@2");
}

#[test]
fn nothing_is_imported_without_saying_what_a_document_is_or_over_a_name() {
    let (mut session, _home) = session("importa-no");
    let folder = Folder::new("importa-no-textos");
    let text = write(&folder, "a.txt", b"ab");
    let path = folder.join("p.zka");
    let new = || ImportProject::New(path.clone());
    let undecided = ImportRequest {
        unit: None,
        ..request(new(), vec![text.clone()], Unit::File)
    };
    let refused = session.import(undecided).unwrap_err();
    assert_eq!(
        refused.message,
        "hay que elegir qué es un documento: un archivo o una línea"
    );
    assert!(!path.exists());

    imported(&mut session, request(new(), vec![text.clone()], Unit::File));
    let before = state(&path);
    let again = session
        .import(request(ImportProject::Open, vec![text.clone()], Unit::File))
        .unwrap_err();
    assert_eq!(again.message, "ese nombre ya está en uso: t");
    let over = session
        .import(request(new(), vec![text.clone()], Unit::File))
        .unwrap_err();
    assert_eq!(over.kind, ProblemKind::Exists);
    // Un diario a un lado: alguien escribe o algo quedó a medias.
    write(&folder, "p.zka-journal", b"x");
    let other = ImportRequest {
        into: ImportInto::new("u"),
        ..request(ImportProject::Open, vec![text], Unit::File)
    };
    assert!(session.import(other).is_err());
    assert_eq!(state(&path), before);
}

#[test]
fn a_failure_says_file_and_line_and_leaves_the_project_as_it_was() {
    let (mut session, _home) = session("importa-fallo");
    let folder = Folder::new("importa-fallo-textos");
    let good = write(&folder, "a.txt", b"ab");
    let bad = write(&folder, "b.txt", b"cd\ne\xff\n");
    let new = folder.join("nuevo.zka");
    let asked = request(
        ImportProject::New(new.clone()),
        vec![good.clone(), bad.clone()],
        Unit::Line,
    );
    let progress = imported(&mut session, asked);
    assert_eq!(progress.state, ImportState::Failed);
    let message = progress.message.unwrap();
    let start = format!("{}, línea 2: secuencia no válida", bad.display());
    assert!(message.starts_with(&start), "{message}");
    assert_eq!(folder.files(), ["a.txt", "b.txt"]);

    let path = folder.join("p.zka");
    let asked = request(ImportProject::New(path.clone()), vec![good], Unit::File);
    imported(&mut session, asked);
    let before = state(&path);
    let asked = ImportRequest {
        into: ImportInto::new("u"),
        ..request(ImportProject::Open, vec![bad], Unit::Line)
    };
    assert_eq!(imported(&mut session, asked).state, ImportState::Failed);
    assert_eq!(state(&path), before);
    assert_eq!(folder.files(), ["a.txt", "b.txt", "p.zka"]);
}

#[test]
fn cancelling_leaves_no_new_project_and_does_not_touch_an_old_one() {
    let (mut session, _home) = session("importa-cancela");
    let folder = Folder::new("importa-cancela-textos");
    let small = write(&folder, "a.txt", b"ab");
    let big = write(&folder, "g.txt", "abc de ".repeat(2_000_000).as_bytes());
    let new = folder.join("nuevo.zka");
    session
        .import(request(
            ImportProject::New(new.clone()),
            vec![big.clone()],
            Unit::File,
        ))
        .unwrap();
    assert!(session.cancel_import());
    assert_eq!(session.import_progress().state, ImportState::Cancelled);
    session.wait();
    assert_eq!(folder.files(), ["a.txt", "g.txt"]);
    assert!(!session.cancel_import());

    let path = folder.join("p.zka");
    let asked = request(ImportProject::New(path.clone()), vec![small], Unit::File);
    imported(&mut session, asked);
    let before = state(&path);
    let asked = ImportRequest {
        into: ImportInto::new("u"),
        ..request(ImportProject::Open, vec![big], Unit::File)
    };
    session.import(asked).unwrap();
    assert!(session.cancel_import());
    session.wait();
    assert_eq!(session.import_progress().state, ImportState::Cancelled);
    assert_eq!(state(&path), before);
    assert_eq!(folder.files(), ["a.txt", "g.txt", "p.zka"]);
}

#[test]
fn an_older_project_is_only_upgraded_when_allowed() {
    let (mut session, _home) = session("importa-viejo");
    let folder = Folder::new("importa-viejo-textos");
    let text = write(&folder, "a.txt", b"ab");
    let path = folder.join("p.zka");
    let old = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/data/proyecto-v2.zka"
    );
    std::fs::copy(old, &path).unwrap();
    let before = state(&path);
    let asked = request(
        ImportProject::Existing(path.clone()),
        vec![text],
        Unit::File,
    );
    let refused = session.import(asked.clone()).unwrap_err();
    assert_eq!(refused.kind, ProblemKind::Outdated);
    assert_eq!(state(&path), before);
    let allowed = ImportRequest {
        migrate: true,
        ..asked
    };
    let progress = imported(&mut session, allowed);
    assert_eq!(progress.state, ImportState::Done, "{:?}", progress.message);
    assert!(progress.warnings[0].contains(&path.display().to_string()));
    assert!(session.open_project(path).is_ok());
}
