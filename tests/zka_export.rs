//! `stats export`: tablas CSV y TSV.

mod zka_common;
use zka_common::{stderr, Dir};

fn banana(name: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["corpus", "text", "c", "banana"]);
    dir
}

/// El archivo como se escribió, con la marca inicial.
fn read(dir: &Dir, file: &str) -> String {
    String::from_utf8(std::fs::read(dir.path(file)).unwrap()).unwrap()
}

/// Líneas con CRLF tras la marca inicial.
fn crlf(lines: &[&str]) -> String {
    let mut text = String::from("\u{feff}");
    for line in lines {
        text += line;
        text += "\r\n";
    }
    text
}

#[test]
fn a_csv_has_every_counted_family_with_protected_patterns() {
    let dir = banana("csv");
    let output = dir.run(&["stats", "export", "c", "t.csv"]);
    let notes = stderr(&output);
    assert_eq!(output.status.code(), Some(0), "{notes}");
    assert!(output.stdout.is_empty());
    assert_eq!(
        read(&dir, "t.csv"),
        crlf(&[
            "family,pattern,count,windows,share_percent,per_100_graphemes",
            "n1,«a»,3,6,50.00000000,50.00000000",
            "n1,«n»,2,6,33.33333333,33.33333333",
            "n1,«b»,1,6,16.66666667,16.66666667",
            "n2,«a n»,2,5,40.00000000,33.33333333",
            "n2,«n a»,2,5,40.00000000,33.33333333",
            "n2,«b a»,1,5,20.00000000,16.66666667",
            "n3,«a n a»,2,4,50.00000000,33.33333333",
            "n3,«b a n»,1,4,25.00000000,16.66666667",
            "n3,«n a n»,1,4,25.00000000,16.66666667",
            "s1,«a a»,2,4,50.00000000,33.33333333",
            "s1,«b n»,1,4,25.00000000,16.66666667",
            "s1,«n n»,1,4,25.00000000,16.66666667",
        ])
    );
    // Dice qué contiene y el riesgo.
    for word in [
        "t.csv",
        "c@1",
        "n1, n2, n3, s1",
        "n-gramas",
        "partes de los textos",
    ] {
        assert!(notes.contains(word), "{word}: {notes}");
    }
}

/// Los nombres que hay en la carpeta, sin el proyecto.
fn files(dir: &Dir) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(&dir.0)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "proyecto de prueba.zka")
        .collect();
    names.sort();
    names
}

#[test]
fn an_existing_destination_needs_overwrite_and_a_failure_leaves_nothing() {
    let dir = banana("destino");
    dir.write("t.csv", "mío");
    let message = dir.fails(6, &["stats", "export", "c", "t.csv"]);
    assert!(message.contains("--overwrite"), "{message}");
    assert_eq!(read(&dir, "t.csv"), "mío");
    // Un fallo a medias no toca el que había ni deja temporales.
    let family = ["--family", "s2", "--overwrite"];
    dir.fails(
        3,
        &[&["stats", "export", "c", "t.csv"][..], &family].concat(),
    );
    assert_eq!(read(&dir, "t.csv"), "mío");
    dir.fails(3, &["stats", "export", "c", "u.csv", "--family", "s2"]);
    assert_eq!(files(&dir), ["t.csv"]);
    dir.ok(&["stats", "export", "c", "t.csv", "--overwrite"]);
    assert!(read(&dir, "t.csv").contains("n1,«a»,3"));
    assert_eq!(files(&dir), ["t.csv"]);
    // Un destino que no se puede escribir.
    std::fs::create_dir(dir.path("d.csv")).unwrap();
    let message = dir.fails(1, &["stats", "export", "c", "d.csv", "--overwrite"]);
    assert!(message.contains("d.csv"), "{message}");
    dir.fails(1, &["stats", "export", "c", "no hay/t.csv"]);
    assert_eq!(files(&dir), ["d.csv", "t.csv"]);
}

#[test]
fn fields_are_quoted_as_rfc_4180_and_never_look_like_formulas() {
    let dir = Dir::new("comillas");
    dir.ok(&["corpus", "text", "c", "=,\""]);
    dir.ok(&["corpus", "text", "f", "= 1"]);
    dir.ok(&["stats", "export", "c", "t.csv", "--family", "n1"]);
    assert_eq!(
        read(&dir, "t.csv"),
        crlf(&[
            "family,pattern,count,windows,share_percent,per_100_graphemes",
            "n1,\"«\"\"»\",1,3,33.33333333,33.33333333",
            "n1,\"«,»\",1,3,33.33333333,33.33333333",
            "n1,«=»,1,3,33.33333333,33.33333333",
        ])
    );
    dir.ok(&["stats", "export", "f", "f.csv", "--family", "n3"]);
    assert!(read(&dir, "f.csv").contains("n3,«= \\u{20} 1»,1,1,100.00000000,33.33333333\r\n"));
}

#[test]
fn a_semicolon_file_uses_decimal_commas() {
    let dir = Dir::new("punto y coma");
    dir.ok(&["corpus", "text", "c", ";,"]);
    let export = ["stats", "export", "c", "t.csv", "--family", "n1"];
    dir.ok(&[&export[..], &["--delimiter", "semicolon"]].concat());
    assert_eq!(
        read(&dir, "t.csv"),
        crlf(&[
            "family;pattern;count;windows;share_percent;per_100_graphemes",
            "n1;«,»;1;2;50,00000000;50,00000000",
            "n1;\"«;»\";1;2;50,00000000;50,00000000",
        ])
    );
    dir.ok(&[&export[..], &["--delimiter=comma", "--overwrite"]].concat());
    assert!(read(&dir, "t.csv").contains("n1,«;»,1,2,50.00000000,50.00000000\r\n"));
    let other = ["stats", "export", "c", "u.csv"];
    dir.fails(2, &[&other[..], &["--delimiter", "tab"]].concat());
}

#[test]
fn the_format_comes_from_the_extension_or_from_the_option() {
    let dir = Dir::new("formatos");
    dir.ok(&["corpus", "text", "c", ",\""]);
    dir.ok(&["stats", "export", "c", "t.TSV", "--family", "n1"]);
    let tsv = crlf(&[
        "family\tpattern\tcount\twindows\tshare_percent\tper_100_graphemes",
        "n1\t«\"»\t1\t2\t50.00000000\t50.00000000",
        "n1\t«,»\t1\t2\t50.00000000\t50.00000000",
    ]);
    assert_eq!(read(&dir, "t.TSV"), tsv);
    let other = ["stats", "export", "c", "t.txt", "--family", "n1"];
    let message = dir.fails(2, &other);
    assert!(message.contains("--format"), "{message}");
    dir.ok(&[&other[..], &["--format", "tsv"]].concat());
    assert_eq!(read(&dir, "t.txt"), tsv);
    dir.ok(&[&other[..], &["--format=csv", "--overwrite"]].concat());
    assert!(read(&dir, "t.txt").contains("n1,\"«,»\",1"));
    for wrong in [
        &["stats", "export", "c", "u"][..],
        &["stats", "export", "c", "u.csv", "--format", "xlsx"],
        &["stats", "export", "c", "u.tsv", "--delimiter", "semicolon"],
        &["stats", "export", "c", "u.tsv", "--delimiter", "comma"],
    ] {
        dir.fails(2, wrong);
    }
}

#[test]
fn literal_columns_keep_the_characters_and_warn() {
    let dir = Dir::new("literal");
    // Salto de línea, tabulador, barra invertida y comillas.
    dir.ok(&["corpus", "text", "c", "\n\t\\\""]);
    let export = ["stats", "export", "c", "t.csv", "--literal"];
    let output = dir.run(&[&export[..], &["--family", "n1"]].concat());
    let notes = stderr(&output);
    assert!(notes.contains("hoja de cálculo"), "{notes}");
    assert_eq!(
        read(&dir, "t.csv"),
        crlf(&[
            "family,grapheme_1,grapheme_2,grapheme_3,count,windows,share_percent,per_100_graphemes",
            "n1,\t,,,1,4,25.00000000,25.00000000",
            "n1,\"\n\",,,1,4,25.00000000,25.00000000",
            "n1,\"\"\"\",,,1,4,25.00000000,25.00000000",
            "n1,\\,,,1,4,25.00000000,25.00000000",
        ])
    );
    dir.ok(&[
        "stats",
        "export",
        "c",
        "t.tsv",
        "--literal",
        "--family",
        "n2",
    ]);
    assert_eq!(
        read(&dir, "t.tsv"),
        crlf(&[
            "family\tgrapheme_1\tgrapheme_2\tgrapheme_3\tcount\twindows\tshare_percent\tper_100_graphemes",
            "n2\t\\t\t\\\\\t\t1\t3\t33.33333333\t25.00000000",
            "n2\t\\n\t\\t\t\t1\t3\t33.33333333\t25.00000000",
            "n2\t\\\\\t\"\t\t1\t3\t33.33333333\t25.00000000",
        ])
    );
    dir.ok(&["corpus", "text", "r", "a b"]);
    dir.ok(&[
        "stats",
        "export",
        "r",
        "r.csv",
        "--literal",
        "--family",
        "n3",
    ]);
    assert!(read(&dir, "r.csv").contains("\r\nn3,a, ,b,1,1,"));
}

/// Familia, patrón y conteo de cada fila de un CSV exportado con esas opciones.
fn export(dir: &Dir, options: &[&str]) -> Vec<String> {
    let arguments = ["stats", "export", "c", "t.csv", "--overwrite"];
    dir.ok(&[&arguments[..], options].concat());
    let short = |line: &str| line.split(',').take(3).collect::<Vec<_>>().join(" ");
    read(dir, "t.csv").lines().skip(1).map(short).collect()
}

#[test]
fn filters_order_and_pages_work_as_in_stats_show_for_each_family() {
    let dir = banana("filtros");
    assert_eq!(
        export(&dir, &["--limit", "1"]),
        ["n1 «a» 3", "n2 «a n» 2", "n3 «a n a» 2", "s1 «a a» 2"]
    );
    assert_eq!(
        export(&dir, &["--family", "n1", "--offset", "1", "--limit=1"]),
        ["n1 «n» 2"]
    );
    assert_eq!(
        export(&dir, &["--family", "n1", "--ascending"]),
        ["n1 «b» 1", "n1 «n» 2", "n1 «a» 3"]
    );
    assert_eq!(
        export(&dir, &["--family", "n2", "--sort", "pattern"]),
        ["n2 «a n» 2", "n2 «b a» 1", "n2 «n a» 2"]
    );
    assert_eq!(
        export(&dir, &["--contains", "b"]),
        ["n1 «b» 1", "n2 «b a» 1", "n3 «b a n» 1", "s1 «b n» 1"]
    );
    assert_eq!(export(&dir, &["--invisible"]), [""; 0]);
    // Sin --family, un patrón se busca en las familias de su longitud.
    assert_eq!(
        export(&dir, &["--pattern", "an"]),
        ["n2 «a n» 2", "s1 «a n» 0"]
    );
    assert_eq!(export(&dir, &["--pattern", "a"]), ["n1 «a» 3"]);
    export(&dir, &["--family", "n1", "--decimals", "1", "--limit", "1"]);
    assert!(read(&dir, "t.csv").ends_with("n1,«a»,3,6,50.0,50.0\r\n"));
    let base = ["stats", "export", "c", "u.csv"];
    for wrong in [
        &["--family", "n1", "--pattern", "an"][..],
        &["--pattern", "anan"],
        &["--sort", "difference"],
        &["--decimals", "9"],
        &["--plain"],
        &["--decimal-separator", "comma"],
    ] {
        dir.fails(2, &[&base[..], wrong].concat());
    }
    dir.ok(&["corpus", "text", "uno", "ab", "--families", "n1"]);
    dir.fails(3, &["stats", "export", "uno", "u.csv", "--pattern", "ab"]);
    assert!(!dir.path("u.csv").exists());
}

#[test]
fn composites_are_exported_with_what_they_have() {
    let dir = banana("compuestos");
    dir.ok(&["corpus", "text", "abc", "abc"]);
    dir.ok(&["compose", "mix", "m", "c=1", "abc=1"]);
    dir.ok(&["compose", "sum", "s", "c", "abc"]);
    dir.ok(&["stats", "export", "compose:m", "m.csv", "--pattern", "an"]);
    // Una mezcla no tiene conteos ni ventanas.
    assert!(read(&dir, "m.csv").contains("\nn2,«a n»,,,22.22222222,16.66666667\r\n"));
    dir.ok(&["stats", "export", "compose:s", "s.csv", "--pattern", "an"]);
    assert!(read(&dir, "s.csv").contains("\nn2,«a n»,2,7,28.57142857,22.22222222\r\n"));
    // Solo las familias que cuentan todos.
    dir.ok(&["corpus", "text", "uno", "ab", "--families", "n1"]);
    dir.ok(&["compose", "sum", "poco", "c", "uno"]);
    dir.ok(&["stats", "export", "compose:poco", "p.csv"]);
    let families: Vec<String> = read(&dir, "p.csv")
        .lines()
        .skip(1)
        .map(|line| line[..2].to_owned())
        .collect();
    assert!(!families.is_empty() && families.iter().all(|f| f == "n1"));
}

#[test]
fn the_project_is_never_overwritten_by_a_table() {
    let dir = banana("proyecto");
    let project = std::fs::read(dir.path("proyecto de prueba.zka")).unwrap();
    let absolute = dir.path("proyecto de prueba.zka");
    for destination in ["./proyecto de prueba.zka", absolute.to_str().unwrap()] {
        let arguments = ["stats", "export", "c", destination, "--format", "csv"];
        let message = dir.fails(6, &[&arguments[..], &["--overwrite"]].concat());
        assert!(message.contains("proyecto"), "{message}");
    }
    assert_eq!(
        std::fs::read(dir.path("proyecto de prueba.zka")).unwrap(),
        project
    );
}

#[test]
fn the_help_describes_stats_export_in_both_languages() {
    let dir = Dir::new("ayuda de export");
    for (lang, command) in [
        ("es", "export OBJETIVO ARCHIVO"),
        ("en", "export TARGET FILE"),
    ] {
        for help in [
            dir.ok(&["--lang", lang]),
            dir.ok(&["--lang", lang, "stats"]),
        ] {
            assert!(help.contains(command), "{help}");
        }
        let help = dir.ok(&["--lang", lang]);
        for option in [
            "--format csv|tsv|html",
            "--literal",
            "--delimiter comma|semicolon",
            "--overwrite",
        ] {
            assert!(help.contains(option), "{option}: {help}");
        }
    }
}

/// Q78: donde Windows separa con `;` y el decimal es el punto, como en Perú.
#[test]
fn a_semicolon_file_can_use_decimal_points() {
    let dir = Dir::new("punto y coma con punto");
    dir.ok(&["corpus", "text", "c", ";,"]);
    let export = ["stats", "export", "c", "t.csv", "--family", "n1"];
    let semicolon = ["--delimiter", "semicolon", "--overwrite"];
    let point = ["--decimal-separator", "point"];
    dir.ok(&[&export[..], &semicolon, &point].concat());
    let pointed = crlf(&[
        "family;pattern;count;windows;share_percent;per_100_graphemes",
        "n1;«,»;1;2;50.00000000;50.00000000",
        "n1;\"«;»\";1;2;50.00000000;50.00000000",
    ]);
    assert_eq!(read(&dir, "t.csv"), pointed);
    // Vuelve a entrar con los mismos porcentajes.
    dir.ok(&[
        "stats",
        "import",
        "x",
        "t.csv",
        "--value-column",
        "share_percent",
    ]);
    let shown = dir.ok(&["stats", "show", "external:x", "--plain"]);
    assert_eq!(shown.matches("\t50.00000000\t").count(), 2, "{shown}");

    // Pedir lo que ya sale por defecto no cambia nada.
    let comma = ["--decimal-separator", "comma"];
    dir.ok(&[&export[..], &semicolon, &comma].concat());
    assert_eq!(read(&dir, "t.csv"), pointed.replace("50.", "50,"));
    dir.ok(&[&export[..], &["--overwrite"], &point].concat());
    assert!(read(&dir, "t.csv").contains("n1,«;»,1,2,50.00000000,50.00000000\r\n"));

    // Una coma decimal en un archivo separado por comas, o cualquiera en TSV, no.
    dir.fails(2, &[&export[..], &["--overwrite"], &comma].concat());
    let tsv = ["stats", "export", "c", "t.tsv"];
    dir.fails(2, &[&tsv[..], &point].concat());
}
