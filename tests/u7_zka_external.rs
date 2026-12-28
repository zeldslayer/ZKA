//! Las órdenes de la estadística externa. Valores de `docs/ENCARGO-U7.md`.

mod zka_common;
use zka_common::{assert_english, rows, stderr, Dir};

/// Importa `content` como `name`.
fn import(dir: &Dir, name: &str, content: &str, options: &[&str]) -> String {
    let file = format!("{name}.csv");
    dir.write(&file, content);
    let arguments = ["stats", "import", name, &file];
    dir.ok(&[&arguments[..], options].concat())
}

/// Las filas `--plain` de `stats show`.
fn shown(dir: &Dir, target: &str, options: &[&str]) -> Vec<String> {
    let arguments = ["stats", "show", target, "--plain"];
    rows(&dir.ok(&[&arguments[..], options].concat()))
}

#[test]
fn a_table_of_percentages_is_imported_and_shown() {
    let dir = Dir::new("externo porcentajes");
    let out = import(&dir, "es", "e;12,5\nt;9,1\n", &["--values", "percent"]);
    assert_eq!(out, "external:es@1 · n1 (patrones: 2)\n");
    assert_eq!(
        shown(&dir, "external:es", &[]),
        [
            "n1|e|||12.50000000|12.50000000",
            "n1|t|||9.10000000|9.10000000"
        ]
    );
    // Ausente: no disponible, no cero.
    assert_eq!(
        shown(&dir, "external:es", &["--pattern", "z"]),
        ["n1|z||||"]
    );
    let table = dir.ok(&["stats", "show", "external:es", "--decimals", "1"]);
    let lines: Vec<&str> = table.lines().collect();
    assert!(lines[0].starts_with("external:es@1 · n1 · "), "{table}");
    assert_eq!(lines[1], "estadística externa · cobertura: 21,6 %");
    let absent = dir.ok(&["stats", "show", "external:es", "--pattern", "z"]);
    assert_eq!(
        absent
            .lines()
            .last()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>(),
        ["z", "—", "—", "—"]
    );
}

#[test]
fn counts_say_of_what_their_percentages_are() {
    let dir = Dir::new("externo conteos");
    let counts = "th,3\nhe,1\n";
    let values = ["--values", "counts"];
    import(&dir, "listado", counts, &values);
    import(
        &dir,
        "diez",
        counts,
        &[&values[..], &["--total", "10"]].concat(),
    );
    import(
        &dir,
        "entera",
        counts,
        &[&values[..], &["--complete"]].concat(),
    );
    assert_eq!(
        shown(&dir, "external:listado", &["--family", "n2"]),
        ["n2|t h|3||75.00000000|", "n2|h e|1||25.00000000|"]
    );
    assert_eq!(
        shown(&dir, "external:diez", &["--family", "n2"]),
        ["n2|t h|3|10|30.00000000|", "n2|h e|1|10|10.00000000|"]
    );
    let zz = ["--family", "n2", "--pattern", "zz"];
    assert_eq!(shown(&dir, "external:entera", &zz), ["n2|z z|0|4|0|"]);
    assert_eq!(shown(&dir, "external:listado", &zz), ["n2|z z||||"]);

    // La cobertura se dice siempre que se muestran.
    let show = |name: &str, lang: &str| {
        let arguments = ["--lang", lang, "stats", "show", name, "--family", "n2"];
        dir.ok(&[&arguments[..], &["--decimals", "0"]].concat())
    };
    assert!(show("external:listado", "es").contains(
        "estadística externa · cobertura: desconocida (los porcentajes son de lo listado)"
    ));
    assert!(show("external:diez", "es").contains("cobertura: 40 %"));
    assert!(show("external:entera", "es").contains("cobertura: 100 %"));
    let english = show("external:listado", "en");
    assert!(english.contains("coverage: unknown (percentages are of what is listed)"));
    assert_english(&english);
    let plain = dir.run(&[
        "stats",
        "show",
        "external:listado",
        "--family",
        "n2",
        "--plain",
    ]);
    assert!(
        stderr(&plain).contains("de lo listado"),
        "{}",
        stderr(&plain)
    );

    let message = {
        dir.write("x.csv", counts);
        dir.fails(
            4,
            &[
                "stats", "import", "tres", "x.csv", "--values", "counts", "--total", "3",
            ],
        )
    };
    assert!(message.contains("línea 2"), "{message}");
}

#[test]
fn a_table_that_does_not_hold_publishes_nothing_and_gives_the_line() {
    let dir = Dir::new("externo mal");
    for (name, content, values, code, spanish, english) in [
        (
            "suma",
            "a;60\nb;50\n",
            "percent",
            4,
            "línea 2: los porcentajes suman más de 100",
            "line 2: the percentages add up to more than 100",
        ),
        (
            "repetido",
            "é;1\ne\u{301};2\n",
            "percent",
            4,
            "línea 2: patrón repetido",
            "line 2: repeated pattern",
        ),
        (
            "vacío",
            "a;1\n;2\n",
            "counts",
            4,
            "línea 2: patrón vacío",
            "line 2: empty pattern",
        ),
        ("número", "a;1\nb;x\n", "counts", 4, "línea 2", "line 2"),
        (
            "familia",
            "a;1\nbc;2\n",
            "counts",
            4,
            "--family",
            "--family",
        ),
        (
            "comillas",
            "a;1\n\"b;2\n",
            "counts",
            4,
            "línea 2: comillas",
            "line 2: quotes",
        ),
    ] {
        dir.write("t.csv", content);
        let arguments = ["stats", "import", name, "t.csv", "--values", values];
        let message = dir.fails(code, &arguments);
        assert!(
            message.contains("t.csv") && message.contains(spanish),
            "{message}"
        );
        let message = dir.fails(code, &[&["--lang", "en"][..], &arguments].concat());
        assert!(message.contains(english), "{message}");
        assert_english(&message.replace("t.csv", ""));
    }
    dir.write("t.csv", "a;1\n");
    let message = dir.fails(2, &["stats", "import", "n", "t.csv"]);
    assert!(message.contains("--values"), "{message}");
    for wrong in [
        &["--values", "percentages"][..],
        &["--values", "counts", "--total", "x"],
        &["--values", "percent", "--total", "3"],
        &["--values", "counts", "--family", "x"],
        &["--values", "counts", "--add", "--new-version"],
    ] {
        dir.fails(2, &[&["stats", "import", "n", "t.csv"][..], wrong].concat());
    }
    dir.fails(
        1,
        &["stats", "import", "n", "no está.csv", "--values", "counts"],
    );
    for name in ["x@2", "external:x", "compose:x"] {
        dir.fails(2, &["stats", "import", name, "t.csv", "--values", "counts"]);
    }
    dir.fails(2, &["corpus", "text", "external:x", "banana"]);
    assert!(!dir.path("proyecto de prueba.zka").exists());
}

#[test]
fn names_versions_and_added_families() {
    let dir = Dir::new("externo nombres");
    let output = {
        dir.write("u.csv", "a,1\n");
        dir.run(&["stats", "import", "t", "u.csv", "--values", "counts"])
    };
    assert!(stderr(&output).contains("--source"), "{}", stderr(&output));
    let output = dir.run(&[
        "stats",
        "import",
        "con",
        "u.csv",
        "--values",
        "counts",
        "--source",
        "Autor, CC0",
    ]);
    assert!(!stderr(&output).contains("--source"), "{}", stderr(&output));
    let again = ["stats", "import", "t", "u.csv", "--values", "counts"];
    let message = dir.fails(6, &again);
    assert!(message.contains("--new-version"), "{message}");
    dir.ok(&[&again[..], &["--new-version"]].concat());

    dir.write("b.tsv", "th\t2\n");
    let add = [
        "stats", "import", "con", "b.tsv", "--values", "counts", "--add",
    ];
    assert_eq!(
        dir.ok(&add),
        "external:con@2 · n1 (patrones: 1) · n2 (patrones: 1)\n"
    );
    let message = dir.fails(6, &add);
    assert!(message.contains("n2"), "{message}");
    dir.fails(
        3,
        &[
            "stats", "import", "nada", "b.tsv", "--values", "counts", "--add",
        ],
    );
    let shown = dir.ok(&["profile", "show", "external:con"]);
    for text in [
        "estadística externa: external:con@2",
        "procedencia: Autor, CC0",
        "documentos: no disponible",
        "grafemas: no disponible",
        "incertidumbre: no disponible",
        "n1: conteos · patrones 1",
        "n2: conteos · patrones 1",
        "cobertura: desconocida",
    ] {
        assert!(shown.contains(text), "{text}: {shown}");
    }
    let english = dir.ok(&["--lang", "en", "profile", "show", "external:t@1"]);
    assert!(english.contains("source: not given"), "{english}");
    assert_english(&english);

    let listed = dir.ok(&["stats", "list"]);
    let listed: Vec<Vec<&str>> = listed
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();
    assert_eq!(
        listed,
        [
            vec!["nombre", "versión", "familia", "patrones", "valores"],
            vec!["con", "1", "n1", "1", "conteos"],
            vec!["con", "2", "n1", "1", "conteos"],
            vec!["con", "2", "n2", "1", "conteos"],
            vec!["t", "1", "n1", "1", "conteos"],
            vec!["t", "2", "n1", "1", "conteos"],
        ]
    );
    dir.ok(&["stats", "rename", "t", "otra"]);
    dir.fails(6, &["stats", "rename", "otra", "con"]);
    dir.fails(2, &["stats", "rename", "otra", "x@1"]);
    dir.fails(2, &["stats", "delete", "otra", "--yes"]);
    let message = dir.fails(2, &["stats", "delete", "otra@1"]);
    assert!(
        message.contains("otra@1") && message.contains("--yes"),
        "{message}"
    );
    dir.ok(&["stats", "delete", "external:otra@1", "--yes"]);
    dir.fails(3, &["stats", "show", "external:otra@1"]);
    dir.ok(&["stats", "show", "external:otra"]);
    // Un nombre sin prefijo es un corpus: se dice cómo escribirlo.
    let message = dir.fails(3, &["stats", "show", "con"]);
    assert!(message.contains("external:con"), "{message}");
    dir.ok(&["project", "verify"]);
}

#[test]
fn an_external_table_is_compared_and_not_composed() {
    let dir = Dir::new("externo comparar");
    dir.ok(&["corpus", "text", "c", "banana"]);
    import(&dir, "t", "a;60\ne;40\n", &["--values", "percent"]);
    let compare = ["stats", "compare", "c", "external:t", "--plain"];
    // Lo no disponible y su diferencia, vacíos y al final.
    assert_eq!(
        rows(&dir.ok(&compare)),
        [
            "n1|e|0|40.00000000|+40.00000000",
            "n1|a|50.00000000|60.00000000|+10.00000000",
            "n1|b|16.66666667||",
            "n1|n|33.33333333||",
        ]
    );
    let ascending = rows(&dir.ok(&[&compare[..], &["--ascending"]].concat()));
    let patterns: Vec<&str> = ascending.iter().map(|row| &row[3..4]).collect();
    assert_eq!(patterns, ["a", "e", "b", "n"]);
    let table = dir.ok(&["stats", "compare", "c", "external:t"]);
    assert!(table.contains("external:t@1: estadística externa · cobertura: 100,00000000 %"));
    assert!(table.lines().any(|line| {
        line.split_whitespace().collect::<Vec<_>>() == ["b", "16,66666667", "—", "—"]
    }));
    // Dos tablas iguales no se diferencian.
    let same = rows(&dir.ok(&["stats", "compare", "external:t", "external:t", "--plain"]));
    assert!(same.iter().all(|row| row.ends_with("|0")), "{same:?}");

    for arguments in [
        &["compose", "mix", "m", "c=1", "external:t=1"][..],
        &["compose", "sum", "s", "external:t"],
    ] {
        let message = dir.fails(4, arguments);
        assert!(message.contains("grafemas por documento"), "{message}");
        let message = dir.fails(4, &[&["--lang", "en"][..], arguments].concat());
        assert!(message.contains("graphemes per document"), "{message}");
        assert_english(&message);
    }
}

#[test]
fn a_table_exported_by_zka_is_imported_with_its_counts() {
    let dir = Dir::new("externo ida y vuelta");
    dir.ok(&["corpus", "text", "c", "banana"]);
    for (file, name, options) in [
        ("t.csv", "coma", &[][..]),
        ("p.csv", "puntoycoma", &["--delimiter", "semicolon"]),
        ("t.tsv", "tab", &[]),
    ] {
        dir.ok(&[&["stats", "export", "c", file][..], options].concat());
        dir.ok(&["stats", "import", name, file, "--source", "zka"]);
        let target = format!("external:{name}");
        for family in ["n1", "n2", "n3", "s1"] {
            let family = ["--family", family];
            let original = shown(&dir, "c", &family);
            let found = shown(&dir, &target, &family);
            assert_eq!(found.len(), original.len(), "{name}");
            for (found, original) in found.iter().zip(&original) {
                // Sin grafemas, «por 100» solo se sabe en n1.
                let (kept, per) = original.rsplit_once('|').unwrap();
                let per = if family[1] == "n1" { per } else { "" };
                assert_eq!(found, &format!("{kept}|{per}"), "{name}");
            }
        }
    }
    // Y lo externo se vuelve a exportar y a leer.
    dir.ok(&["stats", "export", "external:coma", "v.csv"]);
    assert!(std::fs::read_to_string(dir.path("v.csv"))
        .unwrap()
        .contains("\nn1,«a»,3,6,50.00000000,50.00000000\r\n"));
}

#[test]
fn the_report_of_an_external_table_says_what_it_does_not_have() {
    let dir = Dir::new("externo informe");
    import(
        &dir,
        "t",
        "e;12,5\nt;9,1\n",
        &["--values", "percent", "--source", "<Autor>"],
    );
    let output = dir.run(&["stats", "export", "external:t", "i.html"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let html = std::fs::read_to_string(dir.path("i.html")).unwrap();
    for text in [
        "<dt>Tipo</dt><dd>estadística externa</dd>",
        "<dt>Procedencia</dt><dd>&lt;Autor&gt;</dd>",
        "<dt>Documentos</dt><dd>no disponible</dd>",
        "<dt>Grafemas</dt><dd>no disponible</dd>",
        "<strong>Incertidumbre:</strong> no disponible",
        "cobertura: 21,60 %",
        "<td>12,50<span",
    ] {
        assert!(html.contains(text), "{text}: {html}");
    }
    dir.ok(&[
        "--lang",
        "en",
        "stats",
        "export",
        "external:t",
        "i.html",
        "--overwrite",
    ]);
    let html = std::fs::read_to_string(dir.path("i.html")).unwrap();
    assert_english(&html.replace("<Autor>", ""));
}

#[test]
fn the_help_describes_the_external_commands() {
    let dir = Dir::new("externo ayuda");
    for lang in ["es", "en"] {
        for help in [
            dir.ok(&["--lang", lang, "--help"]),
            dir.ok(&["--lang", lang, "stats"]),
        ] {
            for text in ["import ", "list | rename", "delete ", "external:"] {
                assert!(help.contains(text), "{text}: {help}");
            }
        }
        let help = dir.ok(&["--lang", lang, "--help"]);
        for option in [
            "--values counts|percent",
            "--total N",
            "--complete",
            "--source",
            "--pattern-column C",
            "--value-column C",
            "--add",
        ] {
            assert!(help.contains(option), "{option}: {help}");
        }
    }
}
