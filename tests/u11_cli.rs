//! U11-A: la consola con niveles, capas y funciones.

mod u10_common;
mod zka_common;
use u10_common::{geometry, key};
use zka_common::{assert_english, stderr, Dir};
use zka_core::keyboard::{Function, Keyboard, Legend, Level, Slot};

fn board(dir: &Dir, name: &str) -> Keyboard {
    Keyboard::from_json(&std::fs::read(dir.path(name)).unwrap()).unwrap()
}

fn text(value: &str) -> Legend {
    Legend::Text(value.to_owned())
}

/// Una carpeta con `k.json`, de ese preset con letras de España.
fn with(preset: &str, name: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["keyboard", "new", "k.json", "--preset", preset]);
    dir
}

const SHIFT: Slot = Slot::base(Level::Shift);
const ALTGR: Slot = Slot::base(Level::AltGr);

#[test]
fn a_key_is_named_by_what_it_writes_on_plain_first_and_then_anywhere() {
    let dir = with("iso", "buscar");
    // `€` solo está en AltGr de la e; `A`, en la mayúscula implícita.
    dir.ok(&["keyboard", "set", "k.json", "€", "x"]);
    assert_eq!(board(&dir, "k.json").legend("D03"), Some(&text("x")));
    dir.ok(&["keyboard", "set", "k.json", "A", "y"]);
    assert_eq!(board(&dir, "k.json").legend("C01"), Some(&text("y")));
    // `_` solo está en un sitio; `/`, en la base de ninguna.
    let done = dir.ok(&["keyboard", "swap", "k.json", "_", "/"]);
    assert!(done.contains("B10") && done.contains("E07"), "{done}");
    // En plain manda plain: `<` está en B00.
    let message = dir.fails(3, &["keyboard", "set", "k.json", "ß", "a"]);
    assert!(message.contains('ß'), "{message}");
}

#[test]
fn set_takes_a_level_a_layer_a_dead_key_or_a_function() {
    let dir = with("iso", "poner");
    let set =
        |arguments: &[&str]| dir.ok(&[&["keyboard", "set", "k.json"][..], arguments].concat());
    let done = set(&["C01", "@", "--level", "altgr"]);
    assert!(done.contains("C01") && done.contains('@'), "{done}");
    assert_eq!(
        board(&dir, "k.json").explicit("C01", ALTGR),
        Some(&text("@"))
    );
    // `--layer base` es la base.
    set(&[
        "C01", "--label", "Fn", "--level", "shift", "--layer", "base",
    ]);
    let label = Legend::Label("Fn".to_owned());
    assert_eq!(board(&dir, "k.json").explicit("C01", SHIFT), Some(&label));
    let done = set(&["C10", "--dead", "~", "--level", "shift"]);
    assert!(done.contains("‹~ muerta›"), "{done}");
    // Vaciar un nivel con mayúscula la anula.
    set(&["C02", "--clear", "--level", "shift"]);
    assert!(board(&dir, "k.json").is_silenced("C02", SHIFT));
    for (name, function) in [
        ("shift", Function::Shift),
        ("altgr", Function::AltGr),
        ("caps", Function::Caps),
        ("enter", Function::Enter),
    ] {
        set(&["A00", "--function", name]);
        let found = board(&dir, "k.json");
        assert_eq!(found.legend("A00"), Some(&Legend::Function(function)));
    }
    // Una capa nueva se dice, al activarla o al poner algo en ella, una vez.
    let done = set(&["A01", "--hold-layer", "signos"]);
    assert!(done.contains("capa creada: signos"), "{done}");
    let done = set(&["C01", "1", "--layer", "signos"]);
    assert!(done.contains("C01 (signos) 1"), "{done}");
    assert!(!done.contains("capa creada"), "{done}");
    let done = set(&["C01", "2", "--layer", "otra", "--level", "shift-altgr"]);
    assert!(done.contains("capa creada: otra"), "{done}");
    let on = Slot::on("otra", Level::ShiftAltGr);
    assert_eq!(board(&dir, "k.json").explicit("C01", on), Some(&text("2")));
    let english = set(&["C01", "3", "--layer", "nueva", "--lang", "en"]);
    assert!(english.contains("layer created: nueva"), "{english}");
    assert_english(&english);
}

#[test]
fn a_wrong_way_of_setting_a_level_is_refused_and_the_file_stays() {
    let dir = with("iso", "poner mal");
    let before = std::fs::read(dir.path("k.json")).unwrap();
    for (arguments, expected) in [
        (&["C10", "a", "--dead", "´"][..], "--dead"),
        (&["C10", "--dead", "´", "--clear"], "--dead"),
        (
            &["C10", "--function", "enter", "--hold-layer", "a"],
            "--function",
        ),
        (&["C10", "--dead", "a"], "´"),
        (&["C10", "--dead", "´´"], "´"),
        (&["C10", "--function", "layer"], "shift"),
        (&["C10", "a", "--level", "mayus"], "shift-altgr"),
        (&["C10", "a", "--layer", "Signos"], "Signos"),
        (&["C10", "--hold-layer", "base"], "base"),
        (&["E01", "--function", "shift"], "vacíalo"),
        (
            &["E01", "--function", "shift", "--level", "shift"],
            "base/plain",
        ),
        (&["E01", "--hold-layer", "a", "--layer", "b"], "base/plain"),
        (&["B99", "a", "--level", "altgr"], "vacíalo"),
    ] {
        let arguments = [&["keyboard", "set", "k.json"][..], arguments].concat();
        let message = dir.fails(2, &arguments);
        assert!(message.contains(expected), "{arguments:?}: {message}");
        let english = [&["--lang", "en"][..], &arguments].concat();
        let message = dir.fails(2, &english);
        assert_english(&message.replace(['´', '`'], ""));
    }
    assert_eq!(std::fs::read(dir.path("k.json")).unwrap(), before);
}

#[test]
fn swap_moves_a_layer_or_one_level() {
    let dir = with("corne", "intercambiar");
    let swap =
        |arguments: &[&str]| dir.ok(&[&["keyboard", "swap", "k.json"][..], arguments].concat());
    let on = |level| Slot::on("signos", level);
    let done = swap(&["D01", "D02", "--layer", "signos"]);
    assert!(done.contains("D01 (signos) 2, D02 (signos) 1"), "{done}");
    let found = board(&dir, "k.json");
    assert_eq!(found.explicit("D01", on(Level::Plain)), Some(&text("2")));
    assert_eq!(found.legend("D01"), Some(&text("q")));
    let done = swap(&["C01", "C02", "--layer", "signos", "--level", "shift"]);
    assert!(done.contains("C02 (signos shift) |"), "{done}");
    let found = board(&dir, "k.json");
    assert_eq!(found.explicit("C02", on(Level::Shift)), Some(&text("|")));
    assert_eq!(found.explicit("C02", on(Level::Plain)), Some(&text("#")));
    let done = swap(&["D01", "D02", "--level", "shift"]);
    assert!(done.contains("D01 (shift) W, D02 (shift) Q"), "{done}");
    let before = std::fs::read(dir.path("k.json")).unwrap();
    for arguments in [
        &["D01", "B00", "--layer", "signos"][..],
        &["D01", "D02", "--layer", "No"],
        &["D01", "D02", "--level", "no"],
    ] {
        dir.fails(
            2,
            &[&["keyboard", "swap", "k.json"][..], arguments].concat(),
        );
    }
    assert_eq!(std::fs::read(dir.path("k.json")).unwrap(), before);
}

#[test]
fn export_takes_a_layer_and_kle_warns_of_the_others() {
    let dir = with("corne", "exportar");
    let read = |name: &str| std::fs::read_to_string(dir.path(name)).unwrap();
    let output = dir.run(&["keyboard", "export", "k.json", "base.json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let warned = stderr(&output);
    assert!(
        warned.contains("capas") && warned.contains("--layer"),
        "{warned}"
    );
    let output = dir.run(&["--lang", "en", "keyboard", "export", "k.json", "en.json"]);
    assert_english(&stderr(&output));
    let output = dir.run(&[
        "keyboard",
        "export",
        "k.json",
        "capa.json",
        "--layer",
        "signos",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!stderr(&output).contains("--layer"), "{}", stderr(&output));
    assert!(
        read("capa.json").contains("\">\\n<\""),
        "{}",
        read("capa.json")
    );
    dir.ok(&[
        "keyboard", "export", "k.json", "capa.svg", "--layer", "signos",
    ]);
    assert!(read("capa.svg").contains(">7</text>"));
    dir.ok(&[
        "keyboard", "export", "k.json", "base.svg", "--layer", "base",
    ]);
    assert!(!read("base.svg").contains(">7</text>"));
    let arguments = ["keyboard", "export", "k.json", "no.svg", "--layer", "otra"];
    let message = dir.fails(3, &arguments);
    assert!(message.contains("otra"), "{message}");
    assert_english(
        &dir.fails(3, &[&["--lang", "en"][..], &arguments].concat())
            .replace("otra", ""),
    );
    assert!(!dir.path("no.svg").exists());
}

#[test]
fn an_import_says_how_many_labels_became_functions() {
    let dir = Dir::new("funciones de KLE");
    dir.write("k.kle", r#"[["Shift","Enter","a"]]"#);
    let done = dir.ok(&["keyboard", "import", "k.kle", "k.json"]);
    assert!(
        done.contains("letras: 1, rótulos: 0, funciones: 2"),
        "{done}"
    );
    let done = dir.ok(&[
        "--lang",
        "en",
        "keyboard",
        "import",
        "k.kle",
        "k.json",
        "--overwrite",
    ]);
    assert!(done.contains("functions: 2"), "{done}");
}

/// Las filas de una tabla alineada, con las columnas unidas por `|`.
fn cells(table: &str) -> Vec<String> {
    table
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join("|"))
        .collect()
}

fn has(lines: &[String], row: &str) {
    assert!(lines.iter().any(|line| line == row), "{row}: {lines:#?}");
}

#[test]
fn show_has_a_column_per_level_and_a_table_per_layer() {
    let dir = with("corne", "ver");
    let output = dir.run(&["keyboard", "show", "k.json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    let lines = cells(&String::from_utf8(output.stdout).unwrap());
    has(
        &lines,
        "tecla|letra|Shift|AltGr|Shift+AltGr|dedo|reposo|x|y",
    );
    // La mayúscula implícita se ve.
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("C01|a|A|--|--|LP|")),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|line| line.starts_with("LT3|‹signos›|")),
        "{lines:#?}"
    );
    has(&lines, "capa|signos");
    // El esquema y la tabla de la capa, solo con las teclas que llevan algo.
    has(&lines, "1|2|3|4|5|6|7|8|9|0");
    has(&lines, "<|[|]|*|\"|'|¿|?|¡|!");
    has(&lines, "tecla|letra|Shift|AltGr|Shift+AltGr");
    has(&lines, "D05|5|·|--|--");
    has(&lines, "C02|#|ç|--|--");
    assert!(
        !lines
            .iter()
            .any(|line| line.starts_with("RT3|") && line.len() < 12),
        "{lines:#?}"
    );
    let english = dir.ok(&["--lang", "en", "keyboard", "show", "k.json"]);
    assert!(english.contains("layer signos"), "{english}");
    assert!(english.contains("‹´ dead›"), "{english}");
}

#[test]
fn show_warns_of_a_layer_nothing_activates_and_of_old_function_labels() {
    let dir = with("iso", "avisos");
    dir.ok(&["keyboard", "set", "k.json", "C01", "1", "--layer", "sola"]);
    let warned = stderr(&dir.run(&["keyboard", "show", "k.json"]));
    assert_eq!(warned.lines().count(), 1, "{warned}");
    assert!(
        warned.contains("sola") && warned.contains("--hold-layer"),
        "{warned}"
    );
    let english = stderr(&dir.run(&["--lang", "en", "keyboard", "show", "k.json"]));
    assert_english(&english.replace("sola", ""));

    let old = r#"{"format":"ZKA-KEYBOARD","version":1,"name":"viejo",
 "geometry":{"stagger":null,"split":null,"hands":{"left":0,"right":0},
  "keys":[
   {"id":"K001","x":0.5,"y":0.5,"w":1,"h":1,"angle":0},
   {"id":"K002","x":1.5,"y":0.5,"w":1,"h":1,"angle":0},
   {"id":"K003","x":2.5,"y":0.5,"w":1,"h":1,"angle":0}]},
 "fingering":{"fingers":{},"rest":{}},
 "letters":{"K001":{"label":"Shift"},"K002":{"label":"Caps"},"K003":{"label":"Tab"}}}
"#;
    dir.write("v.json", old);
    let warned = stderr(&dir.run(&["keyboard", "show", "v.json"]));
    assert!(
        warned.contains("versión 1") && warned.contains("--function"),
        "{warned}"
    );
    assert!(
        warned.contains("K001 K002") && !warned.contains("K003"),
        "{warned}"
    );
    let english = stderr(&dir.run(&["--lang", "en", "keyboard", "show", "v.json"]));
    assert_english(&english);
    // En la 2 se siguen avisando, sin hablar de versiones.
    dir.ok(&["keyboard", "set", "v.json", "K003", "--label", "Tab"]);
    let warned = stderr(&dir.run(&["keyboard", "show", "v.json"]));
    assert!(warned.contains("--function"), "{warned}");
    assert!(!warned.contains("versión 1"), "{warned}");
}

#[test]
fn a_keyboard_that_could_not_be_read_again_is_not_written() {
    let dir = Dir::new("demasiado grande");
    let keys = (0..1000).map(|at| key(&format!("K{at:04}"), 0.0, 0.0));
    let mut found = Keyboard::new("n", geometry(keys.collect())).unwrap();
    let label = Legend::Label("😀".repeat(40));
    // Cuatro niveles de la base y de ocho capas.
    let layers = ["a", "b", "c", "d", "e", "f", "g", "h"].map(Some);
    let layers = std::iter::once(None).chain(layers);
    let mut free = layers.flat_map(|layer| {
        Level::ALL.into_iter().flat_map(move |level| {
            (0..1000).map(move |at| (format!("K{at:04}"), Slot { layer, level }))
        })
    });
    let limit = 4 << 20;
    let mut fill = |found: &mut Keyboard, count: usize| {
        for (id, slot) in free.by_ref().take(count) {
            found.set_slot(&id, slot, Some(label.clone())).unwrap();
        }
    };
    fill(&mut found, 20_000);
    while found.to_json().len() + 200 < limit {
        let count = (limit - found.to_json().len()) / 210;
        fill(&mut found, count.max(1));
    }
    let written = found.to_json();
    assert!(written.len() <= limit);
    dir.write("k.json", &written);
    let long = "😀".repeat(40);
    let arguments = [
        "keyboard",
        "set",
        "k.json",
        "K0999",
        "--label",
        &long,
        "--layer",
        "h",
        "--level",
        "shift-altgr",
    ];
    let message = dir.fails(2, &arguments);
    assert!(message.contains("4 MiB"), "{message}");
    assert_english(&dir.fails(2, &[&["--lang", "en"][..], &arguments].concat()));
    assert_eq!(
        std::fs::read_to_string(dir.path("k.json")).unwrap(),
        written
    );
}

#[test]
fn the_help_names_the_new_options() {
    let dir = Dir::new("ayuda U11");
    for lang in ["es", "en"] {
        let help = dir.ok(&["--lang", lang, "--help"]);
        for word in [
            "--level plain|shift|altgr|shift-altgr",
            "--layer",
            "--dead",
            "--function shift|altgr|caps|enter",
            "--hold-layer",
        ] {
            assert!(help.contains(word), "{lang} {word}");
        }
        let group = dir.ok(&["--lang", lang, "keyboard"]);
        for word in ["--dead", "--function", "--hold-layer", "--level", "--layer"] {
            assert!(group.contains(word), "{lang} {word}: {group}");
        }
    }
}
