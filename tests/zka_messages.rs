//! Los errores dicen qué falta, dónde y cómo se arregla.

mod zka_common;
use zka_common::{assert_english, Dir};

fn contains(message: &str, expected: &[&str]) {
    for part in expected {
        assert!(message.contains(part), "{part}: {message}");
    }
}

#[test]
fn what_does_not_exist_is_named_and_the_other_kind_is_suggested() {
    let dir = Dir::new("no existe");
    dir.ok(&["corpus", "text", "c", "x"]);
    dir.ok(&["compose", "sum", "m", "c"]);
    for (arguments, expected) in [
        (&["stats", "show", "nada"][..], &["nada"][..]),
        (&["stats", "show", "c@7"], &["versión", "c@7"]),
        (&["stats", "show", "m"], &["m", "compose:m"]),
        (&["corpus", "add", "m", "x.txt"], &["compose:m"]),
        (&["corpus", "rename", "nada", "y"], &["nada"]),
        (&["corpus", "rename", "m", "y"], &["compose:m"]),
        (&["compose", "rename", "nada", "y"], &["nada"]),
        (&["compose", "rename", "c", "y"], &["corpus:c"]),
        (&["stats", "show", "compose:c"], &["corpus:c"]),
        (&["stats", "show", "compose:m@7"], &["versión", "m@7"]),
        (&["compose", "delete", "c@1"], &["corpus:c"]),
        (&["corpus", "delete", "nada@1", "--yes"], &["nada@1"]),
    ] {
        contains(&dir.fails(3, arguments), expected);
        let english = [&["--lang", "en"][..], arguments].concat();
        assert_english(&dir.fails(3, &english).replace("nada", ""));
    }
    let message = dir.fails(3, &["stats", "show", "nada"]);
    assert!(!message.contains("compose:"), "{message}");
}

#[test]
fn project_failures_name_the_file() {
    let dir = Dir::new("rutas");
    let message = dir.fails(3, &["corpus", "list"]);
    contains(
        &message,
        &["proyecto de prueba.zka", "--project", "ZKA_PROJECT"],
    );
    let english = dir.fails(3, &["--lang", "en", "corpus", "list"]);
    contains(&english, &["proyecto de prueba.zka", "ZKA_PROJECT"]);
    assert_english(&english.replace("proyecto de prueba.zka", ""));
    let missing = "sin carpeta/p.zka";
    for arguments in [&["project", "init"][..], &["corpus", "text", "a", "x"]] {
        let message = dir.fails(1, &[&["--project", missing][..], arguments].concat());
        contains(&message, &[missing]);
    }
    dir.write("otro.zka", "no es un proyecto");
    let message = dir.fails(5, &["--project", "otro.zka", "corpus", "list"]);
    contains(&message, &["otro.zka"]);
    dir.ok(&["project", "init"]);
    contains(
        &dir.fails(6, &["project", "init"]),
        &["proyecto de prueba.zka"],
    );
    dir.write("copia.zka", "");
    let message = dir.fails(6, &["project", "backup", "copia.zka"]);
    contains(&message, &["copia.zka"]);
    contains(
        &dir.fails(1, &["project", "backup", missing]),
        &["sin carpeta"],
    );
}

#[test]
fn a_leftover_journal_is_named() {
    let dir = Dir::new("diarios");
    for suffix in ["-journal", "-wal", "-shm"] {
        let project = format!("p{suffix}.zka");
        let leftover = format!("{project}{suffix}");
        dir.write(&leftover, "");
        for arguments in [&["project", "init"][..], &["corpus", "text", "a", "x"]] {
            let message = dir.fails(6, &[&["--project", &project][..], arguments].concat());
            contains(&message, &[&leftover]);
            assert!(!dir.path(&project).exists());
        }
        dir.ok(&["corpus", "text", "a", "x", "--new-version"]);
        let message = dir.fails(6, &["project", "backup", &project]);
        contains(&message, &[&leftover]);
        let english = dir.fails(6, &["--lang", "en", "project", "backup", &project]);
        contains(&english, &[&leftover]);
        assert_english(&english);
    }
}

#[test]
fn an_unknown_option_says_how_to_write_what_starts_with_a_dash() {
    let dir = Dir::new("opción");
    for (lang, joined) in [("es", "--opción=valor"), ("en", "--option=value")] {
        let message = dir.fails(2, &["--lang", lang, "corpus", "text", "a", "-x"]);
        contains(&message, &["-x", " -- ", joined]);
    }
}
