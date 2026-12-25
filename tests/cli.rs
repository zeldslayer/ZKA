//! Invocación de la CLI experimental de U1.

use std::process::{Command, Output};

fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zka-experimental"))
        .args(arguments)
        .output()
        .unwrap()
}

fn table(arguments: &[&str]) -> String {
    let output = run(arguments);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn counts_unigrams_by_default() {
    assert_eq!(
        table(&["banana"]),
        "familia\tconteo\ttotal\tpatrón\nn1\t3\t6\ta\nn1\t1\t6\tb\nn1\t2\t6\tn\n"
    );
}

#[test]
fn counts_the_requested_families() {
    assert_eq!(
        table(&["aba", "s1", "n2", "n3"]),
        "familia\tconteo\ttotal\tpatrón\nn2\t1\t2\ta\tb\nn2\t1\t2\tb\ta\nn3\t1\t1\ta\tb\ta\ns1\t1\t1\ta\ta\n"
    );
}

/// Un control en el texto no puede romper filas ni columnas, y el escape es reversible.
#[test]
fn control_characters_and_backslashes_are_escaped() {
    let output = table(&["e\u{301}\t\n\\\u{200d}"]);
    let patterns: Vec<_> = output
        .lines()
        .skip(1)
        .map(|l| l.split('\t').nth(3).unwrap())
        .collect();
    assert_eq!(patterns, ["\\u{9}", "\\u{a}", "\\\\\u{200d}", "\u{e9}"]);
}

#[test]
fn empty_text_is_a_valid_corpus_without_patterns() {
    assert_eq!(table(&[""]), "familia\tconteo\ttotal\tpatrón\n");
}

#[test]
fn invalid_invocations_exit_with_code_two_and_no_data() {
    for arguments in [
        &[][..],
        &["a", "n4"],
        &["a", "s0"],
        &["a", "s"],
        &["a", "s-1"],
        &["a", "S1"],
    ] {
        let output = run(arguments);
        assert_eq!(output.status.code(), Some(2), "{arguments:?}");
        assert!(output.stdout.is_empty(), "{arguments:?}");
        assert!(!output.stderr.is_empty(), "{arguments:?}");
    }
}
