//! Escritura de archivos: en un temporal junto al destino y luego su nombre. Si
//! algo falla no queda nada, y lo que ya había solo se reemplaza si se pide. El
//! proyecto abierto no se reemplaza nunca.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Los diarios que SQLite pone junto a un proyecto.
pub const SIDECARS: [&str; 3] = ["-journal", "-wal", "-shm"];

/// Lo que empieza así es una base de SQLite, como cualquier proyecto.
pub const SQLITE_HEADER: &[u8] = b"SQLite format 3\0";

/// Por qué no se escribe en una ruta. Cada uno dice cuál.
#[derive(Debug)]
pub enum WriteError {
    /// Es el proyecto, con cualquier nombre.
    IsProject(PathBuf),
    /// Es donde SQLite pondría un diario del proyecto.
    IsJournal(PathBuf),
    /// Es una base de SQLite, como un proyecto.
    IsDatabase(PathBuf),
    /// Ya hay algo y no se pidió reemplazarlo.
    Exists(PathBuf),
    /// El sistema no pudo.
    Failed(PathBuf, io::Error),
}

/// El archivo que se va a escribir.
#[derive(Debug, Clone, Copy)]
pub struct Destination<'a> {
    /// Dónde.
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
}

impl<'a> Draft<'a> {
    /// Crea la carpeta, si el destino se puede escribir.
    pub fn beside(destination: Destination<'a>) -> Result<Self, WriteError> {
        let path = destination.path;
        if let Some(project) = destination.keep {
            not_the_project(path, project)?;
        }
        if !destination.overwrite && fs::symlink_metadata(path).is_ok() {
            return Err(WriteError::Exists(path.to_owned()));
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
                    })
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(WriteError::Failed(path.to_owned(), error)),
            }
        }
    }

    /// Dónde poner un archivo mientras se hace.
    pub fn path(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    /// Da al archivo de ese nombre, ya cerrado, el nombre del destino.
    pub fn publish(self, name: &str) -> Result<(), WriteError> {
        let (made, destination) = (self.path(name), self.destination.path);
        let failed = |error: io::Error| match error.kind() {
            ErrorKind::AlreadyExists => WriteError::Exists(destination.to_owned()),
            _ => WriteError::Failed(destination.to_owned(), error),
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
pub fn not_the_project(path: &Path, project: &Path) -> Result<(), WriteError> {
    if same_file(path, project) {
        Err(WriteError::IsProject(path.to_owned()))
    } else if journal_of(path, project) {
        Err(WriteError::IsJournal(path.to_owned()))
    } else {
        Ok(())
    }
}

/// Qué se mira cuando el destino es un enlace y el proyecto tiene diarios.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Links {
    /// El nombre escrito: un enlace que se llama como un diario lo es. La
    /// consola.
    Kept,
    /// A dónde lleva: un enlace a un diario lo es. La ventana.
    Followed,
}

/// Falla si en `path` no se puede escribir: es el proyecto o un diario suyo, o
/// una base de SQLite.
pub fn protect(path: &Path, project: Option<&Path>, links: Links) -> Result<(), WriteError> {
    if let Some(project) = project {
        let as_project = || whole(path).is_some_and(|found| Some(found) == whole(project));
        match links {
            Links::Kept => {
                not_the_project(path, project)?;
                if as_project() {
                    return Err(WriteError::IsProject(path.to_owned()));
                }
            }
            Links::Followed => {
                if same_file(path, project) || as_project() {
                    return Err(WriteError::IsProject(path.to_owned()));
                }
                if resolved_journal_of(path, project) {
                    return Err(WriteError::IsJournal(path.to_owned()));
                }
            }
        }
    }
    // Solo de un archivo: leer de una tubería no acabaría.
    if path.is_file() {
        let mut head = Vec::new();
        let read = File::open(path).and_then(|file| {
            let most = SQLITE_HEADER.len() as u64;
            file.take(most).read_to_end(&mut head)
        });
        if read.is_ok() && head == SQLITE_HEADER {
            return Err(WriteError::IsDatabase(path.to_owned()));
        }
    }
    Ok(())
}

/// La ruta entera, aunque el archivo no exista.
fn whole(path: &Path) -> Option<PathBuf> {
    let found = path.canonicalize().ok().or_else(|| {
        let parent = folder(path).canonicalize().ok()?;
        Some(parent.join(path.file_name()?))
    })?;
    // Windows y macOS no distinguen mayúsculas en los nombres.
    Some(match cfg!(any(windows, target_os = "macos")) {
        true => PathBuf::from(found.as_os_str().to_ascii_lowercase()),
        false => found,
    })
}

/// El destino es donde SQLite pondría un diario del proyecto.
fn resolved_journal_of(destination: &Path, project: &Path) -> bool {
    let followed = project.canonicalize().ok();
    let projects = std::iter::once(project).chain(followed.as_deref());
    let mut journals = projects.flat_map(|project| {
        SIDECARS
            .iter()
            .map(|suffix| with_suffix(project, suffix))
            .collect::<Vec<_>>()
    });
    let destination = whole(destination);
    journals.any(|journal| destination.is_some() && destination == whole(&journal))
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
    let folder = |path: &Path| folder(path).canonicalize().ok();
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
pub fn same_file(one: &Path, other: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let identity = |path| fs::metadata(path).map(|found| (found.dev(), found.ino()));
    matches!((identity(one), identity(other)), (Ok(a), Ok(b)) if a == b)
}

/// Windows no da en la biblioteca estándar la identidad de un archivo. Un
/// enlace duro es el mismo archivo: mismo tamaño y mismas fechas de creación y
/// cambio, con 100 ns de precisión.
#[cfg(not(unix))]
pub fn same_file(one: &Path, other: &Path) -> bool {
    let stamp = |path| {
        let found = fs::metadata(path)?;
        Ok::<_, std::io::Error>((found.len(), found.created()?, found.modified()?))
    };
    let named = |path: &Path| path.canonicalize();
    matches!((named(one), named(other)), (Ok(a), Ok(b)) if a == b)
        || matches!((stamp(one), stamp(other)), (Ok(a), Ok(b)) if a == b)
}

/// La ruta con ese final, como la de un diario.
pub fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// A dónde lleva `path` si es un enlace, aunque allí aún no haya nada.
pub fn followed(path: &Path) -> PathBuf {
    let mut found = path.to_path_buf();
    // Los que se muerden la cola se quedan como están.
    for _ in 0..40 {
        match fs::read_link(&found) {
            Ok(to) => found = folder(&found).join(to),
            Err(_) => return found,
        }
    }
    path.to_path_buf()
}

/// Los bytes de un archivo, `most` como mucho y uno más si pasa.
pub fn read(path: &Path, most: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    // Solo de un archivo: leer de una tubería no acabaría.
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::other("no es un archivo"));
    }
    File::open(path)?
        .take(most as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn folder(path: &Path) -> &Path {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    parent.unwrap_or(Path::new("."))
}

/// Escribe el archivo que `content` rellena.
pub fn write(
    destination: Destination<'_>,
    content: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>,
) -> Result<(), WriteError> {
    let done = write_unless(destination, |out| content(out).map(Ok::<(), ()>))?;
    debug_assert!(done.is_ok());
    Ok(())
}

/// Como [`write`], con un contenido que además puede rendirse por lo suyo: si
/// devuelve `Ok(Err(…))`, no queda nada escrito y ese error se entrega tal cual.
pub fn write_unless<E>(
    destination: Destination<'_>,
    content: impl FnOnce(&mut BufWriter<File>) -> io::Result<Result<(), E>>,
) -> Result<Result<(), E>, WriteError> {
    const NAME: &str = "archivo";
    let draft = Draft::beside(destination)?;
    let system = |error: io::Error| WriteError::Failed(destination.path.to_owned(), error);
    let mut out = BufWriter::new(File::create(draft.path(NAME)).map_err(system)?);
    if let Err(given_up) = content(&mut out).map_err(system)? {
        return Ok(Err(given_up));
    }
    out.flush().map_err(system)?;
    let file = out
        .into_inner()
        .map_err(|error| system(error.into_error()))?;
    file.sync_all().map_err(system)?;
    // Windows no renombra un archivo abierto.
    drop(file);
    draft.publish(NAME)?;
    Ok(Ok(()))
}
