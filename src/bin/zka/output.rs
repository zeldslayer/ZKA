//! Escritura de archivos: en un temporal junto al destino y luego su nombre. Si
//! algo falla no queda nada, y lo que ya había solo se reemplaza si se pide.

use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::fail::{Failure, CONFLICT, SYSTEM};
use crate::text::Lang;

/// Un archivo a medio hacer: una carpeta propia junto al destino, que
/// desaparece con todo lo que tenga.
pub struct Draft<'a> {
    folder: PathBuf,
    destination: &'a Path,
    overwrite: bool,
    lang: Lang,
}

impl<'a> Draft<'a> {
    pub fn beside(destination: &'a Path, overwrite: bool, lang: Lang) -> Result<Self, Failure> {
        if !overwrite && fs::symlink_metadata(destination).is_ok() {
            return Err(taken(destination, lang));
        }
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let parent = destination.parent().unwrap_or(Path::new(""));
        loop {
            let next = NEXT.fetch_add(1, Ordering::Relaxed);
            let folder = parent.join(format!(".zka-tmp-{}-{next}", std::process::id()));
            match fs::create_dir(&folder) {
                Ok(()) => {
                    return Ok(Self {
                        folder,
                        destination,
                        overwrite,
                        lang,
                    })
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(failed(destination, &error, lang)),
            }
        }
    }

    /// Dónde poner un archivo mientras se hace.
    pub fn path(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    /// Da al archivo de ese nombre, ya cerrado, el nombre del destino.
    pub fn publish(self, name: &str) -> Result<(), Failure> {
        let (made, destination) = (self.path(name), self.destination);
        let failed = |error: std::io::Error| match error.kind() {
            ErrorKind::AlreadyExists => taken(destination, self.lang),
            _ => failed(destination, &error, self.lang),
        };
        if self.overwrite {
            return fs::rename(made, destination).map_err(failed);
        }
        // Un enlace falla si el destino ha aparecido entretanto; `rename` no.
        match fs::hard_link(&made, destination) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => return Err(failed(error)),
            Err(_) => {}
        }
        // Sin enlaces: el nombre se reserva y solo se reemplaza ese archivo propio.
        let reserved = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination);
        drop(reserved.map_err(failed)?);
        fs::rename(made, destination).map_err(|error| {
            let _ = fs::remove_file(destination);
            failed(error)
        })
    }
}

impl Drop for Draft<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

/// Escribe el archivo que `content` rellena.
pub fn write(
    destination: &Path,
    overwrite: bool,
    lang: Lang,
    content: impl FnOnce(&mut File) -> Result<(), Failure>,
) -> Result<(), Failure> {
    const NAME: &str = "archivo";
    let draft = Draft::beside(destination, overwrite, lang)?;
    let system = |error: std::io::Error| failed(destination, &error, lang);
    let mut file = File::create(draft.path(NAME)).map_err(system)?;
    content(&mut file).map_err(|failure| match failure {
        Failure::Io(error) => system(error),
        other => other,
    })?;
    file.sync_all().map_err(system)?;
    // Windows no renombra un archivo abierto.
    drop(file);
    draft.publish(NAME)
}

fn taken(destination: &Path, lang: Lang) -> Failure {
    let what = lang.pick(
        "el archivo ya existe (se reemplaza con --overwrite)",
        "the file already exists (--overwrite replaces it)",
    );
    Failure::new(CONFLICT, format!("{what}: {}", destination.display()))
}

fn failed(destination: &Path, error: &std::io::Error, lang: Lang) -> Failure {
    let what = lang.pick("no se pudo escribir", "could not write");
    let path = destination.display();
    Failure::new(SYSTEM, format!("{what} {path}: {error}"))
}
