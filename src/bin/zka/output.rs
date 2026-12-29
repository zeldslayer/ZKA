//! La escritura de archivos con las frases y los códigos de la consola.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use zka_core::files::{self, WriteError};
pub use zka_core::files::{Destination, Draft, SIDECARS};

use crate::fail::{Failure, CONFLICT, SYSTEM};
use crate::text::Lang;

/// El código y la frase de por qué no se escribió.
pub fn failure(error: WriteError, lang: Lang) -> Failure {
    let conflict = |es: &str, en: &str, path: &Path| {
        let what = lang.pick(es, en);
        Failure::new(CONFLICT, format!("{what}: {}", path.display()))
    };
    match error {
        WriteError::IsProject(path) => conflict(
            "el destino es el proyecto",
            "the destination is the project",
            &path,
        ),
        WriteError::IsJournal(path) => conflict(
            "el destino es un diario del proyecto",
            "the destination is a journal of the project",
            &path,
        ),
        WriteError::IsDatabase(path) => conflict(
            "el destino es una base de SQLite, como un proyecto",
            "the destination is an SQLite database, like a project",
            &path,
        ),
        WriteError::Exists(path) => conflict(
            "el archivo ya existe (se reemplaza con --overwrite)",
            "the file already exists (--overwrite replaces it)",
            &path,
        ),
        WriteError::Failed(path, error) => {
            let what = lang.pick("no se pudo escribir", "could not write");
            let path = path.display();
            Failure::new(SYSTEM, format!("{what} {path}: {error}"))
        }
    }
}

pub fn draft(destination: Destination<'_>, lang: Lang) -> Result<Draft<'_>, Failure> {
    Draft::beside(destination).map_err(|error| failure(error, lang))
}

pub fn not_the_project(path: &Path, project: &Path, lang: Lang) -> Result<(), Failure> {
    files::not_the_project(path, project).map_err(|error| failure(error, lang))
}

/// Escribe el archivo que `content` rellena.
pub fn write(
    destination: Destination<'_>,
    lang: Lang,
    content: impl FnOnce(&mut BufWriter<File>) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let written = files::write_unless(destination, |out| match content(out) {
        Err(Failure::Io(error)) => Err(error),
        other => Ok(other),
    });
    written.map_err(|error| failure(error, lang))?
}
