//! Escritura de archivos: en un temporal junto al destino y luego su nombre. Si
//! algo falla no queda nada, y lo que ya había solo se reemplaza si se pide. El
//! proyecto abierto no se reemplaza nunca.

use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::fail::{Failure, CONFLICT, SYSTEM};
use crate::text::Lang;

/// Los diarios que SQLite pone junto a un proyecto.
pub const SIDECARS: [&str; 3] = ["-journal", "-wal", "-shm"];

/// El archivo que se va a escribir.
#[derive(Debug, Clone, Copy)]
pub struct Destination<'a> {
    pub path: &'a Path,
    /// Un archivo que ya exista se reemplaza.
    pub overwrite: bool,
    /// El proyecto abierto, que no puede ser el destino con ningún nombre, ni
    /// tampoco sus diarios.
    pub keep: Option<&'a Path>,
}

/// Un archivo a medio hacer: una carpeta propia junto al destino, que
/// desaparece con todo lo que tenga.
pub struct Draft<'a> {
    folder: PathBuf,
    destination: Destination<'a>,
    lang: Lang,
}

impl<'a> Draft<'a> {
    pub fn beside(destination: Destination<'a>, lang: Lang) -> Result<Self, Failure> {
        let path = destination.path;
        if let Some(project) = destination.keep {
            not_the_project(path, project, lang)?;
        }
        if !destination.overwrite && fs::symlink_metadata(path).is_ok() {
            return Err(taken(path, lang));
        }
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let parent = path.parent().unwrap_or(Path::new(""));
        loop {
            let next = NEXT.fetch_add(1, Ordering::Relaxed);
            let folder = parent.join(format!(".zka-tmp-{}-{next}", std::process::id()));
            match fs::create_dir(&folder) {
                Ok(()) => {
                    return Ok(Self {
                        folder,
                        destination,
                        lang,
                    })
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(failed(path, &error, lang)),
            }
        }
    }

    /// Dónde poner un archivo mientras se hace.
    pub fn path(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    /// Da al archivo de ese nombre, ya cerrado, el nombre del destino.
    pub fn publish(self, name: &str) -> Result<(), Failure> {
        let (made, destination) = (self.path(name), self.destination.path);
        let failed = |error: std::io::Error| match error.kind() {
            ErrorKind::AlreadyExists => taken(destination, self.lang),
            _ => failed(destination, &error, self.lang),
        };
        if self.destination.overwrite {
            // El que reemplaza a un archivo se queda con sus permisos.
            if let Ok(replaced) = fs::metadata(destination) {
                fs::set_permissions(&made, replaced.permissions()).map_err(failed)?;
            }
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

/// El destino no puede ser el proyecto, con ningún nombre, ni uno de sus diarios.
pub fn not_the_project(path: &Path, project: &Path, lang: Lang) -> Result<(), Failure> {
    let what = if same_file(path, project) {
        lang.pick(
            "el destino es el proyecto",
            "the destination is the project",
        )
    } else if journal_of(path, project) {
        lang.pick(
            "el destino es un diario del proyecto",
            "the destination is a journal of the project",
        )
    } else {
        return Ok(());
    };
    let message = format!("{what}: {}", path.display());
    Err(Failure::new(CONFLICT, message))
}

/// El destino es donde SQLite pondría un diario del proyecto, escrito como
/// esté o seguidos sus enlaces. No hace falta que exista.
fn journal_of(destination: &Path, project: &Path) -> bool {
    // Windows y macOS no distinguen mayúsculas en los nombres.
    let name = |path: &Path| {
        let name = path.file_name().unwrap_or_default().to_owned();
        match cfg!(any(windows, target_os = "macos")) {
            true => name.to_ascii_lowercase(),
            false => name,
        }
    };
    let folder = |path: &Path| {
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty());
        parent.unwrap_or(Path::new(".")).canonicalize().ok()
    };
    let followed = project.canonicalize().ok();
    let projects = std::iter::once(project).chain(followed.as_deref());
    let mut journals = projects.flat_map(|project| {
        SIDECARS.iter().map(move |suffix| {
            let mut journal = project.as_os_str().to_owned();
            journal.push(suffix);
            PathBuf::from(journal)
        })
    });
    journals.any(|journal| {
        name(destination) == name(&journal) && folder(destination) == folder(&journal)
    })
}

/// Los dos nombres llevan al mismo archivo: la misma ruta escrita de otra
/// forma, un enlace simbólico o un enlace duro.
#[cfg(unix)]
fn same_file(one: &Path, other: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let identity = |path| fs::metadata(path).map(|found| (found.dev(), found.ino()));
    matches!((identity(one), identity(other)), (Ok(a), Ok(b)) if a == b)
}

/// Windows no da en la biblioteca estándar la identidad de un archivo. Un
/// enlace duro es el mismo archivo: mismo tamaño y mismas fechas de creación y
/// cambio, con 100 ns de precisión.
#[cfg(not(unix))]
fn same_file(one: &Path, other: &Path) -> bool {
    let stamp = |path| {
        let found = fs::metadata(path)?;
        Ok::<_, std::io::Error>((found.len(), found.created()?, found.modified()?))
    };
    let named = |path: &Path| path.canonicalize();
    matches!((named(one), named(other)), (Ok(a), Ok(b)) if a == b)
        || matches!((stamp(one), stamp(other)), (Ok(a), Ok(b)) if a == b)
}

/// Escribe el archivo que `content` rellena.
pub fn write(
    destination: Destination<'_>,
    lang: Lang,
    content: impl FnOnce(&mut BufWriter<File>) -> Result<(), Failure>,
) -> Result<(), Failure> {
    const NAME: &str = "archivo";
    let draft = Draft::beside(destination, lang)?;
    let system = |error: std::io::Error| failed(destination.path, &error, lang);
    let mut out = BufWriter::new(File::create(draft.path(NAME)).map_err(system)?);
    content(&mut out).map_err(|failure| match failure {
        Failure::Io(error) => system(error),
        other => other,
    })?;
    out.flush().map_err(system)?;
    let file = out
        .into_inner()
        .map_err(|error| system(error.into_error()))?;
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
