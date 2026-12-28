//! `project export` y `project import`: el respaldo ZIP.

mod zka_common;
use std::io::{Read, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};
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
        "estadística externa",
        "external statistics",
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

/// Un ZIP con esas entradas.
fn archive(dir: &Dir, name: &str, entries: &[(&str, &[u8])]) {
    let file = std::fs::File::create(dir.path(name)).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (entry, content) in entries {
        zip.start_file(*entry, options).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
}

fn listing(dir: &Dir) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(&dir.0)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    found.sort();
    found
}

#[test]
fn a_backup_restores_a_project_that_did_not_exist() {
    let dir = Dir::new("restaurar");
    dir.ok(&["corpus", "text", "es", "banana"]);
    dir.ok(&["compose", "sum", "s", "es"]);
    dir.ok(&["project", "export", "a.zip"]);
    let into = |arguments: &[&'static str]| [&["--project", "nuevo ñ.zka"][..], arguments].concat();
    let out = dir.ok(&into(&["project", "import", "a.zip"]));
    assert!(out.contains("nuevo ñ.zka"), "{out}");
    assert_eq!(
        dir.ok(&into(&["corpus", "list"])),
        dir.ok(&["corpus", "list"])
    );
    assert_eq!(
        dir.ok(&into(&["compose", "list"])),
        dir.ok(&["compose", "list"])
    );
    dir.ok(&into(&["project", "verify"]));

    // Nunca sobre un proyecto, ni junto al diario de otro.
    let before = std::fs::read(dir.path("nuevo ñ.zka")).unwrap();
    dir.fails(6, &into(&["project", "import", "a.zip"]));
    assert_eq!(std::fs::read(dir.path("nuevo ñ.zka")).unwrap(), before);
    dir.write("otro.zka-journal", "");
    let message = dir.fails(6, &["--project", "otro.zka", "project", "import", "a.zip"]);
    assert!(message.contains("otro.zka-journal"), "{message}");
    assert!(!dir.path("otro.zka").exists());
}

#[test]
fn only_a_sound_project_zka_entry_is_restored() {
    let dir = Dir::new("restaurar mal");
    dir.ok(&["corpus", "text", "es", "banana"]);
    dir.ok(&["project", "export", "a.zip"]);
    let project = entries(&dir, "a.zip").remove(0).1;
    archive(
        &dir,
        "sin.zip",
        &[("sub/project.zka", &project), ("../project.zka", &project)],
    );
    archive(&dir, "ajeno.zip", &[("project.zka", b"no es un proyecto")]);
    archive(
        &dir,
        "cortado.zip",
        &[("project.zka", &project[..project.len() / 2])],
    );
    // Una entrada que no es lo que dice su suma.
    archive(&dir, "suma.zip", &[("project.zka", &project)]);
    let mut bytes = std::fs::read(dir.path("suma.zip")).unwrap();
    bytes[200] ^= 1;
    dir.write("suma.zip", bytes);
    dir.write("no.zip", "nada");
    let link = std::fs::File::create(dir.path("enlace.zip")).unwrap();
    let mut link = ZipWriter::new(link);
    let options = SimpleFileOptions::default();
    link.add_symlink("project.zka", "a.zip", options).unwrap();
    link.finish().unwrap();
    let before = listing(&dir);
    for (file, code) in [
        ("sin.zip", 4),
        ("ajeno.zip", 5),
        ("cortado.zip", 5),
        ("suma.zip", 4),
        ("no.zip", 4),
        ("enlace.zip", 4),
        ("falta.zip", 1),
    ] {
        for lang in ["es", "en"] {
            let arguments = [
                "--lang",
                lang,
                "--project",
                "n.zka",
                "project",
                "import",
                file,
            ];
            let message = dir.fails(code, &arguments);
            assert!(message.contains(file), "{message}");
        }
        // Ni proyecto ni temporales.
        assert_eq!(listing(&dir), before, "{file}");
    }

    // Lo demás que traiga el ZIP se ignora.
    archive(
        &dir,
        "extra.zip",
        &[("../fuera", b"x"), ("project.zka", &project), ("y/z", b"x")],
    );
    dir.ok(&["--project", "n.zka", "project", "import", "extra.zip"]);
    let mut expected = before;
    expected.extend(["extra.zip".to_owned(), "n.zka".to_owned()]);
    expected.sort();
    assert_eq!(listing(&dir), expected);
    assert!(!dir.0.parent().unwrap().join("fuera").exists());
}
