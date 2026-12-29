//! Las frases de la ventana al leer y escribir archivos; cómo se hace, y la
//! protección de los proyectos, son los de `zka_core::files`.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use zka_core::files::{write, write_unless, Destination, Links, WriteError};
use zka_core::presentation::foreign::visible;

use crate::{Problem, ProblemKind};

pub(crate) use zka_core::files::{
    followed, read, same_file, with_suffix, SIDECARS, SQLITE_HEADER as SQLITE,
};

pub(crate) fn shown(path: &Path) -> String {
    visible(&path.display().to_string())
}

pub(crate) fn said(error: WriteError) -> Problem {
    let refused = |what: &str, path: &Path| Problem::refused(format!("{what}: {}", shown(path)));
    match error {
        WriteError::IsProject(path) => refused("el destino es el proyecto", &path),
        WriteError::IsJournal(path) => refused("el destino es un diario del proyecto", &path),
        WriteError::IsDatabase(path) => {
            refused("el destino es una base de SQLite, como un proyecto", &path)
        }
        WriteError::Exists(path) => Problem::new(
            ProblemKind::Exists,
            format!("el archivo ya existe: {}", shown(&path)),
        ),
        WriteError::Failed(path, error) => {
            Problem::refused(format!("no se pudo escribir {}: {error}", shown(&path)))
        }
    }
}

/// Escribe `bytes` entero o nada, sin protegerlo: es para los archivos propios.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8], overwrite: bool) -> io::Result<()> {
    let destination = Destination {
        path,
        overwrite,
        keep: None,
    };
    write(destination, |out| out.write_all(bytes)).map_err(|error| match error {
        WriteError::Failed(_, error) => error,
        _ => io::Error::from(io::ErrorKind::AlreadyExists),
    })
}

/// Escribe para quien lo pide: protegido, atómico y con su frase.
pub(crate) fn publish_file(
    path: &Path,
    bytes: &[u8],
    overwrite: bool,
    project: Option<&Path>,
) -> Result<(), Problem> {
    publish_with(path, overwrite, project, |out| {
        out.write_all(bytes).map(Ok::<(), std::convert::Infallible>)
    })?
    .unwrap_or_else(|never| match never {});
    Ok(())
}

/// Como [`publish_file`], con lo que `fill` escriba; si devuelve un error
/// propio, no queda nada.
pub(crate) fn publish_with<E>(
    path: &Path,
    overwrite: bool,
    project: Option<&Path>,
    fill: impl FnOnce(&mut dyn Write) -> io::Result<Result<(), E>>,
) -> Result<Result<(), E>, Problem> {
    // Ni mirarlo: se soltarían los bloqueos de quien escribe.
    if let Some(what) = crate::project::being_written(path) {
        return Err(Problem::refused(what));
    }
    // Un enlace que lleve a un diario del proyecto también lo es.
    zka_core::files::protect(path, project, Links::Followed).map_err(said)?;
    if !overwrite && fs::symlink_metadata(path).is_ok() {
        return Err(said(WriteError::Exists(path.to_owned())));
    }
    // Renombrar encima se saltaría la protección.
    if fs::metadata(path).is_ok_and(|found| found.permissions().readonly()) {
        return Err(Problem::refused(format!(
            "el archivo es de solo lectura, no se reemplaza: {}",
            shown(path)
        )));
    }
    // El proyecto ya está comprobado, con sus enlaces seguidos.
    let destination = Destination {
        path,
        overwrite,
        keep: None,
    };
    write_unless(destination, |out| fill(out)).map_err(said)
}
