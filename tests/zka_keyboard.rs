//! El grupo `keyboard`: teclados en sus archivos, sin proyecto.

mod zka_common;
use zka_common::{assert_english, stderr, Dir};
use zka_core::keyboard::{Finger, Function, Keyboard, Legend};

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
    // U13-C añade `abnt2` y la columna de tamaños.
    assert_eq!(
        listed[0],
        "nombre|teclas|desplazamiento|partido|letras|tamaños"
    );
    assert_eq!(listed.len(), 10);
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
            "name|keys|stagger|split|letters|sizes",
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
    contains(&warned, &["‹` dead›", "‹^ dead›", "‹~ dead›"]);
    assert_english(&warned);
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

#[test]
fn a_keyboard_is_shown_as_a_diagram_and_a_table() {
    let dir = Dir::new("ver");
    dir.ok(&["keyboard", "new", "k.json", "--preset", "iso"]);
    let output = dir.run(&["keyboard", "show", "k.json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    let shown = String::from_utf8(output.stdout).unwrap();
    contains(
        &shown,
        &[
            "nombre: iso",
            "teclas: 62",
            "desplazamiento: filas",
            "partido: no",
        ],
    );
    // El esquema, por filas y de izquierda a derecha.
    contains(&shown, &["‹Caps› a s d f g h j k l ñ ‹´ muerta› ç ‹Enter›"]);
    let lines = cells(&shown);
    for row in [
        "tecla|letra|Shift|AltGr|Shift+AltGr|dedo|reposo|x|y",
        "C01|a|A|--|--|LP|LP|2,25|2,5",
        "A03|␠|--|--|--|LT+RT|LT+RT|6,875|4,5",
        "C13|‹Enter›|--|--|--|RP|--|14,375|2",
    ] {
        assert!(lines.iter().any(|line| line == row), "{row}: {shown}");
    }
    let english = dir.ok(&["--lang", "en", "keyboard", "show", "k.json"]);
    contains(
        &english,
        &["name: iso", "keys: 62", "stagger: row", "split: no", "key"],
    );
    contains(
        &cells(&english).join("\n"),
        &["C01|a|A|--|--|LP|LP|2.25|2.5"],
    );
    assert_english(&english.replace(['ñ', 'ç', '´', 'º', '¡', 'Ñ', 'Ç', '¿'], ""));
}

/// Un teclado sin ids de fila, escrito a mano.
const LOOSE: &str = r#"{"format":"ZKA-KEYBOARD","version":1,"name":"suelto",
 "geometry":{"stagger":null,"split":null,"hands":{"left":10,"right":-10},
  "keys":[
   {"id":"K001","x":0.5,"y":0.5,"w":1,"h":1,"angle":0},
   {"id":"K002","x":1.5,"y":0.5,"w":1,"h":1,"angle":0},
   {"id":"K003","x":2.5,"y":0.5,"w":1,"h":1,"angle":0}]},
 "fingering":{"fingers":{"K001":"LP","K003":"LP"},"rest":{}},
 "letters":{"K001":{"text":"a"},"K002":{"text":"a"}}}
"#;

#[test]
fn what_is_missing_in_a_keyboard_is_warned_once_per_matter() {
    let dir = Dir::new("avisos");
    dir.write("k.json", LOOSE);
    let output = dir.run(&["keyboard", "show", "k.json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let shown = String::from_utf8_lossy(&output.stdout).into_owned();
    contains(&shown, &["desconocido", "10 -10"]);
    // Sin ids de fila no hay esquema.
    assert!(!shown.contains("a a ·"), "{shown}");
    let warned = stderr(&output);
    let lines: Vec<&str> = warned.lines().collect();
    assert_eq!(lines.len(), 3, "{warned}");
    contains(lines[0], &["sin dedo", "K002"]);
    contains(lines[1], &["sin reposo", "LP"]);
    contains(lines[2], &["repetidas", "a (K001 K002)"]);
    let output = dir.run(&["--lang", "en", "keyboard", "show", "k.json"]);
    assert_english(&stderr(&output).replace("(K001", ""));
    contains(&String::from_utf8_lossy(&output.stdout), &["unknown"]);
}

#[test]
fn a_keyboard_file_that_cannot_be_read_or_understood_is_told_apart() {
    let dir = Dir::new("ilegible");
    let message = dir.fails(1, &["keyboard", "show", "no está.json"]);
    contains(&message, &["no está.json"]);
    std::fs::create_dir(dir.path("carpeta")).unwrap();
    dir.fails(1, &["keyboard", "show", "carpeta"]);
    for (content, expected) in [
        ("no es JSON".to_owned(), &["línea 1", "JSON"][..]),
        (
            LOOSE.replace("\"version\":1", "\"version\":3"),
            &["versión", "3"],
        ),
        (LOOSE.replace("ZKA-KEYBOARD", "OTRO"), &["OTRO"]),
        (
            LOOSE.replace("\"x\":1.5", "\"x\":\"1.5\""),
            &["geometry.keys[1].x", "tipo"],
        ),
        (
            LOOSE.replace("\"K001\":\"LP\"", "\"K009\":\"LP\""),
            &["K009"],
        ),
        (
            LOOSE.replace("\"rest\":{}", "\"rest\":{\"LR\":\"K001\"}"),
            &["LR", "K001"],
        ),
        ("[".repeat(100_000), &["anidado"]),
        (" ".repeat((4 << 20) + 1), &["4194304"]),
        (
            LOOSE.replace("\"K002\",", "\"k2\","),
            &["id de tecla", "k2"],
        ),
        (LOOSE.replace("\"left\":10", "\"left\":361"), &["360"]),
        (
            LOOSE.replace("\"name\":\"suelto\"", "\"name\":\"\""),
            &["200"],
        ),
        (LOOSE.replace("\"x\":2.5", "\"x\":2000"), &["K003", "x"]),
        (
            LOOSE.replace("\"x\":2.5", "\"x\":2.5,\"x\":1"),
            &["repetido"],
        ),
        (LOOSE.replace("\"text\":\"a\"", "\"label\":\"\""), &["40"]),
    ] {
        dir.write("k.json", &content);
        let message = dir.fails(4, &["keyboard", "show", "k.json"]);
        contains(&message, expected);
        contains(&message, &["k.json"]);
        let english = dir.fails(4, &["--lang", "en", "keyboard", "show", "k.json"]);
        assert_english(&english);
    }
    dir.write("k.json", [0xff, 0xfe]);
    contains(&dir.fails(4, &["keyboard", "show", "k.json"]), &["UTF-8"]);
}

/// Una carpeta con `k.json`, un ISO con letras de España.
fn iso(name: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["keyboard", "new", "k.json", "--preset", "iso"]);
    dir
}

#[test]
fn a_key_is_set_by_its_id_or_by_what_it_writes() {
    let dir = iso("poner");
    let done = dir.ok(&["keyboard", "set", "k.json", "c10", "U+00F1"]);
    contains(&done, &["C10", "ñ"]);
    assert_eq!(board(&dir, "k.json").legend("C10"), Some(&text("ñ")));
    // Por lo que escribe, y lo escrito descompuesto se compone.
    dir.ok(&["keyboard", "set", "k.json", "ñ", "e\u{301}"]);
    assert_eq!(board(&dir, "k.json").legend("C10"), Some(&text("é")));
    dir.ok(&["keyboard", "set", "k.json", "é", "--label", "Mayús fija"]);
    let label = Legend::Label("Mayús fija".to_owned());
    assert_eq!(board(&dir, "k.json").legend("C10"), Some(&label));
    dir.ok(&["keyboard", "set", "k.json", "C10", "--clear"]);
    assert_eq!(board(&dir, "k.json").legend("C10"), None);
    dir.ok(&["keyboard", "set", "k.json", "C10", "--", "-"]);
    assert_eq!(board(&dir, "k.json").legend("C10"), Some(&text("-")));
    // La forma y los dedos no cambian.
    assert_eq!(board(&dir, "k.json").finger("C10"), Some(Finger::Rp));
}

#[test]
fn a_key_that_cannot_be_told_or_set_is_refused_and_the_file_stays() {
    let dir = iso("poner mal");
    let before = std::fs::read(dir.path("k.json")).unwrap();
    // `-` lo escribe B10; después, también C10.
    let message = dir.fails(3, &["keyboard", "set", "k.json", "Z99", "a"]);
    contains(&message, &["Z99"]);
    contains(
        &dir.fails(3, &["keyboard", "set", "k.json", "ß", "a"]),
        &["ß"],
    );
    for (arguments, expected) in [
        (&["C10"][..], &["--label", "--clear"][..]),
        (&["C10", "a", "--clear"], &["--clear"]),
        (&["C10", "a", "--label", "x"], &["--label"]),
        (&["C10", "--label", "x", "--clear"], &["--label"]),
        (&["C10", "ab"], &["una tecla escribe un solo carácter"]),
        (&["C10", ""], &["un solo carácter"]),
        (&["C10", "U+0009"], &["un solo carácter"]),
        (&["C10", "U+D800"], &["U+D800"]),
        (&["C10", "U+110000"], &["U+110000"]),
        (&["C10", "--label", ""], &["40"]),
    ] {
        let arguments = [&["keyboard", "set", "k.json"][..], arguments].concat();
        contains(&dir.fails(2, &arguments), expected);
        let english = [&["--lang", "en"][..], &arguments].concat();
        assert_english(&dir.fails(2, &english));
    }
    assert_eq!(std::fs::read(dir.path("k.json")).unwrap(), before);
    dir.ok(&["keyboard", "set", "k.json", "C10", "--", "-"]);
    let message = dir.fails(2, &["keyboard", "set", "k.json", "--", "-", "a"]);
    contains(&message, &["C10", "B10"]);
    dir.fails(1, &["keyboard", "set", "no.json", "C10", "a"]);
}

#[cfg(unix)]
#[test]
fn rewriting_a_keyboard_keeps_its_permissions_and_follows_its_link() {
    use std::os::unix::fs::PermissionsExt;
    let dir = iso("permisos");
    let private = std::fs::Permissions::from_mode(0o600);
    std::fs::set_permissions(dir.path("k.json"), private).unwrap();
    std::os::unix::fs::symlink("k.json", dir.path("enlace.json")).unwrap();
    dir.ok(&["keyboard", "set", "enlace.json", "C10", "x"]);
    let found = std::fs::metadata(dir.path("k.json")).unwrap();
    assert_eq!(found.permissions().mode() & 0o777, 0o600);
    assert!(dir.path("enlace.json").is_symlink());
    assert_eq!(board(&dir, "k.json").legend("C10"), Some(&text("x")));
}

#[test]
fn swapping_two_keys_moves_only_what_they_wear() {
    let dir = iso("cambiar");
    let done = dir.ok(&["keyboard", "swap", "k.json", "q", "C13"]);
    contains(&done, &["D01", "C13"]);
    let found = board(&dir, "k.json");
    assert_eq!(found.legend("C13"), Some(&text("q")));
    let enter = Legend::Function(Function::Enter);
    assert_eq!(found.legend("D01"), Some(&enter));
    assert_eq!(found.finger("C13"), Some(Finger::Rp));
    assert_eq!(found.finger("D01"), Some(Finger::Lp));
    dir.fails(3, &["keyboard", "swap", "k.json", "q", "Z99"]);
    dir.fails(2, &["keyboard", "swap", "k.json", "q"]);
}

/// Cambia el dedo y devuelve lo que se avisa.
fn finger(dir: &Dir, arguments: &[&str]) -> String {
    let arguments = [&["keyboard", "finger", "k.json"][..], arguments].concat();
    let output = dir.run(&arguments);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    stderr(&output)
}

fn shared(found: &Keyboard, id: &str) -> bool {
    found.keys()[found.position(id).unwrap()].shared_thumb
}

#[test]
fn a_key_changes_finger_and_the_rest_it_was_is_withdrawn_with_a_warning() {
    let dir = iso("dedos");
    // C01 era el reposo de LP; pasa a serlo de LR.
    let warned = finger(&dir, &["a", "lr", "--rest"]);
    let lines: Vec<&str> = warned.lines().collect();
    assert_eq!(lines.len(), 2, "{warned}");
    contains(lines[0], &["C01", "reposo", "LP"]);
    // LR reposaba en C02.
    contains(lines[1], &["C02", "reposo", "LR"]);
    let found = board(&dir, "k.json");
    assert_eq!(found.finger("C01"), Some(Finger::Lr));
    assert_eq!(found.rest(Finger::Lr), Some("C01"));
    assert_eq!(found.rest(Finger::Lp), None);

    // La barra ya es de los dos: darla así no cambia nada.
    assert_eq!(finger(&dir, &["A03", "LT+RT"]), "");
    assert_eq!(
        board(&dir, "k.json").resting("A03"),
        [Finger::Lt, Finger::Rt]
    );

    assert_eq!(finger(&dir, &["C05", "LP"]), "");
    contains(&finger(&dir, &["C03", "--clear"]), &["C03", "LM"]);
    assert_eq!(board(&dir, "k.json").finger("C03"), None);
    assert_eq!(finger(&dir, &["C03", "--clear"]), "");
}

#[test]
fn only_the_thumbs_share_a_key() {
    let dir = iso("pulgares");
    // Al dar la barra solo al pulgar izquierdo, deja de compartirse y el derecho
    // ya no reposa en ella.
    contains(&finger(&dir, &["A03", "LT"]), &["A03", "RT"]);
    let found = board(&dir, "k.json");
    assert_eq!(found.resting("A03"), [Finger::Lt]);
    assert!(!shared(&found, "A03"));
    // Con --shared-thumb se declara compartida, y con --rest reposan los dos.
    assert_eq!(finger(&dir, &["A03", "RT", "--rest", "--shared-thumb"]), "");
    let found = board(&dir, "k.json");
    assert_eq!(found.finger("A03"), Some(Finger::Rt));
    assert_eq!(found.resting("A03"), [Finger::Lt, Finger::Rt]);
    // Un dedo que no es pulgar deja de compartirla.
    contains(&finger(&dir, &["A03", "LP"]), &["LT", "RT"]);
    assert!(!shared(&board(&dir, "k.json"), "A03"));
    finger(&dir, &["A04", "RT", "--shared-thumb"]);
    assert!(shared(&board(&dir, "k.json"), "A04"));
    finger(&dir, &["A04", "--clear"]);
    assert!(!shared(&board(&dir, "k.json"), "A04"));

    let before = std::fs::read(dir.path("k.json")).unwrap();
    for (arguments, expected) in [
        (&["C01", "XX"][..], &["XX", "LP"][..]),
        (&["C01"], &["--clear"]),
        (&["C01", "LP", "--clear"], &["--clear"]),
        (&["C01", "--clear", "--rest"], &["--clear"]),
        (&["C01", "--clear", "--shared-thumb"], &["--clear"]),
        (&["C01", "LP", "--shared-thumb"], &["--shared-thumb", "LT"]),
    ] {
        let arguments = [&["keyboard", "finger", "k.json"][..], arguments].concat();
        contains(&dir.fails(2, &arguments), expected);
        let english = [&["--lang", "en"][..], &arguments].concat();
        assert_english(&dir.fails(2, &english));
    }
    dir.fails(3, &["keyboard", "finger", "k.json", "Z99", "LP"]);
    assert_eq!(std::fs::read(dir.path("k.json")).unwrap(), before);
}

#[test]
fn a_kle_file_is_imported_saying_what_it_holds_and_what_is_missing() {
    let dir = Dir::new("importar");
    dir.write(
        "k.kle",
        r#"[{"name":"De KLE"},["Q",{"w":2},"Tab","!\n1",{"d":true},"x",{"g":true},"y"]]"#,
    );
    let output = dir.run(&["keyboard", "import", "k.kle", "k.json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let done = String::from_utf8_lossy(&output.stdout).into_owned();
    contains(
        &done,
        &[
            "teclas: 3",
            "letras: 2",
            "rótulos: 1",
            "adornos: 1",
            "fantasmas: 1",
            "no conservadas: 0",
        ],
    );
    let warned = stderr(&output);
    assert_eq!(warned.lines().count(), 1, "{warned}");
    contains(&warned, &["dedos"]);
    let found = board(&dir, "k.json");
    assert_eq!(found.name(), "De KLE");
    assert_eq!(found.legend("K001"), Some(&text("q")));

    dir.fails(6, &["keyboard", "import", "k.kle", "k.json"]);
    let output = dir.run(&[
        "--lang",
        "en",
        "keyboard",
        "import",
        "k.kle",
        "k.json",
        "--overwrite",
        "--name",
        "Other",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_english(&stderr(&output));
    assert_english(&String::from_utf8_lossy(&output.stdout));
    assert_eq!(board(&dir, "k.json").name(), "Other");

    dir.fails(2, &["keyboard", "import", "k.kle", "z.json", "--name", ""]);
    dir.fails(1, &["keyboard", "import", "no.kle", "z.json"]);
    for (content, expected) in [
        ("[[", "JSON"),
        (r#"[["a",{"r":1},"b"]]"#, "[0][1]"),
        ("[]", "1000"),
        (r#"[[{"x":1e999},"a"]]"#, "grande"),
    ] {
        dir.write("mal.kle", content);
        let message = dir.fails(4, &["keyboard", "import", "mal.kle", "z.json"]);
        contains(&message, &["mal.kle", expected]);
        assert_english(&dir.fails(
            4,
            &["--lang", "en", "keyboard", "import", "mal.kle", "z.json"],
        ));
    }
    assert!(!dir.path("z.json").exists());
}

#[test]
fn a_keyboard_is_exported_to_kle_or_drawn() {
    let dir = iso("exportar");
    let read = |name: &str| std::fs::read_to_string(dir.path(name)).unwrap();
    let output = dir.run(&["keyboard", "export", "k.json", "kle.json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let warned = stderr(&output);
    // Y las teclas muertas, que el ISO español tiene.
    assert_eq!(warned.lines().count(), 2, "{warned}");
    contains(
        &warned,
        &["dedos", "reposos", "pulgar compartido", "muertas"],
    );
    assert!(read("kle.json").starts_with("[{\"name\":\"iso\"},"));
    dir.ok(&["keyboard", "import", "kle.json", "vuelta.json"]);
    assert_eq!(board(&dir, "vuelta.json").keys().len(), 62);

    assert_eq!(
        dir.run(&["keyboard", "export", "k.json", "d.SVG"]).stderr,
        b""
    );
    assert!(read("d.SVG").starts_with("<svg"));
    assert!(!read("d.SVG").contains(">LP<"));
    dir.ok(&[
        "keyboard",
        "export",
        "k.json",
        "dedos",
        "--format",
        "svg",
        "--with-fingers",
    ]);
    assert!(read("dedos").contains(">LP<"));

    dir.fails(6, &["keyboard", "export", "k.json", "d.SVG"]);
    dir.ok(&["keyboard", "export", "k.json", "d.SVG", "--overwrite"]);
    let before = read("k.json");
    std::fs::hard_link(dir.path("k.json"), dir.path("otro.json")).unwrap();
    for destination in ["k.json", "./k.json", "otro.json"] {
        for more in [&[][..], &["--overwrite"]] {
            let arguments = [&["keyboard", "export", "k.json", destination][..], more].concat();
            contains(&dir.fails(6, &arguments), &["teclado", destination]);
            let english = [&["--lang", "en"][..], &arguments].concat();
            assert_english(&dir.fails(6, &english));
        }
    }
    assert_eq!(read("k.json"), before);
    for arguments in [
        &["x.png"][..],
        &["x"],
        &["x.svg", "--format", "png"],
        &["x.json", "--with-fingers"],
        &["x.svg", "--format", "kle", "--with-fingers"],
    ] {
        let arguments = [&["keyboard", "export", "k.json"][..], arguments].concat();
        let message = dir.fails(2, &arguments);
        assert!(
            message.contains("--format") || message.contains("--with-fingers"),
            "{message}"
        );
        assert_english(&dir.fails(2, &[&["--lang", "en"][..], &arguments].concat()));
    }
    dir.fails(1, &["keyboard", "export", "no.json", "x.svg"]);
    dir.fails(1, &["keyboard", "export", "k.json", "no existe/x.svg"]);
}

#[test]
fn the_help_covers_the_group_and_its_options() {
    let dir = Dir::new("ayuda de teclados");
    let group = dir.ok(&["keyboard"]);
    assert_eq!(dir.ok(&["keyboard", "help"]), group);
    for command in [
        "presets", "new", "show", "set", "swap", "finger", "import", "export",
    ] {
        assert!(group.contains(command), "{command}: {group}");
    }
    assert!(!group.contains("strip-fingerprints"), "{group}");
    let english = dir.ok(&["--lang", "en", "keyboard"]);
    assert!(english.starts_with("Usage:"), "{english}");
    assert_english(&english.replace("es|en", ""));
    for lang in ["es", "en"] {
        let help = dir.ok(&["--lang", lang, "--help"]);
        for word in [
            "keyboard",
            "--preset",
            "--letters",
            "--fingering",
            "--label",
            "--clear",
            "--rest",
            "--shared-thumb",
            "--with-fingers",
        ] {
            assert!(help.contains(word), "{lang} {word}");
        }
    }
    dir.fails(2, &["keyboard", "nothing"]);
}

#[test]
fn a_text_of_more_than_64_code_points_is_a_cut_label() {
    let dir = Dir::new("grafema enorme");
    let marks = "\u{301}".repeat(65535);
    dir.write("k.kle", format!("[[\"q{marks}\"]]"));
    let done = dir.ok(&["keyboard", "import", "k.kle", "k.json"]);
    contains(&done, &["rótulos: 1", "no conservadas: 1"]);
    dir.ok(&["keyboard", "show", "k.json"]);
    let label = Legend::Label(format!("q{}", "\u{301}".repeat(39)));
    assert_eq!(board(&dir, "k.json").legend("K001"), Some(&label));

    // En el formato propio, un error con su sitio.
    let long = format!("q{}", "\u{301}".repeat(64));
    let spoiled = LOOSE.replacen("\"text\":\"a\"", &format!("\"text\":\"{long}\""), 1);
    dir.write("mal.json", spoiled);
    let message = dir.fails(4, &["keyboard", "show", "mal.json"]);
    contains(&message, &["letters.K001"]);
}

/// Cada orden que escribe, con `destination` como archivo escrito.
fn writers(destination: &str) -> [Vec<&str>; 6] {
    [
        vec!["new", destination, "--preset", "iso", "--overwrite"],
        vec!["import", "k.kle", destination, "--overwrite"],
        vec![
            "export",
            "k.json",
            destination,
            "--format",
            "svg",
            "--overwrite",
        ],
        vec!["set", destination, "C01", "x"],
        vec!["swap", destination, "C01", "C02"],
        vec!["finger", destination, "C01", "LR"],
    ]
}

#[test]
fn the_project_and_any_sqlite_database_are_never_replaced() {
    let dir = iso("proyecto a salvo");
    dir.write("k.kle", r#"[["a"]]"#);
    dir.ok(&["project", "init"]);
    dir.ok(&["--project", "otro.zka", "project", "init"]);
    for database in [
        "proyecto de prueba.zka",
        "./proyecto de prueba.zka",
        "otro.zka",
    ] {
        let before = std::fs::read(dir.path(database)).unwrap();
        for order in writers(database) {
            let arguments = [&["keyboard"][..], &order].concat();
            contains(&dir.fails(6, &arguments), &[database]);
            let english = [&["--lang", "en"][..], &arguments].concat();
            assert_english(&dir.fails(6, &english).replace(database, ""));
            assert_eq!(
                std::fs::read(dir.path(database)).unwrap(),
                before,
                "{order:?}"
            );
        }
    }
    // El proyecto elegido no tiene que existir todavía.
    for destination in ["nuevo.zka", "./nuevo.zka", "nuevo.zka-wal"] {
        for order in writers(destination) {
            let arguments = [&["--project", "nuevo.zka", "keyboard"][..], &order].concat();
            contains(&dir.fails(6, &arguments), &[destination]);
            assert!(!dir.path(destination).exists(), "{order:?}");
        }
    }
    let output = dir
        .command()
        .env("ZKA_PROJECT", "de entorno.zka")
        .args(["keyboard", "new", "de entorno.zka", "--preset", "iso"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(6), "{}", stderr(&output));
    assert!(!dir.path("de entorno.zka").exists());
}

#[test]
fn the_name_of_a_kle_file_is_made_valid_with_a_warning() {
    let dir = Dir::new("nombre de KLE");
    let long = "n".repeat(300);
    for (written, expected, warned) in [
        ("a\\tb\\nc", "a b c".to_owned(), true),
        (long.as_str(), "n".repeat(200), true),
        ("", "KLE".to_owned(), false),
        ("Bien", "Bien".to_owned(), false),
    ] {
        dir.write("k.kle", format!(r#"[{{"name":"{written}"}},["a"]]"#));
        let output = dir.run(&["keyboard", "import", "k.kle", "k.json", "--overwrite"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(board(&dir, "k.json").name(), expected);
        let message = stderr(&output);
        assert_eq!(message.contains("nombre"), warned, "{message}");
    }
    // Con `--name`, el del archivo no importa.
    dir.write("k.kle", format!(r#"[{{"name":"{long}"}},["a"]]"#));
    let arguments = [
        "keyboard",
        "import",
        "k.kle",
        "k.json",
        "--overwrite",
        "--name",
        "x",
    ];
    let output = dir.run(&arguments);
    assert!(!stderr(&output).contains("nombre"), "{}", stderr(&output));
    dir.write("k.kle", format!(r#"[{{"name":"{long}"}},["a"]]"#));
    let output = dir.run(&[
        "--lang",
        "en",
        "keyboard",
        "import",
        "k.kle",
        "k.json",
        "--overwrite",
    ]);
    assert!(stderr(&output).contains("name"), "{}", stderr(&output));
    assert_english(&stderr(&output));
}

#[test]
fn a_kle_file_and_a_keyboard_are_told_apart() {
    let dir = iso("confusión");
    dir.ok(&["keyboard", "export", "k.json", "completo.json"]);
    dir.write("crudo.txt", "[\"q\"],\n[{x:1},\"a\"]");
    for kle in ["completo.json", "crudo.txt"] {
        for order in [
            vec!["show", kle],
            vec!["set", kle, "C01", "x"],
            vec!["export", kle, "x.svg"],
        ] {
            let arguments = [&["keyboard"][..], &order].concat();
            let message = dir.fails(4, &arguments);
            contains(
                &message,
                &[kle, "parece un archivo de KLE", "keyboard import"],
            );
            let english = dir.fails(4, &[&["--lang", "en"][..], &arguments].concat());
            contains(&english, &["KLE", "keyboard import"]);
            assert_english(&english.replace(kle, ""));
        }
    }
    let message = dir.fails(4, &["keyboard", "import", "k.json", "x.json"]);
    contains(&message, &["k.json", "ya es un teclado de ZKA"]);
    let english = dir.fails(
        4,
        &["--lang", "en", "keyboard", "import", "k.json", "x.json"],
    );
    contains(&english, &["already a ZKA keyboard"]);
    assert_english(&english);
    assert!(!dir.path("x.json").exists() && !dir.path("x.svg").exists());
}

#[test]
fn an_import_never_replaces_its_own_source() {
    let dir = Dir::new("sobre su fuente");
    dir.write("k.json", r#"[["a"]]"#);
    std::fs::hard_link(dir.path("k.json"), dir.path("otro.json")).unwrap();
    for destination in ["k.json", "./k.json", "otro.json"] {
        for more in [&[][..], &["--overwrite"]] {
            let arguments = [&["keyboard", "import", "k.json", destination][..], more].concat();
            contains(&dir.fails(6, &arguments), &[destination, "KLE"]);
            let english = dir.fails(6, &[&["--lang", "en"][..], &arguments].concat());
            assert_english(&english);
        }
    }
    let kept = std::fs::read_to_string(dir.path("k.json")).unwrap();
    assert_eq!(kept, r#"[["a"]]"#);
}

#[test]
fn a_key_is_also_named_by_the_code_point_it_writes() {
    let dir = iso("por código");
    dir.ok(&["keyboard", "set", "k.json", "U+00F1", "U+003C"]);
    assert_eq!(board(&dir, "k.json").legend("C10"), Some(&text("<")));
    dir.ok(&["keyboard", "swap", "k.json", "U+0071", "U+0077"]);
    assert_eq!(board(&dir, "k.json").legend("D01"), Some(&text("w")));
    contains(&finger(&dir, &["U+0020", "LT"]), &["A03"]);
    contains(
        &dir.fails(3, &["keyboard", "set", "k.json", "U+00DF", "a"]),
        &["U+00DF"],
    );
    contains(
        &dir.fails(2, &["keyboard", "set", "k.json", "U+D800", "a"]),
        &["U+D800"],
    );
}

#[test]
fn moving_a_rest_says_which_key_loses_it() {
    let dir = iso("mover reposo");
    let warned = finger(&dir, &["C05", "LI", "--rest"]);
    assert_eq!(warned.lines().count(), 1, "{warned}");
    contains(&warned, &["C04", "reposo", "LI"]);
    // El mismo reposo en el mismo sitio no cambia nada.
    assert_eq!(finger(&dir, &["C05", "LI", "--rest"]), "");
    let arguments = [
        "--lang", "en", "keyboard", "finger", "k.json", "C04", "LI", "--rest",
    ];
    let message = stderr(&dir.run(&arguments));
    contains(&message, &["C05", "LI"]);
    assert_english(&message);
}
