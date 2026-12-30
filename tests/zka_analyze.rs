//! `zka keyboard analyze` (U11-C).

mod zka_common;
use zka_common::{assert_english, Dir};

/// Un teclado iso español en `k.json` y un corpus `c` con ese texto.
fn ready(name: &str, written: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["keyboard", "new", "k.json", "--preset", "iso"]);
    dir.ok(&["corpus", "text", "c", written]);
    dir
}

fn analyze(dir: &Dir, options: &[&str]) -> String {
    let arguments = ["keyboard", "analyze", "k.json", "c"];
    dir.ok(&[&arguments[..], options].concat())
}

/// La fila que empieza por `name`, con las columnas unidas por `|`.
#[track_caller]
fn row(output: &str, name: &str) -> String {
    let found = output
        .lines()
        .find(|line| line.trim_start().starts_with(name));
    let line = found.unwrap_or_else(|| panic!("{name}: {output}"));
    let cells = line
        .split("  ")
        .map(str::trim)
        .filter(|cell| !cell.is_empty());
    cells.collect::<Vec<_>>().join("|")
}

/// `Hola mundo` son 10 grafemas y 11 pulsaciones: `H` lleva Shift.
#[test]
fn it_says_what_was_analysed_and_the_figures() {
    let dir = ready("analizar", "Hola mundo");
    let output = analyze(&dir, &[]);
    for said in ["iso", "k.json", "c@1", "Ámbito", "Unicode"] {
        assert!(output.contains(said), "{said}: {output}");
    }
    assert_eq!(
        row(&output, "Grafemas escritos"),
        "Grafemas escritos|10 de 10|100,00 %"
    );
    assert_eq!(
        row(&output, "Grafemas distintos"),
        "Grafemas distintos|9 de 9|100,00 %"
    );
    assert_eq!(
        row(&output, "Meñique izquierdo (LP)"),
        "Meñique izquierdo (LP)|2|18,18 %"
    );
    assert_eq!(
        row(&output, "Pulgar derecho (RT)"),
        "Pulgar derecho (RT)|0,5|4,55 %"
    );
    assert_eq!(row(&output, "Total"), "Total|11|100,00 %");
    assert_eq!(
        row(&output, "Pulsaciones por carácter"),
        "Pulsaciones por carácter|1,10"
    );
    // 10 pares de pulsaciones y 9 tríos.
    assert_eq!(
        row(&output, "SKB"),
        "SKB: la misma tecla dos veces seguidas|0|0 %|0"
    );
    assert!(
        output.contains("Comunidad: roll con cambio de mano, hacia dentro"),
        "{output}"
    );
    assert!(output.contains("SFS a 1"), "{output}");
}

#[test]
fn what_is_missing_is_listed_most_frequent_first() {
    let dir = ready("faltan", "a¤¤a§§§∑");
    let output = analyze(&dir, &[]);
    assert_eq!(
        row(&output, "Grafemas escritos"),
        "Grafemas escritos|2 de 8|25,00 %"
    );
    let at = |wanted: &str| output.find(wanted).unwrap_or_else(|| panic!("{output}"));
    assert!(at("§") < at("¤") && at("¤") < at("∑"));
    assert_eq!(row(&output, "§"), "§|3|37,50 %|no está en el teclado");
    let output = analyze(&dir, &["--scope", "alphabetic"]);
    assert_eq!(
        row(&output, "Grafemas escritos"),
        "Grafemas escritos|2 de 2|100,00 %"
    );
    assert_eq!(
        row(&output, "De todo lo contado"),
        "De todo lo contado|2 de 8|25,00 %"
    );
}

#[test]
fn what_cannot_be_analysed_is_said_with_its_code() {
    let dir = ready("errores", "ab AB");
    let code = |code: i32, options: &[&str]| {
        let arguments = ["keyboard", "analyze", "k.json", "c"];
        dir.fails(code, &[&arguments[..], options].concat())
    };
    // Estadística externa, exista o no.
    let message = dir.fails(4, &["keyboard", "analyze", "k.json", "external:x"]);
    assert!(message.contains("otra unidad"), "{message}");
    dir.fails(3, &["keyboard", "analyze", "k.json", "nada"]);
    code(2, &["--scope", "todo"]);
    code(2, &["--thumbs", "no"]);
    code(2, &["--shift", "ambos"]);
    code(2, &["--decimals", "9"]);
    code(2, &["--overwrite"]);
    code(2, &["--key", "a"]);
    code(2, &["--key", "ab=C01"]);
    code(2, &["--key", "a=C01", "--key", "a=C02"]);
    let message = code(3, &["--key", "a=Z99"]);
    assert!(message.contains("Z99"), "{message}");
    // Bloq Mayús sin su tecla.
    dir.ok(&["keyboard", "set", "k.json", "C00", "--clear"]);
    let message = code(2, &["--caps-lock"]);
    assert!(message.contains("Caps"), "{message}");
    // Sin dedos no hay ninguna ruta, y se dice qué hacer.
    let source = r#"[["a","b"]]"#;
    dir.write("kle.json", source);
    dir.ok(&["keyboard", "import", "kle.json", "n.json"]);
    let message = dir.fails(4, &["keyboard", "analyze", "n.json", "c"]);
    assert!(message.contains("zka keyboard finger"), "{message}");
}

#[test]
fn the_options_choose_scope_thumbs_shift_caps_and_keys() {
    let dir = ready("opciones", "AB a1");
    let output = analyze(&dir, &["--caps-lock", "--thumbs", "exclude"]);
    for said in ["excluidos", "Bloq Mayús", "se usa"] {
        assert!(output.contains(said), "{said}: {output}");
    }
    assert_eq!(row(&output, "Total"), "Total|7|100,00 %");
    // Con rachas, lo de tres pulsaciones no está disponible.
    assert!(row(&output, "Tres con una mano").contains("no disponible"));
    let output = analyze(&dir, &["--shift", "right", "--key", "a=c01"]);
    assert!(
        output.contains("la derecha") && output.contains("a=C01"),
        "{output}"
    );
    let output = analyze(&dir, &["--decimals", "0"]);
    assert_eq!(
        row(&output, "Grafemas escritos"),
        "Grafemas escritos|5 de 5|100 %"
    );
}

#[test]
fn the_three_ways_of_shift_are_compared() {
    let dir = ready("shift", "Ab Aa");
    let output = analyze(&dir, &[]);
    let at = output.find("Modos de Shift").expect("la tabla");
    let table = &output[at..];
    assert_eq!(row(table, "Medida"), "Medida|contraria|izquierdo|derecho");
    // `A` está en el meñique izquierdo: con Shift izquierdo no puede ser.
    assert_eq!(
        row(table, "Veces sin el Shift preferido"),
        "Veces sin el Shift preferido|0|2|0"
    );
    assert_eq!(
        row(table, "Pulsaciones por carácter"),
        "Pulsaciones por carácter|1,40|1,40|1,40"
    );
    for measure in ["SFB", "ALT", "Meñique izquierdo", "Meñique derecho"] {
        assert_eq!(row(table, measure).split('|').count(), 4, "{measure}");
    }
}

#[test]
fn capitals_the_other_thumb_and_warnings_are_told() {
    let dir = ready("avisos", "AB C d");
    let output = analyze(&dir, &[]);
    let title = "Mayúsculas seguidas\n";
    let capitals = &output[output.find(title).expect("la sección") + title.len()..];
    assert_eq!(row(capitals, "Mayúsculas"), "Mayúsculas|3");
    assert_eq!(
        row(&output, "En rachas de dos o más"),
        "En rachas de dos o más|2"
    );
    assert_eq!(row(&output, "Rachas"), "Rachas|1");
    // La barra la comparten los pulgares.
    let at = output
        .find("Con el pulgar contrario")
        .expect("el escenario");
    let other = &output[at..];
    assert_eq!(
        row(other, "Mano izquierda, con pulgar").split('|').count(),
        3
    );
    assert!(output.contains("comparten los pulgares"), "{output}");
    assert!(output.contains("no hay saltos de línea"), "{output}");
    let output = analyze(&dir, &["--thumbs", "exclude"]);
    assert!(output.contains("pulgar contrario"), "{output}");
}

#[test]
fn a_grapheme_that_starts_most_lines_is_reported() {
    let dir = Dir::new("inicios");
    dir.ok(&["keyboard", "new", "k.json", "--preset", "iso"]);
    dir.write("t.txt", format!("x{}", "\n-a".repeat(120)));
    dir.ok(&["corpus", "import", "c", "t.txt"]);
    let output = analyze(&dir, &[]);
    assert!(
        output.contains("«-» empieza el 100,00 % de las líneas"),
        "{output}"
    );
}

/// Una mezcla no tiene conteos, y una suma sí; «indefinido» no es cero.
#[test]
fn composites_and_undefined_values_are_not_zero() {
    let dir = ready("compuestos", "ab");
    dir.ok(&["corpus", "text", "d", "a"]);
    dir.ok(&["compose", "mix", "m", "c=1", "d=1"]);
    dir.ok(&["compose", "sum", "s", "c", "d"]);
    let output = dir.ok(&["keyboard", "analyze", "k.json", "compose:m"]);
    assert!(output.contains("compose:m@1"), "{output}");
    assert_eq!(
        row(&output, "Grafemas escritos"),
        "Grafemas escritos|—|100,00 %"
    );
    assert_eq!(row(&output, "Total"), "Total|—|100,00 %");
    assert!(output.contains("no tiene conteos"), "{output}");
    let output = dir.ok(&["keyboard", "analyze", "k.json", "compose:s"]);
    assert_eq!(row(&output, "Total"), "Total|3|100,00 %");
    // Un solo grafema: no hay ningún par en el que buscar.
    let output = dir.ok(&["keyboard", "analyze", "k.json", "d"]);
    assert_eq!(
        row(&output, "SKB"),
        "SKB: la misma tecla dos veces seguidas|0|indefinido|0"
    );
}

#[test]
fn everything_is_also_said_in_english() {
    let dir = ready("ingles", "AB\n¤¤ c");
    let output = analyze(&dir, &["--lang", "en", "--caps-lock", "--key", "a=C01"]);
    assert_english(&output.replace('¤', ""));
    for said in [
        "Keyboard analysis",
        "Coverage",
        "not available",
        "Ways to use Shift",
    ] {
        assert!(output.contains(said), "{said}: {output}");
    }
    assert_eq!(
        row(&output, "Graphemes typed"),
        "Graphemes typed|5 of 7|71.43%"
    );
    let message = dir.fails(
        4,
        &[
            "--lang",
            "en",
            "keyboard",
            "analyze",
            "k.json",
            "external:x",
        ],
    );
    assert_english(&message);
}

fn html(dir: &Dir, options: &[&str]) -> String {
    let arguments = ["--report", "r.html", "--overwrite"];
    analyze(dir, &[&arguments[..], options].concat());
    std::fs::read_to_string(dir.path("r.html")).unwrap()
}

#[test]
fn a_report_has_the_figures_a_heat_map_and_nothing_that_runs() {
    let dir = ready("informe de teclado", "Hola mundo");
    let found = html(&dir, &[]);
    assert!(
        found.starts_with("<!DOCTYPE html>\n<html lang=\"es\">"),
        "{found}"
    );
    for said in [
        "content=\"default-src 'none'; style-src 'unsafe-inline'\"",
        "<meta name=\"viewport\"",
        "prefers-color-scheme: dark",
        "@media print",
        "<td>10 de 10</td>",
        "<th scope=\"row\">SKB: la misma tecla dos veces seguidas</th>",
        "Modos de Shift",
        "Mayúsculas seguidas",
        "Con el pulgar contrario",
        "Avisos",
        // Cada métrica, explicada; los límites y la privacidad.
        "<dt>SKB: la misma tecla dos veces seguidas</dt><dd>",
        "el orden de los modificadores",
        "digitación fija",
        "Shift en cada letra",
        "no dice que un teclado sea mejor",
        "Privacidad",
    ] {
        assert!(found.contains(said), "{said}: {found}");
    }
    for forbidden in [
        "<script", "<link", "<img", "<a ", "http://", "https://", "url(", "@import", " onload",
    ] {
        assert!(!found.contains(forbidden), "{forbidden}");
    }
    // El mapa: todas las teclas, con su número escrito. La `o` de `Hola mundo`
    // son dos de once pulsaciones.
    let map = &found[found.find("<svg").expect("mapa")..];
    assert_eq!(map.matches("<g ").count(), 62);
    let key = &map[map.find("id=\"k-D09\"").expect("la tecla o")..];
    let key = &key[..key.find("</g>").unwrap()];
    assert!(key.contains("class=\"h5\""), "{key}");
    assert!(
        key.contains(">o</text>") && key.contains(">18,18 %</text>"),
        "{key}"
    );
    let unused = &map[map.find("id=\"k-D10\"").unwrap()..];
    let unused = &unused[..unused.find("</g>").unwrap()];
    assert!(
        unused.contains("class=\"h0\"") && unused.contains(">0 %</text>"),
        "{unused}"
    );
    // Fuera del mapa, que rotula las letras del teclado, todo en inglés.
    let english = html(&dir, &["--lang", "en"]);
    let (before, rest) = english.split_once("<svg").unwrap();
    assert_english(before);
    assert_english(rest.split_once("</svg>").unwrap().1);
}

#[test]
fn names_of_a_keyboard_are_never_markup() {
    let dir = ready("marcado", "<a<");
    dir.ok(&[
        "keyboard",
        "new",
        "k.json",
        "--preset",
        "iso",
        "--name",
        "<script>x",
        "--overwrite",
    ]);
    dir.ok(&["keyboard", "set", "k.json", "D10", "--label", "</svg><b>"]);
    let found = html(&dir, &[]);
    assert!(
        !found.contains("<script") && !found.contains("<b>"),
        "{found}"
    );
    assert!(found.contains("&lt;script&gt;x"), "{found}");
}

#[test]
fn a_report_never_replaces_the_keyboard_the_project_or_a_database() {
    let dir = ready("destino", "ab");
    let run = |code: i32, options: &[&str]| {
        let arguments = ["keyboard", "analyze", "k.json", "c"];
        dir.fails(code, &[&arguments[..], options].concat())
    };
    let output = dir.run(&["keyboard", "analyze", "k.json", "c", "--report", "r.html"]);
    let notice = zka_common::stderr(&output);
    assert!(
        notice.contains("r.html") && notice.contains("revelar partes"),
        "{notice}"
    );
    run(6, &["--report", "r.html"]);
    let keyboard = std::fs::read(dir.path("k.json")).unwrap();
    let project = std::fs::read(dir.path("proyecto de prueba.zka")).unwrap();
    dir.write("otra.db", &project);
    for destination in [
        "k.json",
        "./k.json",
        "proyecto de prueba.zka",
        "proyecto de prueba.zka-wal",
        "otra.db",
    ] {
        run(6, &["--report", destination, "--overwrite"]);
    }
    assert_eq!(std::fs::read(dir.path("k.json")).unwrap(), keyboard);
    assert_eq!(
        std::fs::read(dir.path("proyecto de prueba.zka")).unwrap(),
        project
    );
    run(2, &["--overwrite"]);
}

#[test]
fn the_help_names_the_order_and_its_options() {
    let dir = Dir::new("ayuda-analizar");
    for lang in ["es", "en"] {
        for help in [
            dir.ok(&["--lang", lang]),
            dir.ok(&["--lang", lang, "keyboard"]),
        ] {
            assert!(help.contains("analyze"), "{help}");
        }
        let help = dir.ok(&["--lang", lang]);
        for option in [
            "--scope text|alphabetic",
            "--thumbs include|exclude",
            "--shift opposite|left|right",
            "--caps-lock",
            "--key",
            "--report",
        ] {
            assert!(help.contains(option), "{option}: {help}");
        }
    }
}

#[test]
fn a_chosen_space_can_be_seen() {
    let dir = ready("elegido", "a b");
    let output = analyze(&dir, &["--key", "U+0020=A03"]);
    assert_eq!(row(&output, "Teclas elegidas"), "Teclas elegidas|␠=A03");
}
