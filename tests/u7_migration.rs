//! La migración de un proyecto de versión 2 (U6) a la 3. La muestra,
//! `data/proyecto-v2.zka`, la escribió el ejecutable de U6; se trabaja siempre
//! sobre una copia.

mod zka_common;

use std::path::{Path, PathBuf};

use rusqlite::Connection;
use zka_common::Dir;
use zka_core::store::{Store, StoreError};

const SAMPLE: &[u8] = include_bytes!("data/proyecto-v2.zka");

fn sample(name: &str) -> (Dir, PathBuf) {
    let dir = Dir::new(name);
    let path = dir.write("v2.zka", SAMPLE);
    (dir, path)
}

fn sql(path: &Path, script: &str) {
    let connection = Connection::open(path).unwrap();
    connection.execute_batch(script).unwrap();
}

/// Lo que identifica lo guardado: versión del formato, tablas de la versión 2,
/// nombres y resúmenes.
fn contents(path: &Path) -> Vec<String> {
    let connection = Connection::open(path).unwrap();
    let mut found = Vec::new();
    for query in [
        "SELECT name || ' ' || sql FROM sqlite_schema
         WHERE sql IS NOT NULL AND name NOT LIKE 'external%' ORDER BY name",
        "SELECT corpus.name || '@' || version.version || ' ' || hex(digest)
         FROM version JOIN corpus ON corpus.id = version.corpus ORDER BY 1",
        "SELECT composite.name || '@' || composite_version.version || ' ' || hex(digest)
         FROM composite_version JOIN composite ON composite.id = composite ORDER BY 1",
    ] {
        let mut statement = connection.prepare(query).unwrap();
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap();
        found.extend(rows.map(Result::unwrap));
    }
    found
}

fn user_version(path: &Path) -> i64 {
    let connection = Connection::open(path).unwrap();
    let read = |row: &rusqlite::Row| row.get(0);
    connection
        .query_row("PRAGMA user_version", [], read)
        .unwrap()
}

#[test]
fn opening_does_not_migrate() {
    let (_dir, path) = sample("sin migrar");
    assert!(matches!(Store::open(&path), Err(StoreError::Outdated)));
    assert_eq!(std::fs::read(&path).unwrap(), SAMPLE);
}

#[test]
fn migrating_adds_the_tables_and_changes_nothing_else() {
    let (dir, path) = sample("migrar");
    let before = contents(&path);
    assert!(before.len() > 10, "{before:?}");
    assert!(Store::migrate(&path).unwrap());
    assert_eq!(user_version(&path), 3);
    assert_eq!(contents(&path), before);
    let store = Store::open(&path).unwrap();
    store.verify().unwrap();
    let listed = store.list().unwrap();
    assert_eq!(listed.len(), 3);
    assert_eq!(store.list_composites().unwrap().len(), 2);
    store.back_up(&dir.path("respaldo.zka")).unwrap();
    drop(store);
    let copy = Store::open(&dir.path("respaldo.zka")).unwrap();
    copy.verify().unwrap();
    assert_eq!(copy.list().unwrap(), listed);
    drop(copy);
    assert_eq!(contents(&dir.path("respaldo.zka")), before);
    // Ya migrado, no hay nada que hacer.
    let migrated = std::fs::read(&path).unwrap();
    assert!(!Store::migrate(&path).unwrap());
    assert_eq!(std::fs::read(&path).unwrap(), migrated);
    // Un proyecto nuevo tiene las mismas tablas.
    drop(Store::create(&dir.path("nuevo.zka")).unwrap());
    assert_eq!(user_version(&dir.path("nuevo.zka")), 3);
}

#[test]
fn a_damaged_project_is_refused_and_not_touched() {
    let damage = [
        (
            "resumen",
            "UPDATE version SET digest = zeroblob(32) WHERE id = 1;",
        ),
        (
            "compuesto",
            "UPDATE composite_version SET mixed = 7 WHERE id = 1;",
        ),
        ("conteo", "UPDATE part SET graphemes = zeroblob(8);"),
        ("tabla de más", "CREATE TABLE external(x);"),
        (
            "huérfanas",
            "PRAGMA foreign_keys = OFF; DELETE FROM version WHERE id = 1;",
        ),
    ];
    for (name, script) in damage {
        let (_dir, path) = sample(&format!("dañado {name}"));
        sql(&path, script);
        let before = std::fs::read(&path).unwrap();
        let found = Store::migrate(&path);
        assert!(
            matches!(found, Err(StoreError::Corrupt { .. })),
            "{name}: {found:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), before, "{name}");
    }
    for length in [100, SAMPLE.len() / 2, SAMPLE.len() - 1] {
        let dir = Dir::new(&format!("cortado {length}"));
        let path = dir.write("v2.zka", &SAMPLE[..length]);
        let found = Store::migrate(&path);
        assert!(
            matches!(
                found,
                Err(StoreError::Corrupt { .. } | StoreError::NotAStore)
            ),
            "{length}: {found:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), &SAMPLE[..length]);
    }
}

#[test]
fn a_project_of_another_version_or_kind_is_not_migrated() {
    let (dir, path) = sample("otra versión");
    sql(&path, "PRAGMA user_version = 1;");
    let before = std::fs::read(&path).unwrap();
    let found = Store::migrate(&path);
    assert!(
        matches!(found, Err(StoreError::Incompatible { .. })),
        "{found:?}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let text = dir.write("texto", "no es un proyecto, por larga que sea la línea\n");
    assert!(matches!(Store::migrate(&text), Err(StoreError::NotAStore)));
    let missing = Store::migrate(&dir.path("no está"));
    assert!(matches!(missing, Err(StoreError::NotFound)), "{missing:?}");
    assert!(!dir.path("no está").exists());
}

#[test]
fn a_read_only_project_says_so() {
    let (_dir, path) = sample("solo lectura");
    let mut permissions = std::fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&path, permissions.clone()).unwrap();
    // Con privilegios que se saltan los permisos no hay nada que probar.
    if std::fs::OpenOptions::new().write(true).open(&path).is_err() {
        let found = Store::migrate(&path);
        assert!(matches!(found, Err(StoreError::ReadOnly)), "{found:?}");
        assert_eq!(std::fs::read(&path).unwrap(), SAMPLE);
    } else {
        eprintln!("sin probar: el usuario escribe en un archivo de solo lectura");
    }
    // Windows no borra un archivo de solo lectura.
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    std::fs::set_permissions(&path, permissions).unwrap();
}

#[test]
fn several_migrations_at_once_leave_one_migrated_project() {
    for round in 0..5 {
        let (_dir, path) = sample(&format!("a la vez {round}"));
        let before = contents(&path);
        let migrations: Vec<_> = (0..6)
            .map(|_| {
                let path = path.clone();
                std::thread::spawn(move || Store::migrate(&path).unwrap())
            })
            .collect();
        let done = migrations.into_iter().map(|one| one.join().unwrap());
        assert_eq!(done.filter(|migrated| *migrated).count(), 1);
        assert_eq!(user_version(&path), 3);
        assert_eq!(contents(&path), before);
        Store::open(&path).unwrap().verify().unwrap();
    }
}

/// La orden sobre la copia.
fn zka<'a>(arguments: &[&'a str]) -> Vec<&'a str> {
    [&["--project", "v2.zka"][..], arguments].concat()
}

#[test]
fn zka_migrates_a_project_by_itself_and_says_so() {
    let (dir, path) = sample("zka");
    let shown = ["stats", "show", "compose:mezcla", "--limit", "0", "--plain"];
    let output = dir.run(&zka(&shown));
    let note = zka_common::stderr(&output);
    assert_eq!(output.status.code(), Some(0), "{note}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        include_str!("data/proyecto-v2.mezcla.tsv").replace("\r\n", "\n")
    );
    assert!(note.contains("proyecto migrado al formato 3"), "{note}");
    assert!(note.contains("v2.zka"), "{note}");
    assert_eq!(user_version(&path), 3);
    // Solo se dice una vez.
    let output = dir.run(&zka(&shown));
    assert!(!zka_common::stderr(&output).contains("migrado"));

    let (english, _) = sample("zka inglés");
    let output = english.run(&zka(&["--lang", "en", "corpus", "list"]));
    let note = zka_common::stderr(&output);
    assert_eq!(output.status.code(), Some(0), "{note}");
    assert!(note.contains("project migrated to format 3"), "{note}");
    zka_common::assert_english(&note);
}

#[test]
fn zka_migrates_also_when_the_first_command_publishes() {
    let (dir, path) = sample("zka publica");
    dir.ok(&zka(&["corpus", "text", "nuevo", "banana"]));
    assert_eq!(user_version(&path), 3);
    dir.ok(&zka(&["project", "verify"]));
}

#[test]
fn zka_refuses_a_damaged_project_without_touching_it() {
    let (dir, path) = sample("zka dañado");
    sql(
        &path,
        "UPDATE version SET digest = zeroblob(32) WHERE id = 1;",
    );
    let before = std::fs::read(&path).unwrap();
    let message = dir.fails(5, &zka(&["corpus", "list"]));
    assert!(message.contains("dañado"), "{message}");
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn several_processes_at_once_migrate_the_project_once() {
    for round in 0..5 {
        let (dir, path) = sample(&format!("procesos {round}"));
        let before = contents(&path);
        let children: Vec<_> = (0..6)
            .map(|_| {
                let mut command = dir.command();
                command.args(zka(&["corpus", "list"]));
                command.stdout(std::process::Stdio::piped());
                command.stderr(std::process::Stdio::piped());
                command.spawn().unwrap()
            })
            .collect();
        let mut migrated = 0;
        for child in children {
            let output = child.wait_with_output().unwrap();
            let note = zka_common::stderr(&output);
            assert_eq!(output.status.code(), Some(0), "{note}");
            migrated += usize::from(note.contains("migrado"));
        }
        assert_eq!(migrated, 1);
        assert_eq!(contents(&path), before);
    }
}

#[test]
fn a_backup_of_an_earlier_project_is_restored_and_migrated() {
    let dir = Dir::new("respaldo antiguo");
    let archive = std::fs::File::create(dir.path("antiguo.zip")).unwrap();
    let mut zip = zip::ZipWriter::new(archive);
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("project.zka", options).unwrap();
    std::io::Write::write_all(&mut zip, SAMPLE).unwrap();
    zip.finish().unwrap();
    let output = dir.run(&zka(&["project", "import", "antiguo.zip"]));
    let note = zka_common::stderr(&output);
    assert_eq!(output.status.code(), Some(0), "{note}");
    assert!(note.contains("migrado"), "{note}");
    assert_eq!(user_version(&dir.path("v2.zka")), 3);
    dir.ok(&zka(&["project", "verify"]));
}
