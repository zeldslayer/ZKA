//! Correcciones de la revisión de U7: `docs/ENCARGO-U7E.md`.

mod zka_common;
use zka_common::{rows, stderr, Dir};

#[test]
fn projects_created_at_the_same_time_lose_nothing_and_are_never_seen_half_made() {
    let dir = Dir::new("creación simultánea");
    for round in 0..40 {
        let project = format!("p{round}.zka");
        let names: Vec<String> = (0..8).map(|n| format!("c{n}")).collect();
        let running: Vec<_> = names
            .iter()
            .map(|name| {
                let arguments = ["--project", &project, "corpus", "text", name, "x"];
                let mut command = dir.command();
                command.args(arguments);
                command.stderr(std::process::Stdio::piped());
                command.stdout(std::process::Stdio::null());
                command.spawn().unwrap()
            })
            .collect();
        let outputs: Vec<_> = running
            .into_iter()
            .map(|child| child.wait_with_output().unwrap())
            .collect();
        let listed = dir.ok(&["--project", &project, "corpus", "list"]);
        for (name, output) in names.iter().zip(outputs) {
            match output.status.code() {
                Some(0) => assert!(
                    listed.split_whitespace().any(|word| word == name),
                    "{name}: {listed}"
                ),
                code => assert_eq!(code, Some(6), "{}", stderr(&output)),
            }
        }
    }
    let left = std::fs::read_dir(&dir.0).unwrap();
    assert_eq!(left.count(), 40);
}

/// Importa `content` en el archivo `file` como `name` y da las filas `--plain`.
fn imported(dir: &Dir, file: &str, content: &str, name: &str, options: &[&str]) -> Vec<String> {
    dir.write(file, content);
    let arguments = ["stats", "import", name, file];
    dir.ok(&[&arguments[..], options].concat());
    let target = format!("external:{name}");
    rows(&dir.ok(&["stats", "show", &target, "--plain"]))
}

/// El mensaje de una tabla que no se importa.
fn refused(dir: &Dir, code: i32, content: &str, options: &[&str]) -> String {
    dir.write("mal.csv", content);
    let arguments = ["stats", "import", "mal", "mal.csv"];
    dir.fails(code, &[&arguments[..], options].concat())
}

#[test]
fn the_separator_is_the_one_that_gives_the_same_columns() {
    let dir = Dir::new("separador");
    let counts = ["--values", "counts"];
    // El punto y coma está antes en la prioridad, pero solo la coma cuadra.
    let found = imported(&dir, "a.csv", ";,5\na,3\n", "coma", &counts);
    assert_eq!(
        found,
        [
            "n1|;|5||62.50000000|62.50000000",
            "n1|a|3||37.50000000|37.50000000"
        ]
    );
    // En un TSV sin tabuladores separa lo que haya.
    let found = imported(&dir, "a.tsv", "a;1\n", "tsv", &counts);
    assert_eq!(found, ["n1|a|1||100.00000000|100.00000000"]);
    // `--delimiter` lo fija.
    let fixed = [&counts[..], &["--delimiter", "comma"]].concat();
    let found = imported(&dir, "b.csv", ";,1\n\t,1\n", "fijo", &fixed);
    assert_eq!(found.len(), 2);
    for (written, content) in [("tab", "a\t1\n"), ("semicolon", "a;1\n")] {
        let fixed = [&counts[..], &["--delimiter", written]].concat();
        assert_eq!(imported(&dir, "c.csv", content, written, &fixed).len(), 1);
    }
    refused(
        &dir,
        2,
        "a,1\n",
        &["--values", "counts", "--delimiter", "pipe"],
    );
}

#[test]
fn a_tab_separated_field_in_well_formed_quotes_is_unquoted() {
    let dir = Dir::new("comillas en tsv");
    let content = "\"ab\"\t4\n\"\"\"c\"\t3\n\"\t2\n\"d\t1\n";
    let options = ["--values", "counts", "--family", "n2"];
    let options = [&options[..], &["--delimiter", "tab"]].concat();
    let refused_pattern = {
        // `"` solo es un grafema, que no es un bigrama.
        dir.write("mal.tsv", content);
        let arguments = ["stats", "import", "mal", "mal.tsv"];
        dir.fails(4, &[&arguments[..], &options].concat())
    };
    assert!(refused_pattern.contains("línea 3"), "{refused_pattern}");
    let content = content.replace("\"\t2\n", "");
    dir.write("a.tsv", &content);
    dir.ok(&[&["stats", "import", "bien", "a.tsv"][..], &options].concat());
    let show = [
        "stats",
        "show",
        "external:bien",
        "--family",
        "n2",
        "--plain",
    ];
    let found = rows(&dir.ok(&show));
    assert_eq!(
        found,
        [
            "n2|a b|4||50.00000000|",
            "n2|\" c|3||37.50000000|",
            "n2|\" d|1||12.50000000|"
        ]
    );
}

#[test]
fn a_row_with_other_columns_or_a_possible_decimal_comma_is_an_error() {
    let dir = Dir::new("columnas");
    let counts = ["--values", "counts"];
    for content in ["a,1\nb,2,3\n", "x,a,1\n\ny,b\n", "pattern;count\na;1;\n"] {
        let message = refused(&dir, 4, content, &counts);
        let line = content.lines().count();
        assert!(
            message.contains(&format!("línea {line}:")) && message.contains("columnas"),
            "{content:?}: {message}"
        );
    }
    let message = refused(&dir, 4, "e,12,5\nt,9,1\n", &["--values", "percent"]);
    assert!(
        message.contains("línea 1:") && message.contains("--value-column"),
        "{message}"
    );
    // Se resuelve eligiendo la columna o con otro separador.
    let chosen = [&counts[..], &["--value-column", "2"]].concat();
    let found = imported(&dir, "a.csv", "a,1,5\nb,3,7\n", "columna", &chosen);
    assert_eq!(
        found,
        [
            "n1|b|3||75.00000000|75.00000000",
            "n1|a|1||25.00000000|25.00000000"
        ]
    );
    let percent = ["--values", "percent", "--delimiter", "semicolon"];
    let found = imported(&dir, "b.csv", "e;12,5\nt;9,1\n", "otro", &percent);
    assert_eq!(found[0], "n1|e|||12.50000000|12.50000000");
    // Una línea vacía se ignora.
    assert_eq!(
        imported(&dir, "c.csv", "a,1\n\nb,1\n", "vacía", &counts).len(),
        2
    );
}

#[test]
fn the_first_row_is_a_header_only_without_digits_and_it_is_said() {
    let dir = Dir::new("encabezado");
    let counts = ["--values", "counts"];
    for content in ["a,1O\nb,2\n", "a,1e3\nb,2\n", "a,１\nb,2\n"] {
        let message = refused(&dir, 4, content, &counts);
        assert!(message.contains("línea 1:"), "{content:?}: {message}");
    }
    dir.write("a.csv", "signo,veces\na,1\n");
    let output = dir.run(&["stats", "import", "es", "a.csv", "--values", "counts"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let said = "encabezado: signo | veces";
    assert!(stderr(&output).contains(said), "{}", stderr(&output));
    let arguments = ["--lang", "en", "stats", "import", "en", "a.csv"];
    let output = dir.run(&[&arguments[..], &counts].concat());
    let said = "header: signo | veces";
    assert!(stderr(&output).contains(said), "{}", stderr(&output));
    dir.write("b.csv", "a,1\n");
    let output = dir.run(&["stats", "import", "sin", "b.csv", "--values", "counts"]);
    assert!(
        !stderr(&output).contains("encabezado"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_literal_export_of_zka_is_refused_with_what_to_do() {
    let dir = Dir::new("literal");
    dir.ok(&["corpus", "text", "c", "banana"]);
    for (file, options) in [
        ("a.csv", &[][..]),
        ("b.csv", &["--delimiter", "semicolon"]),
        ("c.tsv", &[]),
    ] {
        let export = ["stats", "export", "c", file, "--literal"];
        dir.ok(&[&export[..], options].concat());
        let message = dir.fails(4, &["stats", "import", "x", file]);
        assert!(
            message.contains("--literal") && message.contains("JSON"),
            "{message}"
        );
    }
}

#[test]
fn an_empty_count_takes_the_share_and_what_lacks_precision_is_an_error() {
    let dir = Dir::new("reparto");
    let header = "pattern,count,share_percent\n";
    let found = imported(&dir, "a.csv", &format!("{header}a,,60\nb,,40\n"), "r", &[]);
    assert_eq!(
        found,
        [
            "n1|a|||60.00000000|60.00000000",
            "n1|b|||40.00000000|40.00000000"
        ]
    );
    // Lo que exporta ZKA de una tabla de porcentajes vuelve sin opciones.
    dir.ok(&["stats", "export", "external:r", "v.csv"]);
    dir.ok(&["stats", "import", "vuelta", "v.csv"]);
    let small = format!("{header}a,,60\nb,,<0.00000001\n");
    for (content, options, line) in [
        (small.as_str(), &[][..], 3),
        ("a,<0.00000001\n", &["--values", "percent"], 1),
    ] {
        let message = refused(&dir, 4, content, options);
        assert!(
            message.contains(&format!("línea {line}:")) && message.contains("JSON"),
            "{message}"
        );
    }
}

#[test]
fn a_total_is_only_for_one_family() {
    let dir = Dir::new("total");
    let content = "family,pattern,count\nn1,a,1\nn2,ab,1\n";
    let message = refused(&dir, 2, content, &["--total", "9"]);
    assert!(message.contains("--total"), "{message}");
    imported(&dir, "a.csv", content, "sin", &[]);
    let one = ["--total", "9", "--family", "n1"];
    assert_eq!(imported(&dir, "b.csv", content, "una", &one).len(), 1);
}

#[test]
fn nothing_is_exported_over_the_journals_of_the_project() {
    let dir = Dir::new("diarios");
    dir.ok(&["corpus", "text", "c", "banana"]);
    let project = dir.path("proyecto de prueba.zka");
    for suffix in ["-journal", "-wal", "-shm"] {
        let name = format!("proyecto de prueba.zka{suffix}");
        let absolute = format!("{}{suffix}", project.display());
        let written = format!("./{name}");
        for destination in [&name, &absolute, &written] {
            for arguments in [
                &["profile", "export", "c", destination][..],
                &["stats", "export", "c", destination, "--format", "csv"],
                &["project", "export", destination],
            ] {
                dir.fails(6, arguments);
                dir.fails(6, &[arguments, &["--overwrite"]].concat());
                assert!(!dir.path(&name).exists(), "{arguments:?}");
            }
        }
    }
    // El mismo nombre en otra carpeta no es un diario del proyecto.
    std::fs::create_dir(dir.path("otra")).unwrap();
    dir.ok(&[
        "profile",
        "export",
        "c",
        "otra/proyecto de prueba.zka-journal",
    ]);
}

#[cfg(unix)]
#[test]
fn nor_over_the_journals_of_the_file_a_linked_project_points_to() {
    let dir = Dir::new("diarios por enlace");
    dir.ok(&["--project", "real.zka", "corpus", "text", "c", "banana"]);
    std::os::unix::fs::symlink("real.zka", dir.path("enlace.zka")).unwrap();
    for destination in ["real.zka-journal", "enlace.zka-journal"] {
        let arguments = ["--project", "enlace.zka", "profile", "export", "c"];
        dir.fails(6, &[&arguments[..], &[destination]].concat());
    }
}

#[test]
fn fingerprints_are_null_unless_asked_for_even_with_no_documents() {
    let dir = Dir::new("sin documentos");
    dir.write("nada.txt", "");
    dir.ok(&["corpus", "import", "c", "nada.txt", "--lines"]);
    dir.ok(&["profile", "export", "c", "sin.json"]);
    let text = std::fs::read_to_string(dir.path("sin.json")).unwrap();
    assert!(text.contains(r#""total":"0""#), "{text}");
    assert!(text.contains(r#""fingerprints":null"#), "{text}");
    dir.ok(&["profile", "export", "c", "con.json", "--with-fingerprints"]);
    let asked = std::fs::read_to_string(dir.path("con.json")).unwrap();
    assert!(asked.contains(r#""fingerprints":[]"#), "{asked}");
    // Reescribir lo leído da los mismos bytes.
    for written in [text, asked] {
        let limits = zka_core::exchange::ReadLimits::default();
        let document = zka_core::exchange::Document::read(written.as_bytes(), &limits).unwrap();
        let mut again = Vec::new();
        document.write(&mut again).unwrap();
        assert_eq!(String::from_utf8(again).unwrap(), written);
    }
}

#[test]
fn counts_and_percentages_are_compared_exactly() {
    let dir = Dir::new("diferencia exacta");
    let counts = ["--values", "counts", "--complete"];
    let percent = ["--values", "percent"];
    imported(&dir, "a.csv", "a;1\nb;1\n", "a", &counts);
    let content = "a;50,000000005\nb;49,999999985\n";
    imported(&dir, "b.csv", content, "b", &percent);
    let compare = |a: &str, b: &str| {
        let table = dir.ok(&["stats", "compare", a, b]);
        let line = |line: &str| line.split_whitespace().collect::<Vec<_>>().join("|");
        let found = table.lines().map(line);
        found
            .filter(|line| line.starts_with("a|") || line.starts_with("b|"))
            .map(|line| line.replace("|50,00000000|", "|"))
            .collect::<Vec<_>>()
    };
    // −1,5·10⁻⁸ y +5·10⁻⁹: los dos, empates al par.
    assert_eq!(
        compare("external:a", "external:b"),
        ["b|49,99999998|-0,00000002", "a|50,00000000|+<0,00000001"]
    );
    // Al revés cambian los signos.
    let reversed = compare("external:b", "external:a");
    assert!(reversed[0].ends_with("|+0,00000002"), "{reversed:?}");
    assert!(reversed[1].ends_with("|-<0,00000001"), "{reversed:?}");

    // Lo que no cabe en 128 bits se calcula en coma flotante y se dice.
    let big = "a;2000000000000000000\nb;2000000000000000000\n";
    imported(&dir, "c.csv", big, "grande", &counts);
    let fine = "a;50,000000000000000001\nb;49\n";
    imported(&dir, "d.csv", fine, "fino", &percent);
    let arguments = ["stats", "compare", "external:grande", "external:fino"];
    let output = dir.run(&arguments);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("aproximada"),
        "{}",
        stderr(&output)
    );
    let exact = dir.run(&["stats", "compare", "external:a", "external:fino"]);
    assert!(!stderr(&exact).contains("aproximada"), "{}", stderr(&exact));
}
