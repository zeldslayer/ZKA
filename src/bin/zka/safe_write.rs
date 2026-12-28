//! Escritura de un archivo sin dejarlo a medias: se escribe en un temporal junto
//! al destino y solo al final se le da su nombre.

use std::fs::{self, File};
use std::io::{self, BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::fail::{Failure, CONFLICT, SYSTEM};
use crate::text::Lang;

/// El temporal, que se borra si no llegó a ser el destino.
struct Temporary(PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        // Tras renombrarlo ya no existe.
        let _ = fs::remove_file(&self.0);
    }
}

/// Escribe en `path` lo que dé `content`. Sin `overwrite`, un destino que existe
/// es un conflicto. Si algo falla, el destino queda como estaba y no queda nada
/// nuevo.
pub fn write(
    path: &Path,
    overwrite: bool,
    lang: Lang,
    content: impl FnOnce(&mut BufWriter<File>) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let exists = || {
        let what = lang.pick(
            "el archivo ya existe; para sustituirlo, --overwrite",
            "the file already exists; to replace it, --overwrite",
        );
        Failure::new(CONFLICT, format!("{what}: {}", path.display()))
    };
    let failed = |error: io::Error| {
        let what = lang.pick("no se pudo escribir", "could not write");
        Failure::new(SYSTEM, format!("{what} {}: {error}", path.display()))
    };
    if !overwrite && fs::symlink_metadata(path).is_ok() {
        return Err(exists());
    }
    // El orden importa: el archivo se cierra antes de borrar el temporal, como
    // pide Windows.
    let (temporary, file) = temporary(path).map_err(failed)?;
    let mut out = BufWriter::new(file);
    content(&mut out).map_err(|failure| match failure {
        Failure::Io(error) => failed(error),
        other => other,
    })?;
    out.flush().map_err(failed)?;
    let file = out
        .into_inner()
        .map_err(|error| failed(error.into_error()))?;
    file.sync_all().map_err(failed)?;
    drop(file);
    if overwrite {
        return fs::rename(&temporary.0, path).map_err(failed);
    }
    // El nombre se reserva: si alguien lo ha creado mientras, no se pisa.
    match File::options().write(true).create_new(true).open(path) {
        Ok(reserved) => drop(reserved),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Err(exists()),
        Err(error) => return Err(failed(error)),
    }
    fs::rename(&temporary.0, path).map_err(|error| {
        let _ = fs::remove_file(path);
        failed(error)
    })
}

/// Un archivo nuevo en la carpeta del destino.
fn temporary(path: &Path) -> io::Result<(Temporary, File)> {
    let mut attempt = 0;
    loop {
        let name = format!(".zka-{}-{attempt}.tmp", std::process::id());
        let temporary = path.with_file_name(name);
        let opened = File::options()
            .write(true)
            .create_new(true)
            .open(&temporary);
        match opened {
            Ok(file) => return Ok((Temporary(temporary), file)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists && attempt < 100 => {
                attempt += 1;
            }
            Err(error) => return Err(error),
        }
    }
}
