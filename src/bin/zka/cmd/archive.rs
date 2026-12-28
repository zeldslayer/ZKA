//! `project export` y `project import`: el respaldo del proyecto entero en un
//! ZIP (Q21).

use std::fs::File;
use std::io::{self, BufReader, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;

use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};
use zka_core::store::{Store, StoreError};

use crate::args::Args;
use crate::fail::{Failure, INVALID, SYSTEM};
use crate::output::{Destination, Draft};
use crate::project::Project;
use crate::text::Lang;
use crate::{confirm, note};

/// La única entrada que se restaura.
const PROJECT: &str = "project.zka";

/// Los primeros bytes de toda base de SQLite.
const SQLITE_HEADER: &[u8] = b"SQLite format 3\0";

/// Bytes descomprimidos que se admiten: el ZIP puede declarar otra cosa.
const LARGEST_PROJECT: u64 = 16 << 30;

const README: &str = "\
Zeldslayer Keyboard Analyzer (ZKA): respaldo estadístico de un proyecto.

Contiene project.zka, una copia comprobada del proyecto: nombres de corpus y de
compuestos, reglas, grafemas, conteos de n-gramas y de documentos y, salvo en los
corpus a los que se les retiraron, las huellas de los documentos. Si hay
tablas importadas (estadística externa), también sus nombres, procedencias y tablas de n-gramas.
Los textos originales no están porque ZKA no los guarda, pero los n-gramas y las
huellas pueden revelar partes de ellos o qué documentos se usaron.

Para restaurarlo, en un archivo de proyecto que no exista:
    zka --project proyecto.zka project import RESPALDO.zip


Zeldslayer Keyboard Analyzer (ZKA): statistical backup of a project.

It holds project.zka, a verified copy of the project: corpus and composite names,
rules, graphemes, n-gram and document counts and, except for the corpora they were
removed from, the fingerprints of the documents. If tables were imported
(external statistics), also their names, sources and n-gram tables.
The original texts are not here because ZKA does not keep them, but n-grams and
fingerprints can reveal parts of them or which documents were used.

To restore it, into a project file that does not exist:
    zka --project project.zka project import BACKUP.zip
";

pub fn export(
    project: &Project,
    destination: &Path,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let store = project.open()?;
    let written = Destination {
        path: destination,
        overwrite: args.flag("--overwrite"),
        keep: Some(&project.path),
    };
    let draft = Draft::beside(written, lang)?;
    let copy = draft.path(PROJECT);
    store.back_up(&copy)?;
    let archive = draft.path("respaldo.zip");
    pack(&copy, &archive).map_err(|error| {
        let what = lang.pick("no se pudo escribir", "could not write");
        let path = destination.display();
        Failure::new(SYSTEM, format!("{what} {path}: {error}"))
    })?;
    draft.publish("respaldo.zip")?;
    let what = lang.pick("respaldo creado", "backup created");
    confirm(&format!("{what}: {}", destination.display()), lang);
    let warning = lang.pick("aviso", "warning");
    let holds = lang.pick(
        "contiene el proyecto entero, con las huellas de documentos que conserve; \
         los n-gramas pueden revelar partes de los textos",
        "holds the whole project, with whatever document fingerprints it keeps; \
         n-grams can reveal parts of the texts",
    );
    note(&format!("{warning}: {} {holds}", destination.display()));
    Ok(())
}

/// El ZIP con la copia y su explicación; queda cerrado.
fn pack(copy: &Path, archive: &Path) -> io::Result<()> {
    let mut source = File::open(copy)?;
    // ZIP64 solo si hace falta.
    let large = source.metadata()?.len() >= u64::from(u32::MAX);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut zip = ZipWriter::new(File::create(archive)?);
    zip.start_file(PROJECT, options.large_file(large))?;
    io::copy(&mut source, &mut zip)?;
    zip.start_file("README.txt", options)?;
    io::Write::write_all(&mut zip, README.as_bytes())?;
    zip.finish()?.sync_all()
}

pub fn import(project: &Project, source: &Path, lang: Lang) -> Result<(), Failure> {
    let draft = project.draft()?;
    let extracted = draft.path(PROJECT);
    unpack(source, &extracted, lang)?;
    // Se comprueba antes de darle el nombre; lo que este programa no lee de un
    // proyecto sano se restaura igual, como al respaldarlo.
    // Uno de la versión anterior se migra antes de darle el nombre.
    let migrated = match Store::open(&extracted) {
        Err(StoreError::Outdated) => Store::migrate(&extracted),
        _ => Ok(false),
    };
    let migrated = migrated
        .and_then(|migrated| Ok((migrated, Store::open(&extracted)?)))
        .and_then(|(migrated, store)| match store.verify() {
            Err(StoreError::Incompatible { .. }) => Ok(migrated),
            verified => verified.map(|()| migrated),
        })
        .map_err(|error| Failure::Project {
            path: source.to_owned(),
            error,
        })?;
    project.publish_draft(draft, PROJECT)?;
    if migrated {
        note(lang.pick(
            "el proyecto del respaldo era de la versión anterior y se ha migrado al formato 3",
            "the project in the backup was from the earlier version and was migrated to format 3",
        ));
    }
    let what = lang.pick("proyecto restaurado", "project restored");
    confirm(&format!("{what}: {}", project.path.display()), lang);
    Ok(())
}

/// Saca la entrada `project.zka` y ninguna otra.
fn unpack(source: &Path, destination: &Path, lang: Lang) -> Result<(), Failure> {
    let wrong = |es: &str, en: &str| {
        let what = lang.pick(es, en);
        Failure::new(INVALID, format!("{}: {what}", source.display()))
    };
    let broken = |_| wrong("no es un ZIP que se pueda leer", "it is not a readable ZIP");
    let absent = || {
        wrong(
            "no es un respaldo de ZKA: no tiene project.zka",
            "it is not a ZKA backup: it has no project.zka",
        )
    };
    let file = File::open(source).map_err(|error| Failure::read(source, error))?;
    let mut archive = ZipArchive::new(file).map_err(broken)?;
    // La biblioteca se queda con una sola de las entradas de cada nombre.
    if archive.has_duplicate_names() {
        let start = archive.central_directory_start();
        let found = entries_named(source, start, PROJECT.as_bytes())
            .map_err(|error| Failure::read(source, error))?;
        if found > 1 {
            return Err(wrong(
                "tiene más de un project.zka",
                "it has more than one project.zka",
            ));
        }
    }
    let mut entry = archive.by_name(PROJECT).map_err(|error| match error {
        ZipError::FileNotFound => absent(),
        other => broken(other),
    })?;
    if entry.is_symlink() {
        return Err(absent());
    }
    let system = |error: io::Error| {
        let what = lang.pick("no se pudo escribir", "could not write");
        let path = destination.display();
        Failure::new(SYSTEM, format!("{what} {path}: {error}"))
    };
    let unreadable = || wrong("no es un ZIP que se pueda leer", "it is not a readable ZIP");
    // Lo que no empieza como una base de SQLite no se descomprime.
    let mut head = Vec::new();
    let header = SQLITE_HEADER.len() as u64;
    let found = (&mut entry).take(header).read_to_end(&mut head);
    found.map_err(|_| unreadable())?;
    if head != SQLITE_HEADER {
        return Err(Failure::Project {
            path: source.to_owned(),
            error: StoreError::NotAStore,
        });
    }
    let mut out = File::create(destination).map_err(system)?;
    copy_at_most(head.as_slice().chain(entry), &mut out, LARGEST_PROJECT).map_err(|error| {
        match error {
            Extraction::Read => unreadable(),
            Extraction::TooLarge => wrong(
                "project.zka es demasiado grande",
                "project.zka is too large",
            ),
            Extraction::Write(error) => system(error),
        }
    })?;
    out.sync_all().map_err(system)
}

/// Cuántas entradas del directorio central, que empieza en `start`, tienen ese
/// nombre.
fn entries_named(source: &Path, start: u64, wanted: &[u8]) -> io::Result<usize> {
    let mut file = BufReader::new(File::open(source)?);
    file.seek(SeekFrom::Start(start))?;
    let (mut found, mut header) = (0, [0; 46]);
    while file.read_exact(&mut header).is_ok() && header.starts_with(b"PK\x01\x02") {
        let length = |at: usize| u16::from_le_bytes([header[at], header[at + 1]]);
        let mut name = vec![0; length(28).into()];
        file.read_exact(&mut name)?;
        found += usize::from(name == wanted);
        file.seek_relative(i64::from(length(30)) + i64::from(length(32)))?;
    }
    Ok(found)
}

enum Extraction {
    Read,
    Write(io::Error),
    TooLarge,
}

/// Copia hasta `limit` bytes; si hay más, falla sin escribirlos.
fn copy_at_most(mut source: impl Read, out: &mut impl Write, limit: u64) -> Result<(), Extraction> {
    let mut buffer = vec![0; 1 << 16];
    let mut copied = 0_u64;
    loop {
        let found = match source.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(found) => found,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return Err(Extraction::Read),
        };
        copied = copied.saturating_add(found as u64);
        if copied > limit {
            return Err(Extraction::TooLarge);
        }
        out.write_all(&buffer[..found]).map_err(Extraction::Write)?;
    }
}

#[cfg(test)]
mod tests {
    //! El límite real no se puede alcanzar en una prueba.
    use super::*;

    #[test]
    fn extraction_stops_at_the_real_decompressed_size() {
        let source = [7_u8; 100_000];
        let mut out = Vec::new();
        assert!(copy_at_most(&source[..], &mut out, 100_000).is_ok());
        assert_eq!(out, source);
        out.clear();
        let stopped = copy_at_most(&source[..], &mut out, 99_999);
        assert!(matches!(stopped, Err(Extraction::TooLarge)));
        assert!(out.len() < source.len());
        // Sin fin.
        let endless = copy_at_most(io::repeat(0), &mut io::sink(), 1 << 20);
        assert!(matches!(endless, Err(Extraction::TooLarge)));
    }
}
