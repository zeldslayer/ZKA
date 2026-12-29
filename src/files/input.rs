//! Las rutas que se importan: carpetas, apertura y número de línea.

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use crate::import::{Encoding, EncodingChoice, ImportError, InvalidPolicy, Limits, Options};
use crate::profile::{ProfileBuilder, Source};
use crate::statistics::Family;

/// Con lo que se cuenta si no se pide otra cosa.
pub const DEFAULT_LIMITS: Limits = Limits {
    max_grapheme_bytes: 65_536,
    max_entries: 20_000_000,
};

/// Las familias que se cuentan si no se piden otras: n1, n2, n3 y s1.
pub const DEFAULT_FAMILIES: [Family; 4] = [
    Family::Unigrams,
    Family::Bigrams,
    Family::Trigrams,
    Family::Skipgrams(std::num::NonZeroUsize::MIN),
];

/// Por qué no se sabe qué archivos se importan. Cada uno dice la ruta.
#[derive(Debug)]
pub enum ExpandError {
    /// No se pudo recorrer una carpeta o mirar una de sus entradas.
    Unreadable(PathBuf, io::Error),
    /// Una carpeta sin archivos `.txt`.
    NoText(PathBuf),
    /// Una entrada `.txt` que no es un archivo ni una carpeta.
    NotAFile(PathBuf),
}

/// Las rutas, con cada carpeta cambiada por sus `.txt`, ordenados por nombre y
/// sin entrar en subcarpetas.
pub fn expand(paths: &[impl AsRef<Path>]) -> Result<Vec<PathBuf>, ExpandError> {
    let mut files = Vec::new();
    for path in paths.iter().map(AsRef::as_ref) {
        if !path.is_dir() {
            files.push(path.to_owned());
            continue;
        }
        let found = text_files(path)?;
        if found.is_empty() {
            return Err(ExpandError::NoText(path.to_owned()));
        }
        files.extend(found);
    }
    Ok(files)
}

/// Las entradas `.txt` de una carpeta. Una subcarpeta no cuenta; cualquier otra
/// que no se pueda leer como archivo es un error, no se salta.
fn text_files(folder: &Path) -> Result<Vec<PathBuf>, ExpandError> {
    let failed = |error| ExpandError::Unreadable(folder.to_owned(), error);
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
        let kind = std::fs::metadata(&path)
            .map_err(|error| ExpandError::Unreadable(path.clone(), error))?;
        if kind.is_file() {
            found.push(path);
        } else if !kind.is_dir() {
            return Err(ExpandError::NotAFile(path));
        }
    }
    found.sort_by(|one, other| one.file_name().cmp(&other.file_name()));
    Ok(found)
}

/// Cómo se leen los archivos.
#[derive(Debug, Clone, Copy)]
pub struct Reading {
    /// Cada línea es un documento; si no, cada archivo.
    pub lines: bool,
    /// La codificación.
    pub encoding: EncodingChoice,
    /// Qué se hace con lo que no vale.
    pub invalid: InvalidPolicy,
}

impl Default for Reading {
    fn default() -> Self {
        Self {
            lines: false,
            encoding: EncodingChoice::Automatic,
            invalid: InvalidPolicy::Reject,
        }
    }
}

/// El archivo que no se pudo añadir y por qué.
#[derive(Debug)]
pub struct ReadFailure {
    /// El archivo.
    pub path: PathBuf,
    /// La línea, desde 1, si el fallo está en una y se sabe.
    pub line: Option<u64>,
    /// La causa.
    pub cause: ImportError,
}

/// Añade los archivos, en orden, al perfil en construcción. Cada lectura pasa
/// por lo que devuelva `wrap`, que recibe el archivo abierto y cuántas mitades
/// de byte del total vale cada byte leído: 1 si el archivo se lee dos veces y 2
/// si una. Así se cuenta lo leído desde fuera, y se cancela fallando con un
/// error que no sea [`io::ErrorKind::Interrupted`], que se reintentaría.
pub fn add<R: Read>(
    mut builder: ProfileBuilder,
    files: &[PathBuf],
    reading: Reading,
    wrap: impl Fn(File, u64) -> R,
) -> Result<ProfileBuilder, ReadFailure> {
    let options = Options {
        encoding: reading.encoding,
        invalid: reading.invalid,
        // Por línea hay que retener el texto; un archivo entero no.
        max_text_bytes: if reading.lines { 256 << 20 } else { usize::MAX },
    };
    let failure = |path: &Path, line, cause| ReadFailure {
        path: path.to_owned(),
        line,
        cause,
    };
    for (at, path) in files.iter().enumerate() {
        builder = if reading.lines {
            let file =
                File::open(path).map_err(|error| failure(path, None, ImportError::Read(error)))?;
            let added = builder.add_lines(wrap(file, 2), options);
            added.map_err(|error| {
                let read = &files[..=at];
                let line = in_a_line(&error.cause)
                    .then(|| line_of(read, error.document, options.encoding))
                    .flatten();
                failure(path, line, error.cause)
            })?
        } else {
            let open = || Ok(wrap(File::open(path)?, 1));
            let added = builder.add_file(Source { open, options });
            added.map_err(|error| failure(path, None, error.cause))?
        };
    }
    Ok(builder)
}

/// El fallo está en una línea, no en el archivo o en el corpus enteros.
fn in_a_line(cause: &ImportError) -> bool {
    matches!(
        cause,
        ImportError::Invalid { .. }
            | ImportError::Truncated { .. }
            | ImportError::TooLarge { .. }
            | ImportError::GraphemeTooLong { .. }
            | ImportError::TooManyEntries { .. }
            | ImportError::CountOverflow
    )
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
