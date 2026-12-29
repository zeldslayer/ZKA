//! U13-B: escribir sin pisar un proyecto e importar archivos, fuera de la
//! consola.

mod common;

use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};

use common::Folder;
use zka_core::files::{self, Destination, ExpandError, Links, Reading, WriteError};
use zka_core::import::ImportError;
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;

fn builder() -> ProfileBuilder {
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams],
    };
    let limits = zka_core::import::Limits {
        max_grapheme_bytes: 65_536,
        max_entries: 1_000,
    };
    ProfileBuilder::new(configuration, PartitionCount::default(), limits)
}

#[test]
fn a_file_is_written_whole_and_the_project_is_never_the_destination() {
    let folder = Folder::new();
    let project = folder.file("p.zka");
    std::fs::write(&project, "proyecto").unwrap();
    let to = |path, overwrite| Destination {
        path,
        overwrite,
        keep: Some(project.as_path()),
    };
    let report = folder.file("informe.txt");
    let written = files::write(to(&report, false), |out| out.write_all(b"uno"));
    assert!(written.is_ok());
    let again = files::write(to(&report, false), |out| out.write_all(b"dos"));
    assert!(matches!(again, Err(WriteError::Exists(_))));
    // Un fallo a medias no deja nada ni cambia lo que había.
    let failed = files::write(to(&report, true), |out| {
        out.write_all(b"tres")?;
        Err(io::Error::other("a medias"))
    });
    assert!(matches!(failed, Err(WriteError::Failed(..))));
    let project_itself = files::write(to(&project, true), |out| out.write_all(b"no"));
    assert!(matches!(project_itself, Err(WriteError::IsProject(_))));
    let journal = folder.file("p.zka-wal");
    let journal = files::protect(&journal, Some(&project), Links::Kept);
    assert!(matches!(journal, Err(WriteError::IsJournal(_))));
    let database = folder.file("otra");
    std::fs::write(&database, b"SQLite format 3\0resto").unwrap();
    let database = files::protect(&database, Some(&project), Links::Kept);
    assert!(matches!(database, Err(WriteError::IsDatabase(_))));
    assert_eq!(std::fs::read_to_string(&report).unwrap(), "uno");
    assert_eq!(std::fs::read_to_string(&project).unwrap(), "proyecto");
    assert_eq!(folder.names(), ["informe.txt", "otra", "p.zka"]);
}

#[test]
fn a_folder_is_its_txt_files_in_order_of_name() {
    let folder = Folder::new();
    for name in ["b.txt", "a.TXT", "c.md"] {
        std::fs::write(folder.file(name), "x").unwrap();
    }
    std::fs::create_dir(folder.file("d.txt")).unwrap();
    let found = files::expand(&[folder.path()]).unwrap();
    assert_eq!(found, [folder.file("a.TXT"), folder.file("b.txt")]);
    let empty = Folder::new();
    let nothing = files::expand(&[empty.path()]);
    assert!(matches!(nothing, Err(ExpandError::NoText(_))));
}

/// Cuenta lo leído y, desde fuera, puede cortar.
struct Watched<'a, R> {
    source: R,
    read: &'a AtomicU64,
    most: u64,
}

impl<R: Read> Read for Watched<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.read.load(Ordering::Relaxed) >= self.most {
            return Err(io::Error::other("cancelado"));
        }
        let found = self.source.read(buffer)?;
        self.read.fetch_add(found as u64, Ordering::Relaxed);
        Ok(found)
    }
}

#[test]
fn importing_counts_the_bytes_and_can_be_stopped_from_outside() {
    let folder = Folder::new();
    let path = folder.file("a.txt");
    std::fs::write(&path, "uno\ndos\n").unwrap();
    for (lines, documents, weight) in [(false, 1, 1), (true, 2, 2)] {
        let read = AtomicU64::new(0);
        let halves = AtomicU64::new(0);
        let reading = Reading {
            lines,
            ..Reading::default()
        };
        let paths = [path.clone()];
        let found = files::add(builder(), &paths, reading, |file, per_byte| {
            halves.store(per_byte, Ordering::Relaxed);
            Watched {
                source: file,
                read: &read,
                most: u64::MAX,
            }
        });
        assert_eq!(found.unwrap().finish().documents(), documents);
        // Un archivo entero se lee dos veces y por líneas una.
        assert_eq!(halves.load(Ordering::Relaxed), weight);
        assert_eq!(read.load(Ordering::Relaxed), 16 / weight);
    }
    let read = AtomicU64::new(0);
    let stopped = files::add(
        builder(),
        std::slice::from_ref(&path),
        Reading::default(),
        |file, _| Watched {
            source: file,
            read: &read,
            most: 0,
        },
    );
    let failure = stopped.err().unwrap();
    assert_eq!(failure.path, path);
    assert!(matches!(failure.cause, ImportError::Read(_)));
}

#[test]
fn a_bad_line_is_told_with_its_file_and_number() {
    let folder = Folder::new();
    let (good, bad) = (folder.file("a.txt"), folder.file("b.txt"));
    std::fs::write(&good, "bien\n").unwrap();
    std::fs::write(&bad, b"una\n\notra\n\xff\n").unwrap();
    let reading = Reading {
        lines: true,
        ..Reading::default()
    };
    let paths = [good, bad.clone()];
    let failure = files::add(builder(), &paths, reading, |file, _| file)
        .err()
        .unwrap();
    assert_eq!((failure.path, failure.line), (bad, Some(4)));
}
