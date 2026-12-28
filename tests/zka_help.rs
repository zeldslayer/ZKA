//! Ayuda, versión e idioma.

mod zka_common;
use zka_common::Dir;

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
        &["corpus", "help"],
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
