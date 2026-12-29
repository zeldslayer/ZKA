//! Leer y escribir archivos, con la misma protección que la consola
//! (`output.rs` y `cmd/keyboard.rs` de `zka`): se escribe entero aparte y luego
//! recibe su nombre, y nunca se pisa un proyecto ni otra base de SQLite.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use zka_core::presentation::foreign::visible;

use crate::{Problem, ProblemKind};

/// Lo que empieza así es una base de SQLite, como cualquier proyecto.
pub(crate) const SQLITE: &[u8] = b"SQLite format 3\0";

/// Los diarios que SQLite pone junto a un proyecto.
pub(crate) const SIDECARS: [&str; 3] = ["-journal", "-wal", "-shm"];

pub(crate) fn shown(path: &Path) -> String {
    visible(&path.display().to_string())
}

pub(crate) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// A dónde lleva `path` si es un enlace, aunque allí aún no haya nada.
pub(crate) fn followed(path: &Path) -> PathBuf {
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
pub(crate) fn read(path: &Path, most: usize) -> io::Result<Vec<u8>> {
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

/// Falla si en `path` no se puede escribir: es el proyecto abierto o un diario
/// suyo, con cualquier nombre, o una base de SQLite.
pub(crate) fn protect(path: &Path, project: Option<&Path>) -> Result<(), Problem> {
    let refused = |what: &str| Err(Problem::refused(format!("{what}: {}", shown(path))));
    if let Some(project) = project {
        if same_file(path, project) || whole(path).is_some_and(|it| Some(it) == whole(project)) {
            return refused("el destino es el proyecto");
        }
        if journal_of(path, project) {
            return refused("el destino es un diario del proyecto");
        }
    }
    let head = read(path, SQLITE.len()).unwrap_or_default();
    if head.starts_with(SQLITE) {
        return refused("el destino es una base de SQLite, como un proyecto");
    }
    Ok(())
}

/// La ruta entera, aunque el archivo no exista.
fn whole(path: &Path) -> Option<PathBuf> {
    let found = path.canonicalize().ok().or_else(|| {
        let parent = folder(path);
        Some(parent.canonicalize().ok()?.join(path.file_name()?))
    })?;
    // Windows y macOS no distinguen mayúsculas en los nombres.
    Some(match cfg!(any(windows, target_os = "macos")) {
        true => PathBuf::from(found.as_os_str().to_ascii_lowercase()),
        false => found,
    })
}

fn folder(path: &Path) -> &Path {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    parent.unwrap_or(Path::new("."))
}

/// El destino es donde SQLite pondría un diario del proyecto.
fn journal_of(destination: &Path, project: &Path) -> bool {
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

/// Los dos nombres llevan al mismo archivo, también por un enlace.
#[cfg(unix)]
pub(crate) fn same_file(one: &Path, other: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let identity = |path| fs::metadata(path).map(|found| (found.dev(), found.ino()));
    matches!((identity(one), identity(other)), (Ok(a), Ok(b)) if a == b)
}

/// Windows no da en la biblioteca estándar la identidad de un archivo. Un
/// enlace duro es el mismo archivo: mismo tamaño y mismas fechas.
#[cfg(not(unix))]
pub(crate) fn same_file(one: &Path, other: &Path) -> bool {
    let stamp = |path| {
        let found = fs::metadata(path)?;
        Ok::<_, io::Error>((found.len(), found.created()?, found.modified()?))
    };
    let named = |path: &Path| path.canonicalize();
    matches!((named(one), named(other)), (Ok(a), Ok(b)) if a == b)
        || matches!((stamp(one), stamp(other)), (Ok(a), Ok(b)) if a == b)
}

/// Escribe `bytes` entero en un temporal junto a `path` y le da su nombre. Si
/// algo falla no queda nada, y lo que había sigue como estaba.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8], overwrite: bool) -> io::Result<()> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let (temporary, mut file) = loop {
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!(".zka-tmp-{}-{next}", std::process::id());
        let temporary = folder(path).join(name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => break (temporary, file),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    // Windows no renombra un archivo abierto.
    drop(file);
    let published = written.and_then(|()| publish(&temporary, path, overwrite));
    // Si tiene ya su nombre, no hay nada que quitar.
    let _ = fs::remove_file(&temporary);
    published
}

fn publish(made: &Path, destination: &Path, overwrite: bool) -> io::Result<()> {
    if overwrite {
        // El que reemplaza a un archivo se queda con sus permisos.
        if let Ok(replaced) = fs::metadata(destination) {
            fs::set_permissions(made, replaced.permissions())?;
        }
        return fs::rename(made, destination);
    }
    // Un enlace falla si el destino ha aparecido entretanto; `rename` no.
    match fs::hard_link(made, destination) {
        Ok(()) => return Ok(()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Err(error),
        Err(_) => {}
    }
    // Sin enlaces: el nombre se reserva y solo se reemplaza ese archivo propio.
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)?;
    fs::rename(made, destination).inspect_err(|_| {
        let _ = fs::remove_file(destination);
    })
}

/// Escribe para quien lo pide: protegido, atómico y con su frase.
pub(crate) fn publish_file(
    path: &Path,
    bytes: &[u8],
    overwrite: bool,
    project: Option<&Path>,
) -> Result<(), Problem> {
    protect(path, project)?;
    let exists = || {
        let message = format!("el archivo ya existe: {}", shown(path));
        Problem::new(ProblemKind::Exists, message)
    };
    if !overwrite && fs::symlink_metadata(path).is_ok() {
        return Err(exists());
    }
    // Renombrar encima se saltaría la protección.
    if fs::metadata(path).is_ok_and(|found| found.permissions().readonly()) {
        return Err(Problem::refused(format!(
            "el archivo es de solo lectura, no se reemplaza: {}",
            shown(path)
        )));
    }
    write_atomic(path, bytes, overwrite).map_err(|error| match error.kind() {
        ErrorKind::AlreadyExists => exists(),
        _ => Problem::refused(format!("no se pudo escribir {}: {error}", shown(path))),
    })
}
