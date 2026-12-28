//! `stats export` a HTML.

mod zka_common;
use zka_common::Dir;

fn report(dir: &Dir, target: &str, options: &[&str]) -> String {
    let arguments = ["stats", "export", target, "i.html", "--overwrite"];
    dir.ok(&[&arguments[..], options].concat());
    std::fs::read_to_string(dir.path("i.html")).unwrap()
}

/// El texto de cada fila de tabla, con las celdas unidas por `|`.
fn rows(html: &str) -> Vec<String> {
    let text = |cell: &str| {
        let mut inside = false;
        let kept = cell.chars().filter(|&c| {
            inside = c == '<' || (inside && c != '>');
            !inside && c != '>'
        });
        kept.collect::<String>().trim().to_owned()
    };
    html.split("<tr>")
        .skip(1)
        .map(|row| {
            let row = row.split("</tr>").next().unwrap();
            let cells = row
                .split_inclusive("</th>")
                .flat_map(|part| part.split_inclusive("</td>"));
            let cells: Vec<String> = cells.map(text).filter(|cell| !cell.is_empty()).collect();
            cells.join("|")
        })
        .collect()
}

#[test]
fn a_report_has_the_figures_of_stats_show_and_no_code() {
    let dir = Dir::new("informe");
    dir.ok(&["corpus", "text", "c", "banana"]);
    let html = report(&dir, "c", &[]);
    assert!(
        html.starts_with("<!DOCTYPE html>\n<html lang=\"es\">"),
        "{html}"
    );
    assert!(html.contains(
        "<meta http-equiv=\"Content-Security-Policy\" \
         content=\"default-src 'none'; style-src 'unsafe-inline'\">"
    ));
    assert!(html.contains("<meta name=\"viewport\""));
    assert!(html.contains("prefers-color-scheme: dark") && html.contains("@media print"));
    // Ni código ni nada que se pida fuera.
    for forbidden in [
        "<script", "<link", "<img", "<a ", "http://", "https://", "url(", "@import",
    ] {
        assert!(!html.contains(forbidden), "{forbidden}");
    }
    let rows = rows(&html);
    for row in [
        "a|3|50,00|50,00",
        "n|2|33,33|33,33",
        "b|1|16,67|16,67",
        "an|2|40,00|33,33",
        "a … a|2|50,00|33,33",
    ] {
        assert!(rows.iter().any(|found| found == row), "{row}: {rows:?}");
    }
    // La barra, proporcional al porcentaje.
    for width in ["50.0000", "33.3333", "16.6667"] {
        assert!(
            html.contains(&format!("style=\"width:{width}%\"")),
            "{width}"
        );
    }
    assert_eq!(html.matches("<th scope=\"col\">").count(), 16);
    assert!(html.contains("<th scope=\"row\">"));
    for text in [
        "c@1",
        "<dt>Documentos</dt><dd>1 (distintos: 1)</dd>",
        "<dt>Grafemas</dt><dd>6</dd>",
        "<dt>Reglas</dt><dd>ninguna</dd>",
        "n1 (6 ventanas), n2 (5 ventanas), n3 (4 ventanas), s1 (4 ventanas)",
        "no disponible: hacen falta dos particiones",
        "muestra pequeña: 6 grafemas",
        "pueden revelar partes de los textos",
        "Cuántas veces aparece en los textos.",
        "mostrados 3 de 3",
        concat!("zka ", env!("CARGO_PKG_VERSION")),
    ] {
        assert!(html.contains(text), "{text}: {html}");
    }
    let folder = dir.0.file_name().unwrap().to_str().unwrap();
    assert!(!html.contains(folder) && !html.contains("proyecto de prueba"));
    // Sin fecha, dos informes del mismo objetivo son iguales.
    assert_eq!(report(&dir, "c", &[]), html);
}

#[test]
fn texts_and_names_never_become_markup() {
    let dir = Dir::new("escape");
    let name = "<b>\"n'&\u{202e}";
    let text = "<script>alert(1)</script>&\u{a0}\u{202e}";
    dir.ok(&["corpus", "text", name, text]);
    let html = report(&dir, name, &[]);
    for forbidden in [
        "<script",
        "</script",
        "<b>",
        "alert(1)<",
        "\u{202e}",
        "\u{a0}",
    ] {
        assert!(!html.contains(forbidden), "{forbidden:?}: {html}");
    }
    assert!(
        html.contains("&lt;b&gt;&quot;n&#39;&amp;[U+202E]@1"),
        "{html}"
    );
    for pattern in ["&lt;", "&gt;", "&amp;", "[U+00A0]", "[U+202E]"] {
        let cell = format!("<bdi>{pattern}</bdi>");
        assert!(html.contains(&cell), "{pattern}: {html}");
    }
}

#[test]
fn a_report_shows_a_hundred_rows_per_family_and_says_how_many_there_are() {
    let dir = Dir::new("cien filas");
    let text: String = ('\u{4e00}'..).take(150).collect();
    dir.write("a.txt", text);
    dir.ok(&["corpus", "import", "c", "a.txt"]);
    // Las filas de datos, sin las de encabezado.
    let shown = |options: &[&str]| {
        let html = report(&dir, "c", options);
        (html.matches("<th scope=\"row\">").count(), html)
    };
    let (count, html) = shown(&["--family", "n1"]);
    assert_eq!(count, 100);
    assert!(html.contains("Patrones distintos: 150; mostrados 100 de 150."));
    assert_eq!(shown(&[]).0, 400);
    assert_eq!(shown(&["--family", "n1", "--limit", "0"]).0, 150);
    assert_eq!(shown(&["--family", "n1", "--offset", "140"]).0, 10);
}

#[test]
fn a_mix_report_lists_components_and_has_no_counts() {
    let dir = Dir::new("mezcla");
    dir.ok(&["corpus", "text", "banana", "banana"]);
    dir.ok(&["corpus", "text", "abc", "abc"]);
    dir.ok(&["compose", "mix", "m", "banana=3", "abc=1"]);
    dir.ok(&["compose", "mix", "iguales", "banana=1", "abc=1"]);
    let html = report(&dir, "compose:iguales", &["--family", "n1"]);
    assert!(
        rows(&html).iter().any(|row| row == "a|—|41,67|41,67"),
        "{html}"
    );
    let html = report(&dir, "compose:m", &[]);
    let found = rows(&html);
    for row in [
        "Corpus|Peso dado|Peso normalizado",
        "abc@1|1|25,00 %",
        "banana@1|3|75,00 %",
    ] {
        assert!(found.iter().any(|found| found == row), "{row}: {found:?}");
    }
    for text in [
        "compose:m@1",
        "<dt>Tipo</dt><dd>mezcla</dd>",
        "<dt>Documentos</dt><dd>2 (distintos: 2)</dd>",
        "<dt>Grafemas</dt><dd>no aplica:",
        "<dt>Reglas</dt><dd>ninguna</dd>",
        "<dt>Familias</dt><dd>n1, n2, n3, s1</dd>",
        "<strong>Incertidumbre:</strong> no disponible",
        "muestra pequeña (6 grafemas) con mucho peso (75 %)",
        "una mezcla no tiene conteos",
        "Cuánto cuenta ese corpus",
    ] {
        assert!(html.contains(text), "{text}: {html}");
    }

    dir.ok(&["compose", "sum", "s", "banana", "abc"]);
    let html = report(&dir, "compose:s", &["--family", "n1"]);
    for text in ["<dt>Tipo</dt><dd>suma</dd>", "<dt>Grafemas</dt><dd>9</dd>"] {
        assert!(html.contains(text), "{text}: {html}");
    }
    assert!(rows(&html).iter().any(|row| row == "banana@1|—|66,67 %"));

    // Con reglas distintas, se dicen las de cada uno.
    dir.ok(&["corpus", "text", "sin", "a b", "--remove", " "]);
    let mix = [
        "compose",
        "mix",
        "d",
        "banana=1",
        "sin=1",
        "--allow-different-rules",
    ];
    dir.ok(&mix);
    let html = report(&dir, "compose:d", &["--family", "n1"]);
    let rules = "distintas: banana@1: ninguna; sin@1: eliminar U+0020";
    assert!(html.contains(rules), "{html}");
}

#[test]
fn a_report_says_the_order_and_what_was_left_out() {
    let dir = Dir::new("selección");
    dir.ok(&["corpus", "text", "c", "banana"]);
    let html = report(&dir, "c", &[]);
    assert!(
        html.contains("Orden: de mayor a menor porcentaje."),
        "{html}"
    );
    assert!(!html.contains("Selección:"));
    let options = [
        "--family",
        "n2",
        "--contains",
        "n",
        "--offset",
        "1",
        "--ascending",
    ];
    let html = report(&dir, "c", &options);
    assert!(
        html.contains("Orden: de menor a mayor porcentaje."),
        "{html}"
    );
    assert!(
        html.contains("Selección: solo patrones que contienen n; se omiten las primeras 1 filas."),
        "{html}"
    );
    let html = report(&dir, "c", &["--pattern", "an", "--sort", "pattern"]);
    assert!(html.contains("Orden: por patrón."), "{html}");
    assert!(html.contains("Selección: solo el patrón an."), "{html}");
    let html = report(&dir, "c", &["--invisible"]);
    let text = "Selección: solo patrones con algún carácter invisible.";
    assert!(html.contains(text), "{html}");
}

#[test]
fn a_report_follows_the_language_and_the_number_options() {
    let dir = Dir::new("inglés");
    dir.ok(&["corpus", "text", "c", "banana", "--remove", "z"]);
    dir.ok(&["compose", "mix", "m", "c=1"]);
    for target in ["c", "compose:m"] {
        let html = report(&dir, target, &["--lang", "en", "--contains", "a"]);
        assert!(html.contains("<html lang=\"en\">"), "{html}");
        zka_common::assert_english(&html);
        assert!(html.contains("Single graphemes (n1)"), "{html}");
    }
    let html = report(&dir, "c", &["--lang", "en"]);
    assert!(html.contains("<td>50.00<span"), "{html}");
    let html = report(&dir, "compose:m", &["--lang", "en", "--decimals", "1"]);
    assert!(
        rows(&html).iter().any(|row| row == "c@1|1|100.0%"),
        "{html}"
    );
    let options = ["--decimals", "1", "--decimal-separator", "point"];
    assert!(report(&dir, "c", &options).contains("<td>33.3<span"));
}

#[test]
fn table_options_are_not_for_a_report() {
    let dir = Dir::new("opciones ajenas");
    dir.ok(&["corpus", "text", "c", "banana"]);
    for options in [&["--literal"][..], &["--delimiter", "semicolon"]] {
        let arguments = ["stats", "export", "c", "i.html"];
        dir.fails(2, &[&arguments[..], options].concat());
    }
    assert!(!dir.path("i.html").exists());
}

#[test]
fn the_counted_families_are_listed_even_if_only_one_is_shown() {
    let dir = Dir::new("familias contadas");
    dir.ok(&["corpus", "text", "c", "banana"]);
    let html = report(&dir, "c", &["--family", "n2"]);
    let all = "n1 (6 ventanas), n2 (5 ventanas), n3 (4 ventanas), s1 (4 ventanas)";
    assert!(html.contains(all), "{html}");
    assert_eq!(html.matches("<section>").count(), 1);
}

#[test]
fn a_report_explains_what_a_reader_could_not_guess() {
    let dir = Dir::new("legibilidad");
    dir.ok(&["corpus", "text", "c", "a b"]);
    let html = report(&dir, "c", &[]);
    for text in [
        "el espacio se escribe <span class=\"space\">espacio</span>",
        // En cada patrón, la palabra, que no se confunde con el texto.
        "<bdi><span class=\"space\">espacio</span></bdi>",
        "<bdi>a<span class=\"space\">espacio</span></bdi>",
        "de alfabetos distintos",
        "en los grafemas sueltos coincide con %",
        "particiones (grupos en que se reparten los textos)",
    ] {
        assert!(html.contains(text), "{text}: {html}");
    }
}

#[test]
fn a_space_in_a_pattern_is_a_word_and_not_a_symbol() {
    let dir = Dir::new("espacio");
    // El `␠` de verdad y las letras de «espacio» siguen siendo ellos mismos.
    dir.ok(&["corpus", "text", "c", "a ␠espacio"]);
    let html = report(&dir, "c", &["--family", "n2", "--contains", " "]);
    assert!(!html.contains('␠'), "{html}");
    for text in [
        "<bdi><span class=\"space\">espacio</span>[U+2420]</bdi>",
        "Selección: solo patrones que contienen <span class=\"space\">espacio</span>.",
    ] {
        assert!(html.contains(text), "{text}: {html}");
    }
    let html = report(&dir, "c", &["--lang", "en"]);
    assert!(
        html.contains("<bdi><span class=\"space\">space</span></bdi>"),
        "{html}"
    );
    assert!(!html.contains('␠'), "{html}");
}

#[test]
fn how_to_read_the_tables_is_folded_away() {
    let dir = Dir::new("plegado");
    dir.ok(&["corpus", "text", "c", "banana"]);
    for (lang, title) in [
        ("es", "Cómo leer las tablas"),
        ("en", "How to read the tables"),
    ] {
        let html = report(&dir, "c", &["--lang", lang]);
        let opening = format!("<details>\n<summary>{title}</summary>\n<dl>");
        assert!(html.contains(&opening), "{html}");
        // Impreso se lee aunque esté plegado.
        assert!(html.contains("details::details-content { content-visibility: visible;"));
        assert_eq!(html.matches("</details>").count(), 1);
    }
}

#[test]
fn a_complete_report_of_more_than_ten_thousand_rows_warns_about_phones() {
    let dir = Dir::new("demasiado grande");
    let distinct = |count: usize| ('\u{4e00}'..).take(count).collect::<String>();
    dir.write("justo.txt", distinct(10_000));
    dir.write("más.txt", distinct(10_001));
    for (name, file) in [("justo", "justo.txt"), ("más", "más.txt")] {
        dir.ok(&["corpus", "import", name, file, "--families", "n1+n2"]);
    }
    let noted = |lang: &str, target: &str, options: &[&str]| {
        let arguments = [
            "--lang",
            lang,
            "stats",
            "export",
            target,
            "i.html",
            "--overwrite",
        ];
        let output = dir.run(&[&arguments[..], options].concat());
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            zka_common::stderr(&output)
        );
        zka_common::stderr(&output)
    };
    let all = ["--family", "n1", "--limit", "0"];
    assert!(noted("es", "más", &all).contains("móvil"));
    assert!(noted("en", "más", &all).contains("phone"));
    assert!(!noted("es", "justo", &all).contains("móvil"));
    // En total: 10.000 grafemas y 9.999 parejas.
    assert!(noted("es", "justo", &["--limit", "0"]).contains("móvil"));
    // Sin pedirlo todo, no.
    assert!(!noted("es", "más", &[]).contains("móvil"));
}
