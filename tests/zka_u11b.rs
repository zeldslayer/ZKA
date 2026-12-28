//! Correcciones de la revisión de U11 (`docs/ENCARGO-U11B.md`).

mod zka_common;
use zka_common::{assert_english, stderr, Dir};

/// Una carpeta con `k.json`, de ese preset con letras de España.
fn with(preset: &str, name: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["keyboard", "new", "k.json", "--preset", preset]);
    dir
}

/// Las filas con las columnas unidas por `|`.
fn cells(output: &str) -> Vec<String> {
    output
        .lines()
        .map(|line| {
            let cells = line.split("  ").map(str::trim);
            let cells: Vec<&str> = cells.filter(|cell| !cell.is_empty()).collect();
            cells.join("|")
        })
        .collect()
}

#[test]
fn what_is_empty_is_two_hyphens_and_a_dot_is_a_character() {
    let dir = with("iso", "vacio");
    dir.ok(&["keyboard", "set", "k.json", "C01", "·"]);
    let shown = dir.ok(&["keyboard", "show", "k.json"]);
    let lines = cells(&shown);
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("C01|·|--|--|--|LP|LP|")),
        "{shown}"
    );
    assert!(lines.iter().any(|line| line.starts_with("C13|‹Enter›|--|")));
    let done = dir.ok(&["keyboard", "set", "k.json", "C02", "--clear"]);
    assert!(done.contains("C02 --"), "{done}");
    let done = dir.ok(&["keyboard", "swap", "k.json", "C02", "C03"]);
    assert!(done.contains("C03 --") && !done.contains('·'), "{done}");
    let done = dir.ok(&["keyboard", "finger", "k.json", "C02", "--clear"]);
    assert!(done.contains("C02 --"), "{done}");
    // En el esquema, una tecla sin nada.
    assert!(shown.contains("‹Caps› · s d"), "{shown}");
    let after = dir.ok(&["keyboard", "show", "k.json"]);
    assert!(after.contains("‹Caps› · d -- f"), "{after}");
}

#[test]
fn swapping_one_level_exchanges_what_each_key_does_there() {
    let dir = with("iso", "nivel");
    let row = |id: &str| {
        let shown = cells(&dir.ok(&["keyboard", "show", "k.json"]));
        let found = shown.into_iter().find(|line| line.starts_with(id));
        found.unwrap_or_else(|| panic!("{id}"))
    };
    let swap = |one: &str, other: &str| {
        dir.ok(&["keyboard", "swap", "k.json", one, other, "--level", "shift"])
    };
    // Las mayúsculas implícitas también se intercambian, y vuelven a serlo.
    let before = std::fs::read_to_string(dir.path("k.json")).unwrap();
    swap("C01", "C02");
    assert!(row("C01").starts_with("C01|a|S|"), "{}", row("C01"));
    assert!(row("C02").starts_with("C02|s|A|"), "{}", row("C02"));
    swap("C01", "C02");
    assert_eq!(std::fs::read_to_string(dir.path("k.json")).unwrap(), before);
    swap("E01", "C01");
    assert!(row("E01").starts_with("E01|1|A|"), "{}", row("E01"));
    assert!(row("C01").starts_with("C01|a|!|"), "{}", row("C01"));
    // En `plain`, la mayúscula implícita va con su letra.
    dir.ok(&[
        "keyboard", "swap", "k.json", "C02", "C03", "--level", "plain",
    ]);
    assert!(row("C02").starts_with("C02|d|D|"), "{}", row("C02"));
    assert!(row("C03").starts_with("C03|s|S|"), "{}", row("C03"));
    // Vacío por vacío no cambia nada, y se dice.
    let before = std::fs::read_to_string(dir.path("k.json")).unwrap();
    let done = dir.ok(&[
        "keyboard", "swap", "k.json", "B99", "B11", "--level", "altgr",
    ]);
    assert!(done.contains("no cambia nada"), "{done}");
    let english = dir.ok(&[
        "--lang", "en", "keyboard", "swap", "k.json", "B99", "B11", "--level", "altgr",
    ]);
    assert_english(&english);
    assert_eq!(std::fs::read_to_string(dir.path("k.json")).unwrap(), before);
}

#[test]
fn a_layer_that_does_not_exist_is_said_with_those_that_do() {
    let dir = with("corne", "capa");
    for arguments in [
        &[
            "keyboard", "swap", "k.json", "D01", "D02", "--layer", "nada",
        ][..],
        &["keyboard", "export", "k.json", "o.svg", "--layer", "nada"],
    ] {
        let message = dir.fails(3, arguments);
        assert!(
            message.contains("nada") && message.contains("signos"),
            "{message}"
        );
    }
    let message = dir.fails(
        3,
        &[
            "--lang", "en", "keyboard", "swap", "k.json", "D01", "D02", "--layer", "x",
        ],
    );
    assert_english(&message.replace("signos", ""));
    // Sin ninguna capa, se dice.
    let plain = with("iso", "sin-capas");
    let message = plain.fails(3, &["keyboard", "swap", "k.json", "q", "w", "--layer", "x"]);
    assert!(message.contains("no tiene capas"), "{message}");
    // `set` la sigue creando.
    dir.ok(&["keyboard", "set", "k.json", "D01", "1", "--layer", "nada"]);
}

/// Un teclado de la versión 1: dos rótulos que nombran funciones y una tecla.
const OLD: &str = r#"{"format":"ZKA-KEYBOARD","version":1,"name":"viejo",
 "geometry":{"stagger":null,"split":null,"hands":{"left":0,"right":0},
  "keys":[
   {"id":"K001","x":0.5,"y":0.5,"w":1,"h":1,"angle":0},
   {"id":"K002","x":1.5,"y":0.5,"w":1,"h":1,"angle":0},
   {"id":"K003","x":2.5,"y":0.5,"w":1,"h":1,"angle":0}]},
 "fingering":{"fingers":{"K003":"LP"},"rest":{}},
 "letters":{"K001":{"label":"Shift"},"K002":{"label":"caps"},"K003":{"text":"a"}}}
"#;

#[test]
fn rewriting_version_one_is_told_once_and_idle_function_labels_always() {
    let dir = Dir::new("version");
    let warned = |arguments: &[&str]| {
        let output = dir.run(arguments);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        stderr(&output)
    };
    for arguments in [
        &["keyboard", "set", "v.json", "K003", "b"][..],
        &["keyboard", "swap", "v.json", "K003", "K001"],
        &["keyboard", "finger", "v.json", "K003", "LR"],
    ] {
        dir.write("v.json", OLD);
        let first = warned(arguments);
        assert!(
            first.contains("versión 1") && first.contains("anterior"),
            "{first}"
        );
        assert!(!warned(arguments).contains("anterior"), "{arguments:?}");
    }
    dir.write("v.json", OLD);
    let english = warned(&["--lang", "en", "keyboard", "set", "v.json", "K003", "b"]);
    assert_english(&english);
    // Ya en la versión 2, los rótulos se siguen avisando.
    let shown = warned(&["keyboard", "show", "v.json"]);
    assert!(
        shown.contains("K001 K002") && shown.contains("--function"),
        "{shown}"
    );
    assert!(!shown.contains("versión 1"), "{shown}");
    dir.ok(&["corpus", "text", "c", "bbb"]);
    let analysed = dir.ok(&["keyboard", "analyze", "v.json", "c"]);
    assert!(analysed.contains("K001 K002"), "{analysed}");
    // Con una tecla que ya hace de Shift, ese rótulo no se avisa.
    dir.ok(&["keyboard", "set", "v.json", "K001", "--function", "shift"]);
    let shown = warned(&["keyboard", "show", "v.json"]);
    assert!(
        shown.contains("K002") && !shown.contains("K001 K002"),
        "{shown}"
    );
}

#[test]
fn an_analysis_says_how_its_target_was_counted() {
    let dir = with("iso", "reglas");
    dir.ok(&["corpus", "text", "c", "a-b c", "--remove", "-"]);
    dir.ok(&["corpus", "text", "d", "abc"]);
    let analyze = |target: &str| {
        let report = format!("{}.html", target.replace(':', "-"));
        let said = dir.ok(&["keyboard", "analyze", "k.json", target, "--report", &report]);
        let written = std::fs::read_to_string(dir.path(&report)).unwrap();
        (said, written)
    };
    let (said, written) = analyze("c");
    for output in [&said, &written] {
        assert!(output.contains("eliminar U+002D"), "{output}");
        assert!(output.contains("no está en ninguna cifra"), "{output}");
        assert!(output.contains("De todo lo contado"), "{output}");
        assert!(!output.contains("Del texto entero"), "{output}");
    }
    let (said, _) = analyze("d");
    assert!(said
        .lines()
        .any(|line| line.starts_with("Reglas") && line.ends_with("ninguna")));
    assert!(!said.contains("no está en ninguna cifra"), "{said}");
    // Un compuesto, las de sus componentes.
    dir.ok(&[
        "compose",
        "mix",
        "m",
        "c=1",
        "d=1",
        "--allow-different-rules",
    ]);
    let (said, _) = analyze("compose:m");
    assert!(
        said.contains("distintas") && said.contains("c@1: eliminar U+002D"),
        "{said}"
    );
    let english = dir.ok(&["--lang", "en", "keyboard", "analyze", "k.json", "c"]);
    assert!(english.contains("remove U+002D") && english.contains("Of everything counted"));
}

#[test]
fn a_warning_with_no_keys_to_name_has_no_list() {
    let dir = with("iso", "sin-lista");
    // Sin pares no se sabe cómo caen las rachas: no hay pulsaciones que decir.
    dir.ok(&["corpus", "text", "c", "AB c d", "--families", "n1"]);
    let said = dir.ok(&["keyboard", "analyze", "k.json", "c", "--caps-lock"]);
    assert!(!said.contains("()"), "{said}");
    assert!(said.contains("comparten los pulgares"), "{said}");
}

#[test]
fn the_console_states_the_assumptions_in_one_line() {
    let dir = with("iso", "supuestos");
    dir.ok(&["corpus", "text", "c", "Hola"]);
    let said = dir.ok(&["keyboard", "analyze", "k.json", "c"]);
    let line = said
        .lines()
        .find(|line| line.starts_with("Supuestos:"))
        .unwrap();
    for stated in [
        "Shift en cada carácter",
        "dedo fijo",
        "orden de los modificadores",
    ] {
        assert!(line.contains(stated), "{stated}: {line}");
    }
    let english = dir.ok(&["--lang", "en", "keyboard", "analyze", "k.json", "c"]);
    assert!(english.lines().any(|line| line.starts_with("Assumptions:")));
}

#[test]
fn the_balance_of_the_thumb_policy_is_marked() {
    let dir = with("iso", "equilibrio");
    dir.ok(&["corpus", "text", "c", "a b"]);
    let marked = |options: &[&str]| -> Vec<String> {
        let arguments = [&["keyboard", "analyze", "k.json", "c"][..], options].concat();
        let rows = cells(&dir.ok(&arguments)).into_iter();
        let hands = rows.filter(|row| row.starts_with("Mano ") && row.contains("(equilibrio)"));
        hands
            .map(|row| row.split('|').next().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        marked(&[]),
        [
            "Mano izquierda, con pulgar (equilibrio)",
            "Mano derecha, con pulgar (equilibrio)"
        ]
    );
    assert_eq!(
        marked(&["--thumbs", "exclude"]),
        [
            "Mano izquierda, sin pulgares (equilibrio)",
            "Mano derecha, sin pulgares (equilibrio)"
        ]
    );
    let english = dir.ok(&["--lang", "en", "keyboard", "analyze", "k.json", "c"]);
    assert!(
        english.contains("Left hand, with thumb (balance)"),
        "{english}"
    );
}

#[test]
fn the_list_of_what_is_missing_gives_its_share_and_why() {
    let dir = with("iso", "causas");
    dir.ok(&["corpus", "text", "c", "aa§§a€"]);
    dir.ok(&["keyboard", "finger", "k.json", "D03", "--clear"]);
    let said = cells(&dir.ok(&["keyboard", "analyze", "k.json", "c"]));
    for row in [
        "Grafema|Veces|% de lo contado|Por qué",
        "§|2|33,33 %|no está en el teclado",
        "€|1|16,67 %|en una tecla sin dedo",
    ] {
        assert!(said.iter().any(|line| line == row), "{row}: {said:#?}");
    }
    // En una mezcla no hay veces: queda la parte.
    dir.ok(&["corpus", "text", "d", "§a"]);
    dir.ok(&["compose", "mix", "m", "c=1", "d=1"]);
    let said = cells(&dir.ok(&["keyboard", "analyze", "k.json", "compose:m"]));
    assert!(
        said.iter()
            .any(|line| line == "§|—|41,67 %|no está en el teclado"),
        "{said:#?}"
    );
    let english = dir.ok(&["--lang", "en", "keyboard", "analyze", "k.json", "c"]);
    assert!(english.contains("not on the keyboard") && english.contains("% of what was counted"));
}

#[test]
fn a_chosen_key_is_named_as_in_the_other_orders() {
    let dir = with("iso", "elegir");
    dir.ok(&["corpus", "text", "c", "aé="]);
    let analyze = |key: &str| {
        let arguments = ["keyboard", "analyze", "k.json", "c", "--key", key];
        cells(&dir.ok(&arguments))
    };
    // Por su id o por lo que escribe; con tecla muerta, la de la base.
    for (key, shown) in [
        ("a=c01", "a=C01"),
        ("é=e", "é=D03"),
        ("é=D03", "é=D03"),
        ("==0", "==E10"),
    ] {
        let said = analyze(key);
        let row = format!("Teclas elegidas|{shown}");
        assert!(said.iter().any(|line| *line == row), "{key}: {said:#?}");
    }
    let fails =
        |code, key: &str| dir.fails(code, &["keyboard", "analyze", "k.json", "c", "--key", key]);
    for key in ["a=q", "a=C02"] {
        let message = fails(2, key);
        assert!(message.contains("no escribe"), "{message}");
    }
    fails(3, "a=Z99");
    let english = dir.fails(
        2,
        &[
            "--lang", "en", "keyboard", "analyze", "k.json", "c", "--key", "a=C02",
        ],
    );
    assert_english(&english);
}

#[test]
fn a_share_below_one_hundred_is_never_written_as_one_hundred() {
    let dir = with("iso", "redondeo");
    // 3000 de 3001 es el 99,967 %; `§` es 1 de 3001, el 0,033 %.
    dir.ok(&["corpus", "text", "c", &format!("{}§", "a".repeat(3000))]);
    let row = |target: &str, decimals: &str, name: &str| {
        let arguments = [
            "keyboard",
            "analyze",
            "k.json",
            target,
            "--decimals",
            decimals,
        ];
        let rows = cells(&dir.ok(&arguments));
        let found = rows.iter().find(|row| row.starts_with(name));
        found.unwrap_or_else(|| panic!("{name}: {rows:#?}")).clone()
    };
    for (decimals, high, low) in [("0", ">99 %", "<1 %"), ("1", ">99,9 %", "<0,1 %")] {
        let typed = row("c", decimals, "Grafemas escritos");
        assert_eq!(typed, format!("Grafemas escritos|3000 de 3001|{high}"));
        assert!(row("c", decimals, "§|").contains(&format!("|{low}|")));
    }
    assert!(row("c", "2", "Grafemas escritos").ends_with("|99,97 %"));
    // En una mezcla, lo mismo; y lo que está entero sigue siendo 100.
    dir.ok(&["corpus", "text", "d", "aa"]);
    dir.ok(&["compose", "mix", "m", "c=1", "d=1"]);
    assert!(row("compose:m", "0", "Grafemas escritos").ends_with("|>99 %"));
    assert!(row("d", "0", "Grafemas escritos").ends_with("|100 %"));
}

#[test]
fn a_kle_export_says_only_what_it_will_lose() {
    let dir = with("iso", "perdidas");
    let warned = |arguments: &[&str]| {
        let arguments = [&["keyboard", "export"][..], arguments, &["--overwrite"]].concat();
        let output = dir.run(&arguments);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        stderr(&output)
    };
    let line = |text: &str, about: &str| -> String {
        let found = text.lines().find(|line| line.contains(about));
        found
            .unwrap_or_else(|| panic!("{about}: {text}"))
            .to_owned()
    };
    // De fábrica, un ISO español solo pierde las teclas muertas.
    let said = warned(&["k.json", "o.json"]);
    assert!(
        line(&said, "teclas muertas").ends_with(": E04 D11 C11"),
        "{said}"
    );
    for absent in ["capa", "anulad", "pareja"] {
        assert!(!said.contains(absent), "{absent}: {said}");
    }
    // Sin nada que perder, solo lo de los dedos.
    let us = Dir::new("sin-perdidas");
    us.ok(&["keyboard", "new", "k.json", "--preset", "ansi"]);
    let output = us.run(&["keyboard", "export", "k.json", "o.json"]);
    assert_eq!(stderr(&output).lines().count(), 1, "{}", stderr(&output));
    for arguments in [
        &["set", "k.json", "C01", "--clear", "--level", "shift"][..],
        &["set", "k.json", "A03", "x", "--level", "altgr"],
        &["set", "k.json", "A01", "--hold-layer", "f"],
        &["set", "k.json", "D01", "1", "--layer", "f"],
        &["set", "k.json", "D02", "--dead", "~", "--layer", "f"],
    ] {
        dir.ok(&[&["keyboard"][..], arguments].concat());
    }
    let said = warned(&["k.json", "o.json"]);
    assert!(line(&said, "anuladas").ends_with(": C01"), "{said}");
    assert!(line(&said, "sin pareja").ends_with(": A03"), "{said}");
    assert!(line(&said, "activa").ends_with(": A01"), "{said}");
    assert!(line(&said, "no caben").ends_with(": f"), "{said}");
    assert!(
        line(&said, "teclas muertas").ends_with(": E04 D11 C11"),
        "{said}"
    );
    // De una capa, lo de esa capa.
    let said = warned(&["k.json", "o.json", "--layer", "f"]);
    assert!(line(&said, "teclas muertas").ends_with(": D02"), "{said}");
    assert!(
        !said.contains("anuladas") && !said.contains("activa"),
        "{said}"
    );
    let english = dir.run(&["--lang", "en", "keyboard", "export", "k.json", "en.json"]);
    assert_english(&stderr(&english));
    // Un SVG no avisa de nada de esto.
    assert_eq!(warned(&["k.json", "o.svg"]), "");
}

#[test]
fn the_report_says_what_and_the_warnings_before_the_figures() {
    let dir = with("iso", "informe");
    let long = "W".repeat(40);
    dir.ok(&["keyboard", "set", "k.json", "D01", "--label", &long]);
    dir.ok(&["corpus", "text", "c", "Hola mundo"]);
    dir.ok(&["keyboard", "analyze", "k.json", "c", "--report", "r.html"]);
    let report = std::fs::read_to_string(dir.path("r.html")).unwrap();
    let headings: Vec<&str> = report
        .split("<h2>")
        .skip(1)
        .map(|part| part.split("</h2>").next().unwrap())
        .collect();
    assert_eq!(
        headings[..5],
        [
            "Avisos",
            "Cobertura",
            "Mapa de pulsaciones",
            "Carga por dedo y mano",
            "Lo que no se puede escribir (los diez más frecuentes)",
        ]
    );
    assert_eq!(headings.iter().filter(|h| **h == "Avisos").count(), 1);
    assert_eq!(report.matches("comparten los pulgares (").count(), 1);
    // El rótulo se recorta: ni el texto entero ni más ancho que su tecla,
    // contando 0,7 em por letra, como el SVG.
    let key = report.split("<g id=\"k-D01\"").nth(1).unwrap();
    let text = key.split("<text ").nth(1).unwrap();
    let size: f64 = text
        .split("font-size=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let shown = text.split('>').nth(1).unwrap().split('<').next().unwrap();
    assert!(shown.ends_with('…') && shown.starts_with('W'), "{shown}");
    let width = shown.chars().count() as f64 * 0.7 * size;
    assert!(width <= 54.0 - 2.0 * 2.0 - 4.0, "{shown} {size}");
}

#[test]
fn the_keyboard_help_offers_no_external_target() {
    let dir = Dir::new("ayuda");
    for lang in ["es", "en"] {
        let help = dir.ok(&["--lang", lang, "keyboard"]);
        assert!(
            help.contains("compose:") && !help.contains("external:"),
            "{help}"
        );
        assert!(dir.ok(&["--lang", lang, "stats"]).contains("external:"));
    }
}
