//! Correcciones de la revisión de U7: `docs/ENCARGO-U7E.md`.

mod zka_common;
use zka_common::{stderr, Dir};

#[test]
fn projects_created_at_the_same_time_lose_nothing_and_are_never_seen_half_made() {
    let dir = Dir::new("creación simultánea");
    for round in 0..40 {
        let project = format!("p{round}.zka");
        let names: Vec<String> = (0..8).map(|n| format!("c{n}")).collect();
        let running: Vec<_> = names
            .iter()
            .map(|name| {
                let arguments = ["--project", &project, "corpus", "text", name, "x"];
                let mut command = dir.command();
                command.args(arguments);
                command.stderr(std::process::Stdio::piped());
                command.stdout(std::process::Stdio::null());
                command.spawn().unwrap()
            })
            .collect();
        let outputs: Vec<_> = running
            .into_iter()
            .map(|child| child.wait_with_output().unwrap())
            .collect();
        let listed = dir.ok(&["--project", &project, "corpus", "list"]);
        for (name, output) in names.iter().zip(outputs) {
            match output.status.code() {
                Some(0) => assert!(
                    listed.split_whitespace().any(|word| word == name),
                    "{name}: {listed}"
                ),
                code => assert_eq!(code, Some(6), "{}", stderr(&output)),
            }
        }
    }
    let left = std::fs::read_dir(&dir.0).unwrap();
    assert_eq!(left.count(), 40);
}
