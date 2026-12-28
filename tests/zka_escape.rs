//! Ningún texto ajeno llega crudo a la pantalla.

mod zka_common;
use zka_common::{stderr, Dir};
use zka_core::import::is_invisible;

/// Salida estándar y canal de errores, sin nada oculto aparte de los saltos
/// propios.
fn clean(dir: &Dir, arguments: &[&str]) -> (String, String) {
    let output = dir.run(arguments);
    let out = String::from_utf8(output.stdout.clone()).unwrap();
    let notes = stderr(&output);
    for text in [&out, &notes] {
        let raw = |c: char| c != '\n' && (c.is_control() || is_invisible(c));
        assert!(!text.contains(raw), "{arguments:?}: {text:?}");
    }
    (out, notes)
}

#[test]
fn names_are_written_escaped() {
    let dir = Dir::new("nombres ocultos");
    // Un espacio normal se queda; el `␠` real no se confunde con él.
    let name = "a b\u{202e}␠";
    let shown = "a b[U+202E][U+2420]";
    let (out, _) = clean(&dir, &["corpus", "text", name, "x"]);
    assert!(out.starts_with(&format!("{shown}@1 · ")), "{out}");
    clean(&dir, &["compose", "mix", "m\u{a0}n", &format!("{name}=1")]);
    for arguments in [
        &["corpus", "list"][..],
        &["compose", "list"],
        &["profile", "show", name],
        &["profile", "show", "compose:m\u{a0}n"],
        &["stats", "show", name],
        &["stats", "compare", name, name],
    ] {
        let (out, _) = clean(&dir, arguments);
        assert!(
            out.contains(shown) || out.contains("m[U+00A0]n"),
            "{arguments:?}: {out}"
        );
    }
    for arguments in [
        &["corpus", "text", name, "x"][..],
        &["corpus", "delete", &format!("{name}@1")],
        &["compose", "delete", "m\u{a0}n@1"],
    ] {
        let (_, notes) = clean(&dir, arguments);
        assert!(
            notes.contains("[U+202E]") || notes.contains("[U+00A0]"),
            "{notes}"
        );
    }
}

#[test]
fn paths_and_arguments_are_written_escaped_on_one_line() {
    let dir = Dir::new("argumentos ocultos");
    let odd = "x\u{202e}";
    dir.ok(&["project", "init"]);
    let (out, _) = clean(&dir, &["--project", odd, "project", "init"]);
    assert!(out.contains("x[U+202E]"), "{out}");
    for arguments in [
        &["--project", odd, "project", "info"][..],
        &["--project", odd, "project", "backup", "y\u{202e}"],
        &["corpus", "import", "c", "falta\u{202e}"],
        &["corpus", "text", "c", "x", "--no\u{1b}[31m\nhay\u{2028}"],
        &["corpus", "text", "c", "x", "--a\u{202e}"],
        &["corpus", "text", "c", "x", "--remove", "a\u{202e}b"],
        &["compose", "mix", "m", "x\u{202e}"],
        &["stats", "show", "no\u{1b}[31m\nhay\u{2028}"],
        &["corpus", "delete", "x\u{202e}"],
    ] {
        let (out, notes) = clean(&dir, arguments);
        let all = out + &notes;
        assert!(all.contains("[U+"), "{arguments:?}: {all}");
        assert!(notes.lines().count() <= 1, "{notes:?}");
    }
}

#[test]
fn a_real_symbol_for_space_is_told_apart_from_a_space() {
    let dir = Dir::new("símbolo de espacio");
    dir.ok(&["corpus", "text", "c", "a ␠"]);
    let view = dir.ok(&["stats", "show", "c"]);
    assert!(view.contains("\n␠ "), "{view}");
    assert!(view.contains("\n[U+2420] "), "{view}");
}
