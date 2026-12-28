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
