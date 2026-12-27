//! Correcciones de Q59 en la CLI experimental.

use std::process::Command;

fn run(text: &str) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_zka-experimental"))
        .arg(text)
        .output()
        .unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (
        output.status.code(),
        text(output.stdout),
        text(output.stderr),
    )
}

/// Hallazgo 2 (Q55.1): la marca inicial se retira y se avisa.
#[test]
fn a_leading_mark_is_removed_with_a_warning() {
    let (code, stdout, stderr) = run("\u{feff}a");
    assert_eq!(code, Some(0));
    assert_eq!(stdout, "familia\tconteo\ttotal\tpatrón\nn1\t1\t1\ta\n");
    assert!(stderr.contains("U+FEFF"), "{stderr}");

    let (code, _, stderr) = run("a");
    assert_eq!((code, stderr.as_str()), (Some(0), ""));
}
