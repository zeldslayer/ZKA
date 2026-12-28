//! `profile show` y `profile compare`.

mod zka_common;
use zka_common::{assert_english, Dir};

/// El resto de la línea que empieza por `label: `.
fn field(report: &str, label: &str) -> String {
    let prefix = format!("{label}: ");
    let found = report.lines().find_map(|line| line.strip_prefix(&prefix));
    found
        .unwrap_or_else(|| panic!("{label}: {report}"))
        .to_owned()
}

#[test]
fn a_corpus_profile_shows_what_it_was_built_from() {
    let dir = Dir::new("perfil");
    dir.write("a.txt", "ab\n\nab\n\u{a0}\n");
    dir.ok(&[
        "corpus",
        "import",
        "c",
        "a.txt",
        "--lines",
        "--remove",
        "z",
        "--boundary",
        " ",
        "--partitions",
        "1024",
    ]);
    let report = dir.ok(&["profile", "show", "c"]);
    for (label, value) in [
        ("corpus", "c@1"),
        ("documentos", "3 (distintos: 2)"),
        ("grafemas", "5"),
        ("familias (ventanas)", "n1 (5), n2 (2), n3 (0), s1 (0)"),
        ("reglas", "frontera U+0020, eliminar U+007A"),
        ("codificaciones (documentos)", "UTF-8 (3)"),
        (
            "orígenes (documentos)",
            "archivos 0, líneas 3, texto manual 0",
        ),
        ("líneas vacías", "1"),
        ("fragmentos sustituidos", "0"),
        ("caracteres invisibles", "U+00A0 ×1"),
        ("particiones (ocupadas de K)", "2 de 1024"),
        ("huellas de documentos", "conservadas"),
    ] {
        assert_eq!(field(&report, label), value, "{label}");
    }
    assert!(
        field(&report, "incertidumbre").starts_with("exploratoria"),
        "{report}"
    );
    assert!(report.contains("aviso: muestra pequeña"), "{report}");
    assert!(report.contains("aviso: documentos repetidos"), "{report}");
    assert_english(&dir.ok(&["--lang", "en", "profile", "show", "c"]));

    dir.ok(&["corpus", "text", "solo", "ab", "--no-fingerprints"]);
    let report = dir.ok(&["profile", "show", "solo"]);
    assert!(
        field(&report, "incertidumbre").starts_with("no disponible"),
        "{report}"
    );
    assert_eq!(field(&report, "huellas de documentos"), "retiradas");
    assert_eq!(field(&report, "reglas"), "ninguna");
}

#[test]
fn a_composite_profile_shows_its_weights() {
    let dir = Dir::new("perfil compuesto");
    dir.ok(&["corpus", "text", "a", "banana"]);
    dir.ok(&["corpus", "text", "b", "abc"]);
    dir.ok(&["compose", "mix", "m", "a=1", "b=3"]);
    let report = dir.ok(&["profile", "show", "compose:m"]);
    assert_eq!(field(&report, "compuesto"), "compose:m@1 (mezcla)");
    assert!(
        report.contains("a@1: peso 1, normalizado 0,25000000"),
        "{report}"
    );
    assert!(
        report.contains("b@1: peso 3, normalizado 0,75000000"),
        "{report}"
    );
    assert!(report.contains("aviso: a@1: muestra pequeña"), "{report}");
    assert_english(&dir.ok(&["--lang", "en", "profile", "show", "compose:m"]));
    dir.ok(&["compose", "sum", "s", "a", "b"]);
    let report = dir.ok(&["profile", "show", "compose:s"]);
    assert!(
        report.contains("a@1: peso —, normalizado 0,66666667"),
        "{report}"
    );
}

#[test]
fn two_profiles_are_compared_by_documents_and_configuration() {
    let dir = Dir::new("perfiles");
    dir.write("x.txt", "uno\ndos\n");
    dir.write("y.txt", "uno\ntres\ncuatro\n");
    dir.ok(&["corpus", "import", "x", "x.txt", "--lines"]);
    dir.ok(&[
        "corpus",
        "import",
        "y",
        "y.txt",
        "--lines",
        "--families",
        "n1",
        "--partitions",
        "4",
        "--remove",
        "o",
    ]);
    let report = dir.ok(&["profile", "compare", "x", "y"]);
    assert_eq!(
        field(&report, "documentos"),
        "distintos: solo en A 1, solo en B 2"
    );
    assert_eq!(
        field(&report, "reglas"),
        "distintas: A ninguna · B eliminar U+006F"
    );
    assert_eq!(
        field(&report, "familias"),
        "distintas: A n1, n2, n3, s1 · B n1"
    );
    assert_eq!(field(&report, "particiones (K)"), "distintas: A 256 · B 4");
    let same = dir.ok(&["profile", "compare", "x", "x"]);
    assert_eq!(field(&same, "documentos"), "los mismos");
    assert_eq!(field(&same, "reglas"), "iguales");
    dir.ok(&["corpus", "text", "z", "uno", "--no-fingerprints"]);
    let report = dir.ok(&["profile", "compare", "x", "z"]);
    assert!(
        field(&report, "documentos").starts_with("no verificable"),
        "{report}"
    );
    assert_english(&dir.ok(&["--lang", "en", "profile", "compare", "x", "y"]));
    dir.fails(3, &["profile", "compare", "x", "nada"]);
}

/// Q72: la biblioteca enumera las reglas, así que se nombran todas, también las
/// de un grafema de varios puntos de código.
#[test]
fn every_rule_is_named() {
    let dir = Dir::new("reglas largas");
    dir.ok(&[
        "corpus", "text", "c", "ab", "--remove", "q\u{303}", "--remove", "a",
    ]);
    let report = dir.ok(&["profile", "show", "c"]);
    assert_eq!(
        field(&report, "reglas"),
        "eliminar U+0061, eliminar U+0071U+0303"
    );
}

#[test]
fn a_positive_normalized_weight_never_shows_as_zero() {
    let dir = Dir::new("peso minúsculo");
    dir.ok(&["corpus", "text", "a", "banana"]);
    dir.ok(&["corpus", "text", "b", "abc"]);
    dir.ok(&["compose", "mix", "m", "a=1", "b=0.000000000001"]);
    dir.ok(&["compose", "mix", "cero", "a=1", "b=0"]);
    let report = dir.ok(&["profile", "show", "compose:m"]);
    assert!(report.contains("normalizado <0,00000001\n"), "{report}");
    let report = dir.ok(&["--lang", "en", "profile", "show", "compose:m"]);
    assert!(report.contains("normalized <0.00000001\n"), "{report}");
    // Un cero es un cero.
    let report = dir.ok(&["profile", "show", "compose:cero"]);
    assert!(report.contains("normalizado 0,00000000\n"), "{report}");
}

/// T-105.5: aceptar una codificación no válida queda registrado.
#[test]
fn an_accepted_invalid_encoding_is_recorded() {
    let dir = Dir::new("sustituidos");
    std::fs::write(dir.path("malo.txt"), b"a\xffb\xfe").unwrap();
    dir.ok(&["corpus", "import", "c", "malo.txt", "--replace-invalid"]);
    let report = dir.ok(&["profile", "show", "c"]);
    assert_eq!(field(&report, "fragmentos sustituidos"), "2");
}

/// T-104.4 y T-104.5. Particiones calculadas en Python: uno 234, dos 163, tres 227,
/// cuatro 116, cinco 117.
#[test]
fn validation_folds_are_shown_with_their_real_sizes() {
    let dir = Dir::new("pliegues");
    dir.write("a.txt", "uno\ndos\ntres\ncuatro\ncinco\n");
    dir.ok(&["corpus", "import", "c", "a.txt", "--lines"]);
    let show = |options: &[&str]| {
        let arguments = [&["profile", "show", "c"], options].concat();
        dir.ok(&arguments)
    };
    let report = show(&[]);
    for (label, value) in [
        ("pliegues (con texto de F)", "4 de 10"),
        ("grafemas por pliegue", "0, 0, 0, 3, 3, 0, 6, 9, 0, 0"),
        ("documentos por pliegue", "0, 0, 0, 1, 1, 0, 1, 2, 0, 0"),
        (
            "particiones por pliegue",
            "26 en los 6 primeros y 25 en los demás (10 no divide a 256)",
        ),
        ("validación cruzada", "posible"),
    ] {
        assert_eq!(field(&report, label), value, "{label}");
    }
    let report = show(&["--folds", "3"]);
    assert_eq!(field(&report, "pliegues (con texto de F)"), "3 de 3");
    assert_eq!(field(&report, "grafemas por pliegue"), "8, 3, 10");
    let parts = field(&report, "particiones por pliegue");
    assert_eq!(
        parts,
        "86 en el primero y 85 en los demás (3 no divide a 256)"
    );
    let report = show(&["--folds=1"]);
    assert_eq!(field(&report, "grafemas por pliegue"), "21");
    assert_eq!(field(&report, "particiones por pliegue"), "256");
    let single = "no posible: hacen falta dos pliegues con texto";
    assert_eq!(field(&report, "validación cruzada"), single);
    assert_english(&dir.ok(&["--lang", "en", "profile", "show", "c"]));

    // F no puede pasar de K; sin pedirlo, se ajusta.
    dir.ok(&["corpus", "text", "k", "ab", "--partitions", "4"]);
    let report = dir.ok(&["profile", "show", "k"]);
    assert_eq!(field(&report, "pliegues (con texto de F)"), "1 de 4");
    assert_eq!(field(&report, "particiones por pliegue"), "1");
    for wrong in ["0", "5", "x"] {
        dir.fails(2, &["profile", "show", "k", "--folds", wrong]);
    }
    dir.ok(&["compose", "mix", "m", "c=1", "k=1"]);
    dir.fails(2, &["profile", "show", "compose:m", "--folds", "2"]);
}
