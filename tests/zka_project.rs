//! `project`, y qué archivo es el proyecto.

mod zka_common;
use zka_common::{assert_english, stderr, Dir};

#[test]
fn a_project_is_created_checked_and_backed_up() {
    let dir = Dir::new("proyecto");
    for arguments in [
        &["project", "info"][..],
        &["project", "verify"],
        &["project", "backup", "copia.zka"],
        &["corpus", "list"],
        &["corpus", "rename", "a", "b"],
    ] {
        dir.fails(3, arguments);
    }
    assert!(!dir.path("proyecto de prueba.zka").exists());
    dir.ok(&["project", "init"]);
    dir.fails(6, &["project", "init"]);
    dir.ok(&["corpus", "text", "a", "x"]);
    let info = dir.ok(&["project", "info"]);
    assert!(info.contains("proyecto de prueba.zka"), "{info}");
    assert!(info.contains("corpus: 1\n"), "{info}");
    assert!(info.contains("compuestos: 0\n"), "{info}");
    assert_english(
        &dir.ok(&["--lang", "en", "project", "info"])
            .replace("proyecto de prueba.zka", ""),
    );
    dir.ok(&["project", "verify"]);
    dir.ok(&["project", "backup", "copia de ñ.zka"]);
    dir.fails(6, &["project", "backup", "copia de ñ.zka"]);
    let copy = dir.ok(&["--project", "copia de ñ.zka", "corpus", "list"]);
    assert_eq!(copy, dir.ok(&["corpus", "list"]));
    dir.fails(1, &["project", "backup", "no existe/copia.zka"]);
    dir.write("dañado.zka", "no");
    dir.fails(5, &["--project", "dañado.zka", "project", "verify"]);
}

#[test]
fn without_option_or_variable_the_project_is_beside_the_program() {
    let dir = Dir::new("junto al programa");
    let folder = dir.path("programa");
    std::fs::create_dir(&folder).unwrap();
    let original = env!("CARGO_BIN_EXE_zka");
    let program = folder.join(std::path::Path::new(original).file_name().unwrap());
    // Enlazar no abre el programa para escribir: se puede ejecutar enseguida.
    std::fs::hard_link(original, &program).unwrap();
    let output = std::process::Command::new(&program)
        .args(["corpus", "text", "a", "x"])
        .current_dir(&dir.0)
        .env_remove("ZKA_PROJECT")
        .env_remove("ZKA_LANG")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(folder.join("zka-project.zka").is_file());
    assert!(!dir.path("zka-project.zka").exists());
}
