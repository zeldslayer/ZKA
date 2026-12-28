//! Idioma y órdenes mal escritas.

mod zka_common;
use zka_common::{assert_english, stderr, Dir};

#[test]
fn the_language_comes_from_the_option_or_the_environment() {
    let dir = Dir::new("idioma");
    let spanish = dir.ok(&["--help"]);
    let english = dir.ok(&["--lang", "en", "--help"]);
    assert!(spanish.starts_with("Uso:"), "{spanish}");
    assert!(english.starts_with("Usage:"), "{english}");
    assert_english(&english.replace("es|en", ""));
    let environment = |lang: &str, arguments: &[&str]| {
        let output = dir.command().env("ZKA_LANG", lang).args(arguments).output();
        String::from_utf8(output.unwrap().stdout).unwrap()
    };
    assert_eq!(environment("en", &["--help"]), english);
    assert_eq!(environment("en", &["--help", "--lang", "es"]), spanish);
    assert_eq!(environment("", &["--help"]), spanish);
}

#[test]
fn badly_written_commands_exit_with_code_two() {
    let dir = Dir::new("sintaxis");
    for arguments in [
        &["nothing"][..],
        &["corpus"],
        &["corpus", "nothing"],
        &["corpus", "text", "a"],
        &["corpus", "text", "a", "b", "c"],
        &["corpus", "text", "a", "b", "--nothing"],
        // La opción no es de esa orden.
        &["corpus", "text", "a", "b", "--plain"],
        &["stats", "show", "a", "--plain", "--plain"],
        &["stats", "show", "a", "--family", "n1", "--family", "n2"],
        &["stats", "show", "a", "--family"],
        &["--lang", "fr", "--help"],
    ] {
        dir.fails(2, arguments);
        let mut english = vec!["--lang", "en"];
        english.extend(arguments);
        if !arguments.contains(&"--lang") && !arguments.ends_with(&["--family"]) {
            assert_english(&dir.fails(2, &english));
        }
    }
    let bad = dir.command().env("ZKA_LANG", "fr").arg("--help").output();
    let bad = bad.unwrap();
    assert_eq!(bad.status.code(), Some(2), "{}", stderr(&bad));
}

#[test]
fn a_double_dash_ends_the_options() {
    let dir = Dir::new("guiones");
    dir.ok(&["corpus", "text", "--", "--help", "--plain"]);
    let table = dir.ok(&["stats", "show", "--plain", "--", "--help"]);
    assert!(table.contains("\t-\t2\t"), "{table}");
}

#[test]
fn a_single_dash_word_is_an_unknown_option() {
    let dir = Dir::new("guion");
    let message = dir.fails(2, &["corpus", "import", "c", "-x"]);
    assert!(message.contains("-x"), "{message}");
    assert!(!dir.path("proyecto de prueba.zka").exists());
    // Un guion solo es un texto como otro cualquiera.
    dir.ok(&["corpus", "text", "c", "-"]);
    dir.ok(&["corpus", "text", "d", "--", "-x"]);
}

#[test]
fn an_option_value_can_be_written_after_an_equals_sign() {
    let dir = Dir::new("igual");
    dir.ok(&["--project=otro.zka", "corpus", "text", "c", "a-a--x"]);
    assert!(dir.path("otro.zka").is_file());
    let show = |options: &[&str]| {
        let base = ["--project=otro.zka", "stats", "show", "c", "--plain"];
        dir.ok(&[&base[..], options].concat())
    };
    for (joined, split) in [
        ("--limit=1", ["--limit", "1"]),
        ("--pattern=-", ["--pattern", "-"]),
        ("--contains=-", ["--contains", "-"]),
        ("--family=n2", ["--family", "n2"]),
    ] {
        assert_eq!(show(&[joined]), show(&split), "{joined}");
    }
    assert!(show(&["--pattern=-"]).contains("\t-\t3\t"));
    // El valor es todo lo que sigue al primer `=`.
    dir.ok(&["corpus", "text", "d", "a=b", "--remove==", "--families=n1"]);
    let table = dir.ok(&["stats", "show", "d", "--plain"]);
    assert_eq!(table.lines().count(), 3, "{table}");
    for arguments in [
        &["corpus", "text", "e", "x", "--no-fingerprints=1"][..],
        &["corpus", "list", "--help=x"],
        &["corpus", "list", "--lang="],
        &["corpus", "list", "--limit="],
        &["corpus", "list", "--nada=1"],
        &["--lang=es", "--lang", "en", "corpus", "list"],
    ] {
        dir.fails(2, arguments);
    }
}

#[test]
fn the_language_is_found_where_the_options_are() {
    let dir = Dir::new("idioma entre valores");
    dir.ok(&["corpus", "text", "c", "x"]);
    for arguments in [
        &["stats", "show", "c", "--lang=en"][..],
        // `--` es aquí el valor de `--pattern`, no el fin de las opciones.
        &["stats", "show", "c", "--pattern", "--", "--lang", "en"],
        &["--lang=en", "nothing"],
    ] {
        let output = dir.run(arguments);
        let all = String::from_utf8_lossy(&output.stdout).into_owned() + &stderr(&output);
        assert_english(&all);
    }
    // Y `--lang` como valor de otra opción no elige idioma.
    let message = dir.fails(2, &["stats", "show", "c", "--sort", "--lang"]);
    assert!(message.contains("valor no válido"), "{message}");
}
