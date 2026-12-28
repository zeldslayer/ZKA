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
        "a|3|50,00000000|50,00000000",
        "n|2|33,33333333|33,33333333",
        "b|1|16,66666667|16,66666667",
        "an|2|40,00000000|33,33333333",
        "a … a|2|50,00000000|33,33333333",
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
    for pattern in ["&lt;", "&gt;", "&amp;", "[U+00A0]", "[U+202E]", "␠"] {
        let cell = format!("<bdi>{pattern}</bdi>");
        assert!(pattern == "␠" || html.contains(&cell), "{pattern}: {html}");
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
