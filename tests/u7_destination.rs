//! El destino de una exportación no puede ser el proyecto abierto, se escriba
//! como se escriba.

mod zka_common;
use zka_common::Dir;

const PROJECT: &str = "proyecto de prueba.zka";

/// Las órdenes que escriben un archivo, con su destino.
fn exports(destination: &str) -> [Vec<&str>; 3] {
    [
        vec!["profile", "export", "c", destination],
        vec!["stats", "export", "c", destination, "--format", "csv"],
        vec!["project", "export", destination],
    ]
}

fn refused(dir: &Dir, destination: &str) {
    let before = std::fs::read(dir.path(PROJECT)).unwrap();
    for arguments in exports(destination) {
        for overwrite in [&[][..], &["--overwrite"]] {
            let message = dir.fails(6, &[&arguments[..], overwrite].concat());
            assert!(message.contains("es el proyecto"), "{message}");
            assert_eq!(std::fs::read(dir.path(PROJECT)).unwrap(), before);
        }
    }
}

fn banana(name: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["corpus", "text", "c", "banana"]);
    dir
}

#[test]
fn the_project_is_not_a_destination_by_any_of_its_paths() {
    let dir = banana("destino ruta");
    let absolute = dir.path(PROJECT);
    std::fs::create_dir(dir.path("sub")).unwrap();
    for destination in [
        PROJECT,
        "./proyecto de prueba.zka",
        "sub/../proyecto de prueba.zka",
        absolute.to_str().unwrap(),
    ] {
        refused(&dir, destination);
    }
}

#[test]
fn the_project_is_not_a_destination_through_a_hard_link() {
    let dir = banana("destino enlace duro");
    std::fs::hard_link(dir.path(PROJECT), dir.path("otro nombre")).unwrap();
    refused(&dir, "otro nombre");
    // Una copia no es el proyecto.
    std::fs::copy(dir.path(PROJECT), dir.path("copia")).unwrap();
    dir.ok(&["profile", "export", "c", "copia", "--overwrite"]);
}

#[cfg(unix)]
#[test]
fn the_project_is_not_a_destination_through_a_symbolic_link() {
    let dir = banana("destino enlace");
    std::os::unix::fs::symlink(PROJECT, dir.path("atajo")).unwrap();
    refused(&dir, "atajo");
    assert!(std::fs::symlink_metadata(dir.path("atajo"))
        .unwrap()
        .is_symlink());
}
