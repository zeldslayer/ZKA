//! `project export` y `project import`: el respaldo ZIP.

mod zka_common;
use std::io::Read;

use zip::ZipArchive;
use zka_common::{assert_english, stderr, Dir};

/// Las entradas de un ZIP, en su orden, con su contenido.
fn entries(dir: &Dir, name: &str) -> Vec<(String, Vec<u8>)> {
    let file = std::fs::File::open(dir.path(name)).unwrap();
    let mut archive = ZipArchive::new(file).unwrap();
    (0..archive.len())
        .map(|at| {
            let mut entry = archive.by_index(at).unwrap();
            let mut content = Vec::new();
            entry.read_to_end(&mut content).unwrap();
            (entry.name().unwrap().into_owned(), content)
        })
        .collect()
}

#[test]
fn a_project_is_exported_as_a_verified_copy_with_its_explanation() {
    let dir = Dir::new("respaldo zip");
    dir.fails(3, &["project", "export", "a.zip"]);
    assert!(!dir.path("a.zip").exists());
    dir.ok(&["corpus", "text", "es", "banana"]);
    dir.ok(&["compose", "sum", "s", "es"]);
    let output = dir.run(&["project", "export", "a.zip"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let note = stderr(&output);
    for expected in ["huellas", "n-gramas", "revelar"] {
        assert!(note.contains(expected), "{expected}: {note}");
    }
    let found = entries(&dir, "a.zip");
    let names: Vec<&str> = found.iter().map(|entry| entry.0.as_str()).collect();
    assert_eq!(names, ["project.zka", "README.txt"]);
    dir.write("copia.zka", &found[0].1);
    for arguments in [&["corpus", "list"][..], &["compose", "list"]] {
        let copy = [&["--project", "copia.zka"][..], arguments].concat();
        assert_eq!(dir.ok(&copy), dir.ok(arguments));
    }
    dir.ok(&["--project", "copia.zka", "project", "verify"]);
    let readme = String::from_utf8(found[1].1.clone()).unwrap();
    for expected in [
        "respaldo estadístico",
        "textos originales",
        "huellas",
        "project import",
        "statistical backup",
        "original texts",
        "fingerprints",
    ] {
        assert!(readme.contains(expected), "{expected}: {readme}");
    }

    let message = dir.fails(6, &["project", "export", "a.zip"]);
    assert!(message.contains("--overwrite"), "{message}");
    let output = dir.run(&["--lang", "en", "project", "export", "a.zip", "--overwrite"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_english(&stderr(&output));
    dir.fails(1, &["project", "export", "no existe/a.zip"]);
    // Ni temporales ni nada más.
    let mut left: Vec<String> = std::fs::read_dir(&dir.0)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    assert_eq!(left, ["a.zip", "copia.zka", "proyecto de prueba.zka"]);
}
