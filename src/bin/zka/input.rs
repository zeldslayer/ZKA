//! Las rutas que se importan: carpetas, apertura y número de línea.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use zka_core::import::{Encoding, EncodingChoice};

use crate::fail::{Failure, INVALID, SYSTEM};
use crate::text::Lang;

/// Las rutas, con cada carpeta cambiada por sus `.txt`, ordenados por nombre y
/// sin entrar en subcarpetas.
pub fn expand(paths: &[OsString], lang: Lang) -> Result<Vec<PathBuf>, Failure> {
    let mut files = Vec::new();
    for path in paths.iter().map(PathBuf::from) {
        if !path.is_dir() {
            files.push(path);
            continue;
        }
        let found = text_files(&path, lang)?;
        if found.is_empty() {
            let what = lang.pick("carpeta sin archivos .txt", "folder without .txt files");
            let message = format!("{what}: {}", path.display());
            return Err(Failure::new(INVALID, message));
        }
        files.extend(found);
    }
    Ok(files)
}

/// Las entradas `.txt` de una carpeta. Una subcarpeta no cuenta; cualquier otra
/// que no se pueda leer como archivo es un error, no se salta.
fn text_files(folder: &Path, lang: Lang) -> Result<Vec<PathBuf>, Failure> {
    let failed = |error| Failure::read(folder, error);
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(failed)? {
        let path = entry.map_err(failed)?.path();
        let text = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("txt"));
        if !text {
            continue;
        }
        // Sigue los enlaces: uno roto falla aquí.
        let kind = std::fs::metadata(&path).map_err(|error| Failure::read(&path, error))?;
        if kind.is_file() {
            found.push(path);
        } else if !kind.is_dir() {
            let what = lang.pick("no es un archivo", "not a file");
            let message = format!("{what}: {}", path.display());
            return Err(Failure::new(SYSTEM, message));
        }
    }
    found.sort_by(|one, other| one.file_name().cmp(&other.file_name()));
    Ok(found)
}

/// La línea, desde 1, del documento `document` de unas fuentes leídas por
/// líneas, en la última de ellas. Vuelve a leer los archivos; `None` si no se
/// puede saber.
pub fn line_of(paths: &[PathBuf], mut document: usize, choice: EncodingChoice) -> Option<u64> {
    let (failed, before) = paths.split_last()?;
    for path in before {
        let lines = scan(path, choice, usize::MAX).ok()?.err()?;
        document = document.checked_sub(lines)?;
    }
    scan(failed, choice, document).ok()?.ok()
}

/// La línea en que está la línea no vacía número `wanted`, desde 0, o cuántas
/// no vacías hay.
fn scan(path: &Path, choice: EncodingChoice, wanted: usize) -> io::Result<Result<u64, usize>> {
    let mut bytes = BufReader::new(File::open(path)?).bytes();
    let head: Vec<u8> = bytes.by_ref().take(3).collect::<io::Result<_>>()?;
    let (encoding, mark) = match (choice, head.as_slice()) {
        (
            EncodingChoice::Explicit(Encoding::Utf16Le) | EncodingChoice::Automatic,
            [0xFF, 0xFE, ..],
        ) => (Encoding::Utf16Le, 2),
        (
            EncodingChoice::Explicit(Encoding::Utf16Be) | EncodingChoice::Automatic,
            [0xFE, 0xFF, ..],
        ) => (Encoding::Utf16Be, 2),
        (
            EncodingChoice::Explicit(Encoding::Utf8) | EncodingChoice::Automatic,
            [0xEF, 0xBB, 0xBF],
        ) => (Encoding::Utf8, 3),
        (EncodingChoice::Explicit(chosen), _) => (chosen, 0),
        (EncodingChoice::Automatic, _) => (Encoding::Utf8, 0),
    };
    let width = match encoding {
        Encoding::Utf16Le | Encoding::Utf16Be => 2,
        Encoding::Utf8 | Encoding::Windows1252 => 1,
    };
    let mut bytes = head.into_iter().skip(mark).map(Ok).chain(bytes);
    let (mut line, mut found) = (1, 0);
    let (mut started, mut after_carriage_return) = (false, false);
    loop {
        let unit: Vec<u8> = bytes.by_ref().take(width).collect::<io::Result<_>>()?;
        if unit.is_empty() {
            return Ok(Err(found));
        }
        let code = match (encoding, unit.as_slice()) {
            (Encoding::Utf16Le, &[low, 0]) => Some(low),
            (Encoding::Utf16Be, &[0, low]) => Some(low),
            (Encoding::Utf8 | Encoding::Windows1252, &[byte]) => Some(byte),
            _ => None,
        };
        if code == Some(b'\n') && std::mem::take(&mut after_carriage_return) {
            continue;
        }
        after_carriage_return = code == Some(b'\r');
        if matches!(code, Some(b'\r' | b'\n')) {
            line += 1;
            started = false;
        } else if !std::mem::replace(&mut started, true) {
            if found == wanted {
                return Ok(Ok(line));
            }
            found += 1;
        }
    }
}
