//! `corpus import`: archivos y carpetas convertidos en un corpus.

use std::ffi::OsString;
use std::fs::File;
use std::io::Stderr;
use std::path::PathBuf;

use zka_core::import::{Encoding, EncodingChoice, ImportError, InvalidPolicy, Options};
use zka_core::profile::{CorpusProfile, ProfileBuilder, Source};

use crate::args::Args;
use crate::fail::Failure;
use crate::input;
use crate::progress::Meter;
use crate::text::{self, Lang};

/// Las opciones que dicen cómo leer los archivos.
pub const FILE_OPTIONS: &[&str] = &["--encoding", "--lines", "--replace-invalid"];

/// Cómo se leen los archivos.
struct Reading {
    lines: bool,
    options: Options,
}

impl Reading {
    fn from(args: &Args, lang: Lang) -> Result<Self, Failure> {
        let encoding = encoding(args, lang)?;
        let lines = args.flag("--lines");
        Ok(Self {
            lines,
            options: Options {
                encoding,
                invalid: if args.flag("--replace-invalid") {
                    InvalidPolicy::Replace
                } else {
                    InvalidPolicy::Reject
                },
                // Por línea hay que retener el texto; un archivo entero no.
                max_text_bytes: if lines { 256 << 20 } else { usize::MAX },
            },
        })
    }
}

/// El valor de `--encoding`.
pub fn encoding(args: &Args, lang: Lang) -> Result<EncodingChoice, Failure> {
    Ok(match args.text("--encoding", lang)? {
        None | Some("auto") => EncodingChoice::Automatic,
        Some("utf-8") => EncodingChoice::Explicit(Encoding::Utf8),
        Some("utf-16le") => EncodingChoice::Explicit(Encoding::Utf16Le),
        Some("utf-16be") => EncodingChoice::Explicit(Encoding::Utf16Be),
        Some("windows-1252") => EncodingChoice::Explicit(Encoding::Windows1252),
        Some(_) => return Err(text::invalid("--encoding", lang)),
    })
}

/// Añade las rutas al perfil en construcción. El fallo dice qué ruta y, por
/// líneas, qué línea.
pub fn add(
    builder: ProfileBuilder,
    paths: &[OsString],
    args: &Args,
    lang: Lang,
) -> Result<CorpusProfile, Failure> {
    let reading = Reading::from(args, lang)?;
    let files = input::expand(paths, lang)?;
    let meter = Meter::on_stderr(lang);
    let profile = read(builder, &files, &reading, &meter);
    meter.end();
    profile
}

fn read(
    mut builder: ProfileBuilder,
    files: &[PathBuf],
    reading: &Reading,
    meter: &Meter<Stderr>,
) -> Result<CorpusProfile, Failure> {
    for (at, path) in files.iter().enumerate() {
        builder = if reading.lines {
            let file = File::open(path).map_err(|error| Failure::read(path, error))?;
            let added = builder.add_lines(meter.reader(file, 2), reading.options);
            added.map_err(|error| {
                let read = &files[..=at];
                let line = in_a_line(&error.cause)
                    .then(|| input::line_of(read, error.document, reading.options.encoding))
                    .flatten();
                Failure::reading(path.clone(), line, error.cause)
            })?
        } else {
            let open = || Ok(meter.reader(File::open(path)?, 1));
            let options = reading.options;
            let added = builder.add_file(Source { open, options });
            added.map_err(|error| Failure::reading(path.clone(), None, error.cause))?
        };
    }
    Ok(builder.finish())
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
