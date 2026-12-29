//! U13-B2, punto 1: muertes reales (SIGKILL) a lo largo de una publicación, y
//! otro proceso escribiendo de verdad. El proceso que muere es esta misma
//! prueba, lanzada aparte.
#![cfg(unix)]

#[allow(dead_code)]
mod common;

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use common::Folder;
use rusqlite::Connection;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::{Publication, Store, StoreError};

fn profile(text: &str) -> CorpusProfile {
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams, Family::Trigrams],
    };
    let limits = zka_core::import::Limits {
        max_grapheme_bytes: 65_536,
        max_entries: 10_000_000,
    };
    let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
    builder.add_text(&[text]).unwrap().finish()
}

fn many(count: u32, seed: u64) -> CorpusProfile {
    let mut state = seed + 1;
    let text: String = (0..count)
        .filter_map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            char::from_u32(0x4e00 + (state >> 40) as u32 % 3_000)
        })
        .collect();
    profile(&text)
}

fn added() -> CorpusProfile {
    many(60_000, 7)
}

fn say(line: &str) {
    let mut out = std::io::stdout();
    writeln!(out, "{line}").unwrap();
    out.flush().unwrap();
}

fn wait_to_go() {
    std::io::stdin().read_line(&mut String::new()).unwrap();
}

/// No es una prueba: es lo que hace el proceso que se va a matar.
#[test]
fn child() {
    let Ok(path) = std::env::var("ZKA_DIE_PATH") else {
        return;
    };
    let path = PathBuf::from(path);
    match std::env::var("ZKA_DIE_ROLE").unwrap().as_str() {
        "publish" => {
            let profile = added();
            say("ready");
            wait_to_go();
            let publication = Publication {
                corpus: "c",
                unused: true,
                migrate: false,
            };
            let done = Store::publish_at(&path, publication, &profile, || {
                say("confirming");
                true
            });
            assert!(done.unwrap().is_some());
            say("done");
        }
        role => {
            // Escribe y no confirma: con poca memoria los cambios llegan al
            // archivo, con el bloqueo de quien va a confirmar.
            let connection = Connection::open(&path).unwrap();
            let cache = if role == "spilled" { 1 } else { 100_000 };
            let script = format!(
                "PRAGMA cache_size = {cache}; BEGIN IMMEDIATE;
                 UPDATE grapheme SET id = id + 1000000;"
            );
            connection.execute_batch(&script).unwrap();
            say("ready");
            wait_to_go();
        }
    }
}

struct Running {
    child: Child,
    out: BufReader<ChildStdout>,
    seen: String,
}

impl Running {
    fn new(role: &str, path: &Path) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "child", "--nocapture", "--test-threads=1"])
            .env("ZKA_DIE_PATH", path)
            .env("ZKA_DIE_ROLE", role)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let mut running = Self {
            child,
            out,
            seen: String::new(),
        };
        running.until("ready");
        running
    }

    fn until(&mut self, word: &str) {
        while !self.seen.contains(word) {
            let read = self.out.read_line(&mut self.seen).unwrap();
            assert!(read > 0, "el proceso acabó sin decir {word}: {}", self.seen);
        }
    }

    fn go(&mut self) {
        self.child.stdin.as_mut().unwrap().write_all(b"\n").unwrap();
    }

    /// SIGKILL, y lo que llegó a decir.
    fn kill(mut self) -> String {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
        self.out.read_to_string(&mut self.seen).unwrap();
        self.seen
    }
}

/// Con o sin páginas libres, que se reutilizan sin pasar por el diario.
fn base(folder: &Folder, free: bool) -> PathBuf {
    let path = folder.file(if free { "con.zka" } else { "sin.zka" });
    let mut store = Store::create(&path).unwrap();
    if free {
        store.publish("a", &many(80_000, 1)).unwrap();
        store.publish("b", &many(5_000, 2)).unwrap();
        store.delete("a", 1).unwrap();
    } else {
        store.publish("b", &many(5_000, 2)).unwrap();
    }
    path
}

/// Comprueba lo que queda y lo recupera: `(estaba a medias, tiene lo nuevo)`.
fn after(path: &Path, said: &str, [kept, published]: &[CorpusProfile; 2]) -> (bool, bool) {
    let halfway = Store::interrupted_at(path).unwrap();
    if halfway {
        Store::recover_at(path).unwrap();
    }
    assert!(!Store::interrupted_at(path).unwrap());
    let store = Store::open(path).unwrap();
    store.verify().unwrap();
    let names: Vec<String> = store
        .list()
        .unwrap()
        .into_iter()
        .map(|it| it.corpus)
        .collect();
    assert_eq!(&store.load("b", 1).unwrap(), kept);
    let new = names == ["b", "c"];
    assert!(new || names == ["b"], "{names:?}");
    if new {
        assert_eq!(&store.load("c", 1).unwrap(), published);
        assert!(said.contains("confirming"), "está sin haber confirmado");
    }
    if said.contains("done") {
        assert!(new, "lo confirmado se ha perdido");
    }
    (halfway, new)
}

#[test]
fn killed_at_any_instant_the_store_is_as_before_or_as_after() {
    let folder = Folder::new();
    let work = folder.file("p.zka");
    let expected = [many(5_000, 2), added()];
    for free in [false, true] {
        let original = base(&folder, free);
        let start = || {
            let _ = std::fs::remove_file(folder.file("p.zka-journal"));
            std::fs::copy(&original, &work).unwrap();
            let mut running = Running::new("publish", &work);
            running.go();
            running
        };
        // Cuánto tarda entera y cuánto confirmar.
        let began = Instant::now();
        let mut whole = start();
        whole.until("confirming");
        let writing = began.elapsed();
        whole.until("done");
        let committing = began.elapsed() - writing;
        whole.kill();

        let mut found = Vec::new();
        for step in 0..24 {
            let running = start();
            std::thread::sleep(writing * step / 24);
            found.push(after(&work, &running.kill(), &expected));
        }
        for step in 0..48u32 {
            let mut running = start();
            running.until("confirming");
            std::thread::sleep(committing * step / 40);
            found.push(after(&work, &running.kill(), &expected));
        }
        let halfway = found.iter().filter(|it| it.0).count();
        let new = found.iter().filter(|it| it.1).count();
        println!(
            "libres {free}: {} muertes, {halfway} a medias, {new} con lo nuevo, \
             escribir {writing:?}, confirmar {committing:?}",
            found.len()
        );
        assert!(halfway > 0, "ninguna muerte dejó nada a medias");
        assert!(new > 0 && new < found.len());
    }
}

#[test]
fn another_process_writing_is_busy_and_when_it_dies_it_is_recovered() {
    for role in ["spilled", "reserved"] {
        let folder = Folder::new();
        let original = base(&folder, false);
        let work = folder.file("p.zka");
        std::fs::copy(&original, &work).unwrap();
        let other = Running::new(role, &work);
        let journal = folder.file("p.zka-journal");
        let left = || {
            (
                std::fs::read(&work).unwrap(),
                std::fs::read(&journal).unwrap(),
            )
        };
        let before = left();
        let found = Store::interrupted_at(&work);
        assert!(matches!(found, Err(StoreError::Busy)), "{role}: {found:?}");
        let found = Store::recover_at(&work);
        assert!(matches!(found, Err(StoreError::Busy)), "{role}: {found:?}");
        assert_eq!(left(), before, "{role}");
        other.kill();
        std::thread::sleep(Duration::from_millis(50));
        let (halfway, new) = after(&work, "", &[many(5_000, 2), added()]);
        assert_eq!((halfway, new), (role == "spilled", false));
    }
}
