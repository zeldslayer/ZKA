//! Lo que queda en la carpeta del programa: la copia de recuperación y lo
//! último usado.
//!
//! Cada sesión tiene su copia, `recuperacion-ID.json`, y mientras vive guarda
//! bloqueado `recuperacion-ID.lock`: así dos ventanas no se pisan, y solo se
//! ofrece la copia cuyo bloqueo está libre, que es la de una que ya no está.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Deserializer, Serialize};

use crate::files::{read, write_atomic};

/// Cada cuánto, como mucho, se escribe la copia.
const EVERY: Duration = Duration::from_secs(2);

/// Una copia lleva tres teclados de 4 MiB como mucho, escritos como texto.
const MOST: usize = 64 << 20;

const FORMAT: &str = "ZKA-RECOVERY";

/// Lo que hace falta para volver a donde se estaba.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Copy {
    pub format: String,
    /// El teclado, como se guardaría.
    pub keyboard: String,
    /// Lo último guardado o abierto.
    pub saved: String,
    /// Su archivo y lo que tenía.
    pub file: Option<(PathBuf, String)>,
    /// El KLE del que se importó.
    pub source: Option<PathBuf>,
}

impl Copy {
    pub fn new(
        keyboard: String,
        saved: String,
        file: Option<(PathBuf, String)>,
        source: Option<PathBuf>,
    ) -> Self {
        Self {
            format: FORMAT.to_owned(),
            keyboard,
            saved,
            file,
            source,
        }
    }
}

#[derive(Default)]
struct Inner {
    /// Lo que falta por escribir.
    pending: Option<Copy>,
    written: Option<Instant>,
    /// El bloqueo de la copia propia, desde que se escribe la primera.
    lock: Option<File>,
    /// Por qué no se pudo escribir.
    failed: Option<String>,
    closed: bool,
}

type Told = Arc<Mutex<Option<Box<dyn Fn() + Send>>>>;

struct Shared {
    home: PathBuf,
    /// A quién avisar cuando la copia deja de poder escribirse, o vuelve.
    told: Told,
    id: String,
    inner: Mutex<Inner>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|it| it.into_inner())
    }

    fn copy(&self) -> PathBuf {
        copy_of(&self.home, &self.id)
    }

    /// Escribe lo pendiente; si no puede, queda pendiente. Con el candado
    /// echado: nada lo borra a la vez. Verdadero si cambia que pueda o no.
    fn flush(&self, inner: &mut Inner) -> bool {
        let Some(copy) = inner.pending.take() else {
            return false;
        };
        let failed = self.write(inner, &copy).err();
        inner.written = Some(Instant::now());
        let changed = failed.is_some() != inner.failed.is_some();
        if failed.is_some() {
            inner.pending = Some(copy);
        }
        inner.failed = failed.map(|error| error.to_string());
        changed
    }

    fn tell(&self) {
        if let Some(told) = self
            .told
            .lock()
            .unwrap_or_else(|it| it.into_inner())
            .as_ref()
        {
            told();
        }
    }

    fn write(&self, inner: &mut Inner, copy: &Copy) -> io::Result<()> {
        fs::create_dir_all(&self.home)?;
        if inner.lock.is_none() {
            inner.lock = Some(held(&lock_of(&self.home, &self.id))?);
        }
        let bytes = serde_json::to_vec(copy)?;
        write_atomic(&self.copy(), &bytes, true)
    }
}

fn copy_of(home: &Path, id: &str) -> PathBuf {
    home.join(format!("recuperacion-{id}.json"))
}

fn lock_of(home: &Path, id: &str) -> PathBuf {
    home.join(format!("recuperacion-{id}.lock"))
}

/// El archivo de bloqueo, bloqueado; falla si otra sesión lo tiene.
fn held(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    file.try_lock().map_err(io::Error::from)?;
    Ok(file)
}

/// Una copia de una sesión que ya no está, tomada mientras viva este valor.
pub(crate) struct Orphan {
    pub id: String,
    pub copy: Copy,
    home: PathBuf,
    pub modified: SystemTime,
    _lock: File,
}

impl Orphan {
    pub fn path(&self) -> PathBuf {
        copy_of(&self.home, &self.id)
    }

    pub fn remove(self) {
        let _ = fs::remove_file(copy_of(&self.home, &self.id));
        let lock = lock_of(&self.home, &self.id);
        drop(self);
        let _ = fs::remove_file(lock);
    }
}

pub(crate) struct Keeper {
    shared: Arc<Shared>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Keeper {
    pub fn new(home: PathBuf) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let id = format!(
            "{}-{}-{}",
            std::process::id(),
            since.map_or(0, |since| since.as_nanos()),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        clean_locks(&home);
        let shared = Arc::new(Shared {
            told: Told::default(),
            home,
            id,
            inner: Mutex::default(),
            changed: Condvar::new(),
        });
        let thread = {
            let shared = shared.clone();
            std::thread::spawn(move || run(&shared))
        };
        Self {
            shared,
            thread: Some(thread),
        }
    }

    pub fn on_change(&self, told: Box<dyn Fn() + Send>) {
        *self.shared.told.lock().unwrap_or_else(|it| it.into_inner()) = Some(told);
    }

    /// La copia tiene que ser esta: ya, si hace rato que no se escribe, y si
    /// no, dentro de poco.
    pub fn keep(&self, copy: Copy) {
        let mut inner = self.shared.lock();
        inner.pending = Some(copy);
        if inner.written.is_none_or(|at| at.elapsed() >= EVERY) {
            self.shared.flush(&mut inner);
        }
        self.shared.changed.notify_all();
    }

    /// No hay nada que recuperar.
    pub fn clear(&self) {
        let mut inner = self.shared.lock();
        inner.pending = None;
        inner.written = None;
        inner.failed = None;
        let _ = fs::remove_file(self.shared.copy());
    }

    pub fn failed(&self) -> Option<String> {
        let inner = self.shared.lock();
        let failed = inner.failed.as_ref()?;
        Some(format!(
            "no se puede escribir la copia de recuperación en la carpeta del programa: {failed}"
        ))
    }

    /// Las copias de sesiones que ya no están, la más reciente primero, y los
    /// archivos de las que no se pueden leer.
    pub fn orphans(&self) -> (Vec<Orphan>, Vec<PathBuf>) {
        let mut found = Vec::new();
        let mut unreadable = Vec::new();
        for id in ids(&self.shared.home, ".json") {
            match self.orphan(&id) {
                Some(Ok(orphan)) => found.push(orphan),
                Some(Err(path)) => unreadable.push(path),
                None => {}
            }
        }
        found.sort_by_key(|orphan| std::cmp::Reverse(orphan.modified));
        unreadable.sort();
        (found, unreadable)
    }

    /// Borra las copias que nadie está usando, se puedan leer o no.
    pub fn forget(&self) {
        for id in ids(&self.shared.home, ".json") {
            let lock = lock_of(&self.shared.home, &id);
            if id == self.shared.id {
                continue;
            }
            if let Ok(free) = held(&lock) {
                let _ = fs::remove_file(copy_of(&self.shared.home, &id));
                drop(free);
                let _ = fs::remove_file(&lock);
            }
        }
    }

    /// La copia `id`, si es de una sesión que ya no está; `Err` con su archivo
    /// si no se puede leer.
    pub fn orphan(&self, id: &str) -> Option<Result<Orphan, PathBuf>> {
        let home = &self.shared.home;
        let path = copy_of(home, id);
        if id == self.shared.id || !path.is_file() {
            return None;
        }
        let lock = held(&lock_of(home, id)).ok()?;
        let read = || {
            let modified = fs::metadata(&path).ok()?.modified().ok()?;
            let copy: Copy = serde_json::from_slice(&read(&path, MOST).ok()?).ok()?;
            (copy.format == FORMAT).then_some((copy, modified))
        };
        Some(match read() {
            Some((copy, modified)) => Ok(Orphan {
                id: id.to_owned(),
                copy,
                home: home.clone(),
                modified,
                _lock: lock,
            }),
            None => Err(path),
        })
    }
}

/// Los ID de las copias o de los bloqueos, según `extension`.
fn ids(home: &Path, extension: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(home) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            let id = name
                .strip_prefix("recuperacion-")?
                .strip_suffix(extension)?;
            Some(id.to_owned())
        })
        .collect()
}

/// Quita los bloqueos que quedaron sin copia y sin nadie que los tenga.
fn clean_locks(home: &Path) {
    for id in ids(home, ".lock") {
        let path = lock_of(home, &id);
        if copy_of(home, &id).exists() {
            continue;
        }
        if let Ok(free) = held(&path) {
            drop(free);
            let _ = fs::remove_file(&path);
        }
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        {
            let mut inner = self.shared.lock();
            // Al cerrar, lo último llega a la copia.
            self.shared.flush(&mut inner);
            inner.closed = true;
            self.shared.changed.notify_all();
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        let mut inner = self.shared.lock();
        inner.lock = None;
        if !self.shared.copy().exists() {
            let _ = fs::remove_file(lock_of(&self.shared.home, &self.shared.id));
        }
    }
}

fn run(shared: &Shared) {
    let mut inner = shared.lock();
    while !inner.closed {
        let wait = match (&inner.pending, inner.written) {
            (None, _) => None,
            (Some(_), written) => {
                Some(written.map_or(Duration::ZERO, |at| EVERY.saturating_sub(at.elapsed())))
            }
        };
        inner = match wait {
            None => shared
                .changed
                .wait(inner)
                .unwrap_or_else(|it| it.into_inner()),
            Some(Duration::ZERO) => {
                if shared.flush(&mut inner) {
                    // Sin el candado: quien escucha puede preguntar.
                    drop(inner);
                    shared.tell();
                    shared.lock()
                } else {
                    inner
                }
            }
            Some(wait) => {
                let waited = shared.changed.wait_timeout(inner, wait);
                waited.unwrap_or_else(|it| it.into_inner()).0
            }
        };
    }
}

/// Las rutas de lo último usado.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recent {
    /// El último teclado abierto de un archivo o guardado.
    pub keyboard: Option<PathBuf>,
    /// El último proyecto abierto.
    pub project: Option<PathBuf>,
    /// Lo elegido la última vez al crear un teclado.
    #[serde(deserialize_with = "readable")]
    pub choice: Option<crate::Choice>,
}

/// Una elección que no se entiende se olvida sola, sin llevarse las rutas.
fn readable<'de, D: Deserializer<'de>>(from: D) -> Result<Option<crate::Choice>, D::Error> {
    let written = serde_json::Value::deserialize(from)?;
    Ok(serde_json::from_value(written).ok())
}

fn recent_file(home: &Path) -> PathBuf {
    home.join("recientes.json")
}

pub(crate) fn recent(home: &Path) -> Recent {
    let bytes = read(&recent_file(home), 1 << 16).unwrap_or_default();
    serde_json::from_slice(&bytes).unwrap_or_default()
}

/// Apunta lo usado. Si no se puede, no pasa nada más que no recordarlo.
pub(crate) fn remember(home: &Path, change: impl FnOnce(&mut Recent)) {
    let mut found = recent(home);
    change(&mut found);
    let written = serde_json::to_vec(&found)
        .map_err(io::Error::from)
        .and_then(|bytes| {
            fs::create_dir_all(home)?;
            write_atomic(&recent_file(home), &bytes, true)
        });
    let _: io::Result<()> = written;
}

pub(crate) fn forget(home: &Path) {
    let _ = fs::remove_file(recent_file(home));
}
