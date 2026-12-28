//! Ayuda, versión e idioma.

mod zka_common;
use zka_common::{assert_english, Dir};

#[test]
fn help_is_printed_at_every_level() {
    let dir = Dir::new("ayuda");
    let help = dir.ok(&[]);
    for word in [
        "project",
        "corpus",
        "profile",
        "stats",
        "compose",
        "--project",
    ] {
        assert!(help.contains(word), "{word}");
    }
    for arguments in [
        &["help"][..],
        &["--help"],
        &["-h"],
        &["corpus", "-h"],
        &["corpus", "text", "--help"],
        &["stats", "show", "x", "-h"],
    ] {
        assert_eq!(dir.ok(arguments), help, "{arguments:?}");
    }
}

#[test]
fn the_version_is_the_package_version() {
    let dir = Dir::new("versión");
    let version = dir.ok(&["--version"]);
    assert_eq!(version, format!("zka {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn without_a_command_the_help_lists_every_option() {
    let dir = Dir::new("opciones");
    let help = dir.ok(&["--lang", "es"]);
    for option in [
        "--project",
        "--lang",
        "--version",
        "--new-version",
        "--lines",
        "--encoding",
        "--replace-invalid",
        "--remove",
        "--boundary",
        "--families",
        "--partitions",
        "--no-fingerprints",
        "--max-patterns",
        "--allow-different-rules",
        "--family",
        "--pattern",
        "--contains",
        "--invisible",
        "--sort",
        "--ascending",
        "--limit",
        "--offset",
        "--decimals",
        "--decimal-separator",
        "--plain",
        "--yes",
    ] {
        assert!(help.contains(option), "{option}");
        assert!(dir.ok(&["--lang", "en"]).contains(option), "{option}");
    }
    dir.fails(2, &["--plain"]);
}

#[test]
fn a_group_alone_or_with_help_shows_its_own_help() {
    let dir = Dir::new("grupos");
    for (group, command, foreign) in [
        ("project", "backup", "strip-fingerprints"),
        ("corpus", "strip-fingerprints", "backup"),
        ("profile", "compare", "mix"),
        ("stats", "compare", "mix"),
        ("compose", "mix", "strip-fingerprints"),
    ] {
        let help = dir.ok(&[group]);
        assert_eq!(dir.ok(&[group, "help"]), help);
        assert!(help.starts_with("Uso:"), "{help}");
        assert!(help.contains(command), "{help}");
        assert!(!help.contains(foreign), "{help}");
        assert!(help.contains("zka --help"), "{help}");
        let english = dir.ok(&["--lang", "en", group]);
        assert!(english.starts_with("Usage:"), "{english}");
        assert_english(&english.replace("es|en", ""));
    }
    let help = dir.ok(&["stats"]);
    assert!(help.contains("compose:NOMBRE"), "{help}");
    dir.fails(2, &["nothing"]);
    dir.fails(2, &["corpus", "--plain"]);
    dir.fails(2, &["corpus", "--", "help"]);
}

#[test]
fn the_version_goes_alone() {
    let dir = Dir::new("versión sola");
    for arguments in [
        &["--version", "corpus"][..],
        &["corpus", "list", "--version"],
        &["--version", "--help"],
        &["--version", "-h"],
        &["--version", "help"],
        &["--version", "--lang", "en"],
        &["--version", "--plain"],
        &["--version", "--"],
    ] {
        dir.fails(2, arguments);
    }
}
