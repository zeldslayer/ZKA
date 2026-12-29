//! `corpus import`: archivos y carpetas convertidos en un corpus.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use zka_core::files::{self, ExpandError, Reading};
use zka_core::import::{Encoding, EncodingChoice, ImportError, InvalidPolicy};
use zka_core::profile::{CorpusProfile, ProfileBuilder};

use crate::args::Args;
use crate::fail::{Failure, INVALID, SYSTEM};
use crate::progress::Meter;
use crate::text::{self, Lang};

/// Las opciones que dicen cómo leer los archivos.
pub const FILE_OPTIONS: &[&str] = &["--encoding", "--lines", "--replace-invalid"];

fn reading(args: &Args, lang: Lang) -> Result<Reading, Failure> {
    let encoding = encoding(args, lang)?;
    Ok(Reading {
        lines: args.flag("--lines"),
        encoding,
        invalid: if args.flag("--replace-invalid") {
            InvalidPolicy::Replace
        } else {
            InvalidPolicy::Reject
        },
    })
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
    let reading = reading(args, lang)?;
    let files = expand(paths, lang)?;
    let meter = Meter::on_stderr(lang);
    let wrap = |file, weight| meter.reader(file, weight);
    let added = files::add(builder, &files, reading, wrap);
    let profile = added.map(ProfileBuilder::finish);
    meter.end();
    profile.map_err(|failed| Failure::reading(failed.path, failed.line, failed.cause))
}

/// Las rutas de los archivos, o por qué no se saben.
fn expand(paths: &[OsString], lang: Lang) -> Result<Vec<PathBuf>, Failure> {
    let said = |es: &str, en: &str, code, path: &Path| {
        let what = lang.pick(es, en);
        Failure::new(code, format!("{what}: {}", path.display()))
    };
    files::expand(paths).map_err(|error| match error {
        ExpandError::Unreadable(path, error) => {
            Failure::reading(path, None, ImportError::Read(error))
        }
        ExpandError::NoText(path) => said(
            "carpeta sin archivos .txt",
            "folder without .txt files",
            INVALID,
            &path,
        ),
        ExpandError::NotAFile(path) => said("no es un archivo", "not a file", SYSTEM, &path),
    })
}
