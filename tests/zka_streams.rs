//! Canales y argumentos.

mod zka_common;
use std::process::Stdio;
use zka_common::{stderr, Dir};

#[test]
fn a_closed_output_ends_quietly_with_success() {
    let dir = Dir::new("tubería");
    // Muchos más patrones de los que caben en la tubería.
    let text: String = ('\u{4e00}'..'\u{9e00}').collect();
    dir.write("a.txt", text);
    dir.ok(&["corpus", "import", "c", "a.txt"]);
    let mut command = dir.command();
    command.args(["stats", "show", "c", "--limit", "0"]);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(output.stderr.is_empty(), "{}", stderr(&output));
}

/// Solo donde se puede construir un argumento así y usarlo como nombre.
#[cfg(target_os = "linux")]
#[test]
fn an_argument_that_is_not_unicode_is_only_a_path() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let dir = Dir::new("bytes");
    let odd = OsStr::from_bytes(b"a\xff.txt");
    std::fs::write(dir.0.join(odd), "ab").unwrap();
    let project = OsStr::from_bytes(b"p\xff.zka");
    let status = |arguments: &[&OsStr]| {
        let output = dir
            .command()
            .arg("--project")
            .arg(project)
            .args(arguments)
            .output();
        output.unwrap().status.code()
    };
    let word = OsStr::new;
    let import = [word("corpus"), word("import"), word("c"), odd];
    assert_eq!(status(&import), Some(0));
    assert_eq!(status(&[word("project"), word("backup"), odd]), Some(6));
    assert_eq!(
        status(&[word("corpus"), word("text"), odd, word("x")]),
        Some(2)
    );
    assert_eq!(
        status(&[word("corpus"), word("text"), word("x"), odd]),
        Some(2)
    );
    assert_eq!(status(&[word("stats"), word("show"), odd]), Some(2));
    assert_eq!(status(&[odd]), Some(2));
    let pattern = [
        word("stats"),
        word("show"),
        word("c"),
        word("--pattern"),
        odd,
    ];
    assert_eq!(status(&pattern), Some(2));
}

/// `/dev/full` rechaza cualquier escritura.
#[cfg(target_os = "linux")]
#[test]
fn a_confirmation_that_cannot_be_written_does_not_undo_success() {
    let dir = Dir::new("salida llena");
    let full = |arguments: &[&str]| {
        let out = std::fs::File::options().write(true).open("/dev/full");
        let output = dir.command().args(arguments).stdout(out.unwrap()).output();
        let output = output.unwrap();
        (output.status.code(), stderr(&output))
    };
    for arguments in [
        &["project", "init"][..],
        &["corpus", "text", "a", "banana"],
        &["compose", "sum", "s", "a"],
        &["project", "backup", "copia.zka"],
    ] {
        let (code, notes) = full(arguments);
        assert_eq!(code, Some(0), "{arguments:?}: {notes}");
        assert!(notes.contains("la orden se hizo"), "{arguments:?}: {notes}");
    }
    // Las advertencias de lo publicado no se pierden.
    let (_, notes) = full(&["corpus", "text", "b", "banana"]);
    assert!(notes.contains("muestra pequeña"), "{notes}");
    // Los datos que se piden sí fallan.
    for arguments in [
        &["corpus", "list"][..],
        &["stats", "show", "a"],
        &["stats", "show", "a", "--plain"],
        &["stats", "compare", "a", "b"],
    ] {
        let (code, notes) = full(arguments);
        assert_eq!(code, Some(1), "{arguments:?}: {notes}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_path_that_is_not_unicode_can_follow_an_equals_sign() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let dir = Dir::new("bytes pegados");
    let option = OsStr::from_bytes(b"--project=p\xff.zka");
    let output = dir.command().arg(option).args(["project", "init"]).output();
    assert_eq!(output.unwrap().status.code(), Some(0));
    assert!(dir.0.join(OsStr::from_bytes(b"p\xff.zka")).is_file());
}
