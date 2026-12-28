//! El grupo `keyboard`: teclados en sus archivos, sin proyecto.

mod zka_common;
use zka_common::{assert_english, stderr, Dir};
use zka_core::keyboard::{Finger, Keyboard, Legend};

fn board(dir: &Dir, name: &str) -> Keyboard {
    Keyboard::from_json(&std::fs::read(dir.path(name)).unwrap()).unwrap()
}

fn text(value: &str) -> Legend {
    Legend::Text(value.to_owned())
}

fn contains(message: &str, expected: &[&str]) {
    for part in expected {
        assert!(message.contains(part), "{part}: {message}");
    }
}

/// Las filas de una tabla alineada, con las columnas unidas por `|`.
fn cells(table: &str) -> Vec<String> {
    table
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join("|"))
        .collect()
}

#[test]
fn the_presets_are_listed_without_a_project() {
    let dir = Dir::new("de fábrica");
    let listed = cells(&dir.ok(&["keyboard", "presets"]));
    assert_eq!(listed[0], "nombre|teclas|desplazamiento|partido|letras");
    assert_eq!(listed.len(), 9);
    contains(
        &listed.join("\n"),
        &["ansi|61|filas|no|us", "iso|62|filas|no|spanish"],
    );
    contains(
        &listed.join("\n"),
        &[
            "jis|65|filas|no|japanese",
            "ortho4x12|48|ninguno|no|spanish",
        ],
    );
    contains(
        &listed.join("\n"),
        &[
            "corne|42|columnas|sí|spanish",
            "ergodox|76|columnas|sí|spanish",
        ],
    );
    let english = dir.ok(&["--lang", "en", "keyboard", "presets"]);
    assert_english(&english);
    contains(
        &cells(&english).join("\n"),
        &[
            "name|keys|stagger|split|letters",
            "sofle|58|column|yes|spanish",
        ],
    );
    assert!(!dir.path("proyecto de prueba.zka").exists());
}

#[test]
fn a_keyboard_file_is_made_from_a_preset() {
    let dir = Dir::new("nuevo");
    let done = dir.run(&["keyboard", "new", "mío ñ.json", "--preset", "iso"]);
    assert_eq!(done.status.code(), Some(0), "{}", stderr(&done));
    assert_eq!(stderr(&done), "");
    contains(
        &String::from_utf8_lossy(&done.stdout),
        &["mío ñ.json", "62"],
    );
    let found = board(&dir, "mío ñ.json");
    assert_eq!(found.name(), "iso");
    assert_eq!(found.legend("C10"), Some(&text("ñ")));
    assert_eq!(found.finger("B01"), Some(Finger::Lp));

    // No se reemplaza sin pedirlo.
    let before = std::fs::read(dir.path("mío ñ.json")).unwrap();
    let message = dir.fails(6, &["keyboard", "new", "mío ñ.json", "--preset", "ansi"]);
    contains(&message, &["mío ñ.json", "--overwrite"]);
    assert_eq!(std::fs::read(dir.path("mío ñ.json")).unwrap(), before);
    let arguments = [
        "keyboard",
        "new",
        "mío ñ.json",
        "--preset",
        "ansi",
        "--fingering",
        "symmetric",
        "--letters",
        "spanish",
        "--name",
        "Mi ANSI",
        "--overwrite",
    ];
    let done = dir.run(&arguments);
    assert_eq!(done.status.code(), Some(0), "{}", stderr(&done));
    // Un solo aviso con lo que no cabe.
    let warned = stderr(&done);
    assert_eq!(warned.lines().count(), 1, "{warned}");
    contains(&warned, &["sin sitio", "<"]);
    let found = board(&dir, "mío ñ.json");
    assert_eq!(found.name(), "Mi ANSI");
    assert_eq!(found.finger("B01"), Some(Finger::Lr));

    let done = dir.run(&[
        "--lang", "en", "keyboard", "new", "f.json", "--preset", "ferris",
    ]);
    let warned = stderr(&done);
    assert_eq!(warned.lines().count(), 1, "{warned}");
    contains(&warned, &["º", "‹`›"]);
    assert_english(&warned.replace(['º', '¡', 'ç', '´'], ""));
    dir.ok(&[
        "keyboard",
        "new",
        "v.json",
        "--preset",
        "corne",
        "--letters",
        "none",
    ]);
    assert_eq!(board(&dir, "v.json").legend("D01"), None);
}

#[test]
fn a_wrong_way_of_asking_for_a_new_keyboard_is_a_usage_error() {
    let dir = Dir::new("nuevo mal");
    for (arguments, expected) in [
        (&["x.json"][..], &["--preset"][..]),
        (&["x.json", "--preset", "dvorak"], &["--preset", "corne"]),
        (
            &["x.json", "--preset", "iso", "--letters", "fr"],
            &["--letters", "japanese"],
        ),
        (
            &["x.json", "--preset", "iso", "--fingering", "x"],
            &["--fingering", "symmetric"],
        ),
        (
            &["x.json", "--preset", "corne", "--fingering", "symmetric"],
            &["ansi"],
        ),
        (&["x.json", "--preset", "iso", "--name", ""], &["200"]),
        (&["x.json", "--preset", "iso", "--plain"], &["--plain"]),
        (&["--preset", "iso"], &["zka --help"]),
    ] {
        let arguments = [&["keyboard", "new"][..], arguments].concat();
        contains(&dir.fails(2, &arguments), expected);
        let english = [&["--lang", "en"][..], &arguments].concat();
        assert_english(&dir.fails(2, &english));
    }
    assert!(!dir.path("x.json").exists());
    dir.fails(
        1,
        &["keyboard", "new", "no existe/x.json", "--preset", "iso"],
    );
}
