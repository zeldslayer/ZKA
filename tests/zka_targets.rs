//! Objetivos, versiones y errores del almacén.

mod zka_common;
use zka_common::{assert_english, rows, stderr, Dir};

#[test]
fn publishing_reports_what_was_stored_and_warns_on_the_error_channel() {
    let dir = Dir::new("resumen");
    let output = dir.run(&["corpus", "text", "mi corpus", "banana"]);
    let summary = String::from_utf8(output.stdout.clone()).unwrap();
    assert_eq!(summary, "mi corpus@1 · documentos: 1 · grafemas: 6\n");
    let notes = stderr(&output);
    assert!(notes.contains("proyecto"), "{notes}");
    assert!(notes.contains("muestra pequeña"), "{notes}");
    let output = dir.run(&["--lang", "en", "corpus", "text", "other", "banana"]);
    let summary = String::from_utf8(output.stdout.clone()).unwrap();
    assert_eq!(summary, "other@1 · documents: 1 · graphemes: 6\n");
    assert!(
        stderr(&output).contains("small sample"),
        "{}",
        stderr(&output)
    );
    assert!(!stderr(&output).contains("project"), "{}", stderr(&output));
    assert_english(&stderr(&output));
}

#[test]
fn a_used_name_needs_a_new_version() {
    let dir = Dir::new("versiones");
    dir.ok(&["corpus", "text", "a@b", "x"]);
    let message = dir.fails(6, &["corpus", "text", "a@b", "y"]);
    assert!(message.contains("--new-version"), "{message}");
    let summary = dir.ok(&["corpus", "text", "a@b", "yy", "--new-version"]);
    assert!(summary.starts_with("a@b@2 "), "{summary}");
    let pattern = |target| rows(&dir.ok(&["stats", "show", target, "--plain"]))[0].clone();
    // Sin versión, la última; `@` solo separa si le siguen cifras.
    for target in ["a@b", "a@b@2", "corpus:a@b"] {
        assert!(pattern(target).starts_with("n1|y|2|"), "{target}");
    }
    assert!(pattern("a@b@1").starts_with("n1|x|1|"));
    for target in [
        "nothing",
        "a@b@3",
        "a@b@0",
        "a@b@99999999999",
        "compose:a@b",
    ] {
        assert_english(&dir.fails(3, &["--lang", "en", "stats", "show", target]));
    }
}

#[test]
fn a_missing_or_foreign_project_is_reported() {
    let dir = Dir::new("ajeno");
    let message = dir.fails(3, &["--lang", "en", "stats", "show", "a"]);
    assert_english(&message.replace("proyecto de prueba.zka", ""));
    assert!(!dir.path("proyecto de prueba.zka").exists());
    let foreign = dir.write("otro.zka", "esto no es un proyecto");
    let foreign = foreign.to_str().unwrap();
    let message = dir.fails(
        5,
        &["--lang", "en", "--project", foreign, "stats", "show", "a"],
    );
    assert_english(&message.replace(foreign, ""));
}

#[test]
fn an_invalid_name_publishes_nothing_and_leaves_no_project() {
    let dir = Dir::new("nombre");
    dir.fails(2, &["corpus", "text", " a", "x"]);
    assert!(!dir.path("proyecto de prueba.zka").exists());
}

/// Un nombre que se leería como otra cosa no se puede crear ni poner.
#[test]
fn names_that_read_as_targets_are_rejected() {
    let dir = Dir::new("nombres ambiguos");
    dir.write("a.txt", "x");
    for name in ["a@2", "a@b@007", "@1", "compose:a", "corpus:a"] {
        for arguments in [
            &["corpus", "text", name, "x"][..],
            &["corpus", "import", name, "a.txt"],
        ] {
            let message = dir.fails(2, arguments);
            assert!(message.contains(name), "{message}");
            assert!(message.contains("compose:"), "{message}");
        }
    }
    assert!(!dir.path("proyecto de prueba.zka").exists());
    dir.ok(&["corpus", "text", "a", "x"]);
    dir.ok(&["compose", "sum", "s", "a"]);
    for arguments in [
        &["compose", "mix", "m@1", "a=1"][..],
        &["compose", "sum", "compose:m", "a"],
        &["corpus", "rename", "a", "b@3"],
        &["compose", "rename", "s", "corpus:t"],
    ] {
        dir.fails(2, arguments);
        let english = [&["--lang", "en"][..], arguments].concat();
        let message = dir.fails(2, &english);
        assert_english(&message);
    }
    // Lo que no se confunde sigue valiendo.
    for name in ["a@", "a@1b", "a:b", "mi corpus:x", "Corpus:x"] {
        dir.ok(&["corpus", "text", name, "x"]);
    }
}
