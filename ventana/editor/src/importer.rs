//! Importar en otro hilo, con progreso por bytes y cancelable. El proyecto se
//! escribe en una sola transacción al final: cancelar o fallar lo deja como
//! estaba, y uno nuevo no llega a existir.

use std::fs::File;
use std::io::{self, Read};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;
use zka_core::corpus::{Action, Profile};
use zka_core::explore::{family, reads_as_target};
use zka_core::files::{
    self, Destination, Draft, ExpandError, Reading, DEFAULT_FAMILIES, DEFAULT_LIMITS, SIDECARS,
};
use zka_core::import::{Encoding, EncodingChoice, ImportError, InvalidPolicy};
use zka_core::presentation::notes;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::representativeness::Thresholds;
use zka_core::store::{Added, Publication, Store, StoreError};

use crate::files::{said, shown, with_suffix};
use crate::project::{self, Target, TargetKind};
use crate::words::LANG;
use crate::{Problem, ProblemKind};

/// En qué proyecto se importa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportProject {
    /// El abierto.
    Open,
    /// Uno nuevo, en esa ruta, donde no hay nada.
    New(PathBuf),
    /// Uno que ya existe: el de una versión anterior no se puede abrir sin
    /// convertirlo.
    Existing(PathBuf),
}

/// Qué es un documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    /// Cada archivo.
    File,
    /// Cada línea no vacía.
    Line,
}

/// En qué corpus, y con qué se cuenta uno nuevo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportInto {
    /// Un corpus nuevo.
    New {
        /// Su nombre.
        name: String,
        /// `n1`, `n2`, `n3` o `sD`.
        #[serde(default = "default_families")]
        families: Vec<String>,
        /// Grafemas que se quitan.
        #[serde(default)]
        remove: Vec<String>,
        /// Grafemas que se quitan y cortan.
        #[serde(default)]
        boundary: Vec<String>,
        /// Cuántas; sin ellas, las de la consola.
        #[serde(default)]
        partitions: Option<u32>,
        /// Guardar las huellas de los documentos.
        #[serde(default = "yes")]
        fingerprints: bool,
    },
    /// Otra versión de un corpus, con más documentos y sus mismas reglas.
    Add {
        /// El corpus.
        name: String,
        /// La versión a la que se añade.
        version: u32,
    },
}

impl ImportInto {
    /// Un corpus nuevo con lo que la consola cuenta si no se pide otra cosa.
    pub fn new(name: &str) -> Self {
        Self::New {
            name: name.to_owned(),
            families: default_families(),
            remove: Vec::new(),
            boundary: Vec::new(),
            partitions: None,
            fingerprints: true,
        }
    }
}

fn default_families() -> Vec<String> {
    let families = DEFAULT_FAMILIES.iter();
    families.map(|it| notes::family_code(*it)).collect()
}

fn yes() -> bool {
    true
}

fn auto() -> String {
    "auto".to_owned()
}

/// Lo que se pide importar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportRequest {
    /// Dónde.
    pub project: ImportProject,
    /// Convertir el proyecto si es de una versión anterior.
    #[serde(default)]
    pub migrate: bool,
    /// Archivos, o carpetas de las que se toman sus `.txt`.
    pub sources: Vec<PathBuf>,
    /// Sin decirlo no se importa.
    #[serde(default)]
    pub unit: Option<Unit>,
    /// En qué corpus.
    pub into: ImportInto,
    /// `auto`, `utf-8`, `utf-16le`, `utf-16be` o `windows-1252`.
    #[serde(default = "auto")]
    pub encoding: String,
    /// Sustituir lo que no vale en vez de fallar.
    #[serde(default)]
    pub replace_invalid: bool,
}

impl ImportRequest {
    /// En el proyecto abierto, sin nada elegido todavía.
    pub fn new(into: ImportInto) -> Self {
        Self {
            project: ImportProject::Open,
            migrate: false,
            sources: Vec::new(),
            unit: None,
            into,
            encoding: auto(),
            replace_invalid: false,
        }
    }
}

/// En qué está la importación.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportState {
    /// No hay ninguna.
    #[default]
    Idle,
    /// Leyendo y contando.
    Reading,
    /// Guardando.
    Writing,
    /// Cancelada: nada ha cambiado.
    Cancelled,
    /// Ha fallado: nada ha cambiado.
    Failed,
    /// Guardada.
    Done,
}

/// Cómo va, o cómo acabó.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ImportProgress {
    /// En qué está.
    pub state: ImportState,
    /// Bytes leídos.
    pub read: u64,
    /// Bytes que hay que leer; 0 hasta que se sabe.
    pub total: u64,
    /// Por qué ha fallado, con su archivo y línea.
    pub message: Option<String>,
    /// Lo guardado: nombre, versión, documentos y grafemas.
    pub summary: Option<String>,
    /// Lo que hay que saber, como lo dice la consola.
    pub warnings: Vec<String>,
    /// El texto nuevo.
    pub target: Option<Target>,
    /// El proyecto al que ha pasado la sesión, una sola vez.
    pub project: Option<Moved>,
}

/// Un proyecto al que se ha pasado al acabar de importar en él.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Moved {
    /// Su archivo, para enseñarlo.
    pub path: String,
    /// El mismo, tal como se abre.
    #[serde(skip)]
    pub file: PathBuf,
    /// Sus textos.
    pub targets: Vec<Target>,
    /// El nuevo, que queda elegido.
    pub chosen: Target,
}

/// Todo comprobado: lo que hace el hilo.
pub(crate) struct Job {
    project: PathBuf,
    new_project: bool,
    migrate: bool,
    outdated: bool,
    sources: Vec<PathBuf>,
    reading: Reading,
    into: Corpus,
    /// La sesión tenía ese proyecto abierto, o ninguno, al empezar.
    pub opened: u64,
}

enum Corpus {
    New {
        name: String,
        configuration: Configuration,
        partitions: PartitionCount,
        fingerprints: bool,
    },
    Add {
        name: String,
        version: u32,
    },
}

fn refused(what: impl Into<String>) -> Problem {
    Problem::refused(what)
}

/// Comprueba lo que se puede sin leer los textos ni escribir nada.
pub(crate) fn check(
    request: ImportRequest,
    open: Option<&Path>,
    opened: u64,
) -> Result<Job, Problem> {
    let unit = request
        .unit
        .ok_or_else(|| refused("hay que elegir qué es un documento: un archivo o una línea"))?;
    if request.sources.is_empty() {
        return Err(refused("no hay nada que importar"));
    }
    let encoding = match request.encoding.as_str() {
        "auto" => EncodingChoice::Automatic,
        "utf-8" => EncodingChoice::Explicit(Encoding::Utf8),
        "utf-16le" => EncodingChoice::Explicit(Encoding::Utf16Le),
        "utf-16be" => EncodingChoice::Explicit(Encoding::Utf16Be),
        "windows-1252" => EncodingChoice::Explicit(Encoding::Windows1252),
        _ => return Err(refused("esa codificación no existe")),
    };
    let into = into(request.into)?;
    let (project, new_project) = match request.project {
        ImportProject::New(path) => (path, true),
        ImportProject::Existing(path) => (path, false),
        ImportProject::Open => {
            let open = open.ok_or_else(|| refused("no hay ningún proyecto abierto"))?;
            (open.to_owned(), false)
        }
    };
    let mut outdated = false;
    if new_project {
        let taken = [""].iter().chain(&SIDECARS).any(|suffix| {
            let path = with_suffix(&project, suffix);
            std::fs::symlink_metadata(path).is_ok()
        });
        if taken {
            let what = format!("el archivo ya existe: {}", shown(&project));
            return Err(Problem::new(ProblemKind::Exists, what));
        }
        if let Corpus::Add { .. } = into {
            return Err(refused(
                "un proyecto nuevo no tiene corpus a los que añadir",
            ));
        }
    } else {
        outdated = project::outdated(&project)?;
        if outdated && !request.migrate {
            let what = format!(
                "el proyecto es de una versión anterior: convertirlo hace que un ZKA anterior \
                 no lo abra, y solo se hace si se permite: {}",
                shown(&project)
            );
            return Err(Problem::new(ProblemKind::Outdated, what));
        }
        // Uno sin convertir no se puede mirar sin cambiarlo: se mirará al
        // publicar.
        if !outdated {
            existing_names(&project, &into)?;
        }
    }
    Ok(Job {
        project,
        new_project,
        migrate: request.migrate,
        outdated,
        sources: request.sources,
        reading: Reading {
            lines: unit == Unit::Line,
            encoding,
            invalid: match request.replace_invalid {
                true => InvalidPolicy::Replace,
                false => InvalidPolicy::Reject,
            },
        },
        into,
        opened,
    })
}

fn into(asked: ImportInto) -> Result<Corpus, Problem> {
    Ok(match asked {
        ImportInto::Add { name, version } => Corpus::Add { name, version },
        ImportInto::New {
            name,
            families,
            remove,
            boundary,
            partitions,
            fingerprints,
        } => {
            if reads_as_target(&name) {
                let what = "ese nombre se leería como otra cosa";
                return Err(refused(format!("{what}: {name}")));
            }
            Store::check_name(&name).map_err(|error| refused(error.to_string()))?;
            let families = families.iter().map(|name| family(name));
            let families: Option<Vec<_>> = families.collect();
            let families = families.filter(|found| !found.is_empty());
            let families = families.ok_or_else(|| refused("esas familias no valen"))?;
            let remove = remove.iter().map(|it| (it.as_str(), Action::Remove));
            let boundary = boundary.iter().map(|it| (it.as_str(), Action::Boundary));
            let processing = Profile::new(remove.chain(boundary))
                .map_err(|error| refused(notes::rules_error(&error, LANG)))?;
            let partitions = match partitions {
                None => PartitionCount::default(),
                Some(count) => PartitionCount::new(count)
                    .ok_or_else(|| refused("las particiones van de 1 a 65536"))?,
            };
            Corpus::New {
                name,
                configuration: Configuration {
                    processing,
                    families,
                },
                partitions,
                fingerprints,
            }
        }
    })
}

/// Un corpus nuevo no usa un nombre que ya está; a uno se añade si existe.
fn existing_names(project: &Path, into: &Corpus) -> Result<(), Problem> {
    let targets = project::targets(project)?;
    let mut corpora = targets.iter().filter(|it| it.kind == TargetKind::Corpus);
    match into {
        Corpus::New { name, .. } => {
            let normalized: String = name.nfc().collect();
            match corpora.any(|it| it.name == normalized) {
                true => Err(refused(format!("ese nombre ya está en uso: {name}"))),
                false => Ok(()),
            }
        }
        Corpus::Add { name, version } => {
            match corpora.any(|it| it.name == *name && it.version == *version) {
                true => Ok(()),
                false => Err(refused(format!(
                    "no existe ese nombre o esa versión: {name}@{version}"
                ))),
            }
        }
    }
}

#[derive(Default)]
struct State {
    progress: ImportProgress,
    /// Ya se está confirmando: cancelar llega tarde.
    committing: bool,
    /// El resultado aún no lo ha tomado la sesión.
    fresh: Option<Finished>,
}

/// Lo que la sesión hace suyo al acabar.
pub(crate) struct Finished {
    pub project: PathBuf,
    pub target: Target,
    pub opened: u64,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    cancelled: AtomicBool,
    /// En medios bytes: un archivo leído dos veces cuenta una.
    halves: AtomicU64,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|it| it.into_inner())
    }
}

/// Cuenta lo que se lee y deja de leer si se cancela.
struct Counted {
    file: File,
    weight: u64,
    shared: Arc<Shared>,
}

impl Read for Counted {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.shared.cancelled.load(Ordering::SeqCst) {
            // Que no sea `Interrupted`, que se reintentaría.
            return Err(io::Error::other("cancelado"));
        }
        // De poco en poco, para atender pronto a quien cancela.
        let most = buffer.len().min(1 << 16);
        let read = self.file.read(&mut buffer[..most])?;
        let halves = read as u64 * self.weight;
        self.shared.halves.fetch_add(halves, Ordering::Relaxed);
        Ok(read)
    }
}

type Told = Arc<Mutex<Option<Box<dyn Fn() + Send>>>>;

fn tell(told: &Told) {
    if let Some(told) = told.lock().unwrap_or_else(|it| it.into_inner()).as_ref() {
        told();
    }
}

#[derive(Default)]
pub(crate) struct Importer {
    shared: Arc<Shared>,
    told: Told,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Importer {
    pub fn on_change(&self, told: Box<dyn Fn() + Send>) {
        *self.told.lock().unwrap_or_else(|it| it.into_inner()) = Some(told);
    }

    fn thread(&self) -> MutexGuard<'_, Option<JoinHandle<()>>> {
        self.thread.lock().unwrap_or_else(|it| it.into_inner())
    }

    /// No se puede empezar otra hasta que el hilo de la anterior acabe.
    pub fn busy(&self) -> Result<(), Problem> {
        if self.thread().as_ref().is_none_or(|it| it.is_finished()) {
            return Ok(());
        }
        Err(refused(
            match self.shared.cancelled.load(Ordering::SeqCst) {
                true => "la importación anterior aún se está cancelando",
                false => "ya hay una importación en marcha",
            },
        ))
    }

    pub fn start(&mut self, job: Job) -> Result<(), Problem> {
        self.busy()?;
        let shared = Arc::new(Shared::default());
        shared.lock().progress.state = ImportState::Reading;
        self.shared = shared.clone();
        let told = self.told.clone();
        *self.thread() = Some(std::thread::spawn(move || {
            let done = catch_unwind(AssertUnwindSafe(|| run(&shared, &told, &job)));
            let done = done.unwrap_or_else(|_| Err("la importación ha fallado".to_owned()));
            {
                let mut state = shared.lock();
                // Cancelada ya está dicho.
                if state.progress.state != ImportState::Cancelled {
                    match done {
                        Ok(Some(done)) => {
                            state.progress.state = ImportState::Done;
                            state.progress.summary = Some(done.summary);
                            state.progress.warnings = done.warnings;
                            state.progress.target = Some(done.target.clone());
                            state.fresh = Some(Finished {
                                project: job.project.clone(),
                                target: done.target,
                                opened: job.opened,
                            });
                        }
                        Ok(None) => state.progress.state = ImportState::Cancelled,
                        Err(message) => {
                            state.progress.state = ImportState::Failed;
                            state.progress.message = Some(message);
                        }
                    }
                }
            }
            tell(&told);
        }));
        Ok(())
    }

    /// Cómo va.
    pub fn progress(&self) -> ImportProgress {
        self.of(&self.shared.lock())
    }

    fn of(&self, state: &State) -> ImportProgress {
        let mut progress = state.progress.clone();
        progress.read = self.shared.halves.load(Ordering::Relaxed) / 2;
        progress
    }

    /// Cómo va y, una sola vez, el resultado: leídos a la vez, no hay
    /// resultado de una que aún no diga que ha acabado.
    pub fn progress_and_result(&self) -> (ImportProgress, Option<Finished>) {
        let mut state = self.shared.lock();
        (self.of(&state), state.fresh.take())
    }

    /// Cancela, si aún no se está confirmando. Desde que dice que sí, el
    /// proyecto no se toca.
    pub fn cancel(&self) -> bool {
        let mut state = self.shared.lock();
        let running = matches!(
            state.progress.state,
            ImportState::Reading | ImportState::Writing
        );
        if !running || state.committing {
            return false;
        }
        self.shared.cancelled.store(true, Ordering::SeqCst);
        state.progress.state = ImportState::Cancelled;
        true
    }

    /// Espera a que acabe.
    pub fn wait(&self) {
        if let Some(thread) = self.thread().take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Importer {
    fn drop(&mut self) {
        // Aquí sí se espera: no debe quedar nada a medias.
        self.cancel();
        self.wait();
    }
}

struct Done {
    summary: String,
    warnings: Vec<String>,
    target: Target,
}

/// `Ok(None)` si se ha cancelado; el error es la frase.
fn run(shared: &Arc<Shared>, told: &Told, job: &Job) -> Result<Option<Done>, String> {
    let cancelled = || shared.cancelled.load(Ordering::SeqCst);
    let profile = match count(shared, told, job) {
        Ok(profile) => profile,
        Err(_) if cancelled() => return Ok(None),
        Err(error) => return Err(error),
    };
    if cancelled() {
        return Ok(None);
    }
    shared.lock().progress.state = ImportState::Writing;
    tell(told);
    // Las lecturas de la ventana se dejan acabar antes de confirmar.
    let mut alone = None;
    let go = || {
        alone = project::alone(cancelled);
        let mut state = shared.lock();
        state.committing = alone.is_some() && !cancelled();
        state.committing
    };
    let Some(added) = publish(job, &profile, go)? else {
        return Ok(None);
    };
    let name = match &job.into {
        Corpus::New { name, .. } | Corpus::Add { name, .. } => name.nfc().collect::<String>(),
    };
    let documents = Some(profile.documents());
    let graphemes = Some(profile.counts().graphemes());
    let mut warnings = Vec::new();
    let path = job.project.display();
    if job.new_project {
        warnings.push(format!("{}: {path}", notes::created(LANG)));
    }
    if added.migrated {
        warnings.push(format!("{}: {path}", notes::migrated(LANG)));
    }
    let found = profile.warnings(&Thresholds::default());
    let found = found.iter().map(|found| notes::warning(found, LANG));
    let observed = notes::observations(profile.observations(), LANG);
    warnings.extend(found.chain(observed).map(|it| format!("aviso: {it}")));
    Ok(Some(Done {
        summary: notes::published(&name, added.version, documents, graphemes, LANG),
        warnings,
        target: Target::new(TargetKind::Corpus, &name, added.version),
    }))
}

/// Lee los archivos y cuenta.
fn count(shared: &Arc<Shared>, told: &Told, job: &Job) -> Result<CorpusProfile, String> {
    let builder = match &job.into {
        Corpus::New {
            configuration,
            partitions,
            ..
        } => ProfileBuilder::new(configuration.clone(), *partitions, DEFAULT_LIMITS),
        Corpus::Add { name, version } => {
            let base = base(job, name, *version)?;
            ProfileBuilder::extending(&base, DEFAULT_LIMITS)
        }
    };
    let files = files::expand(&job.sources).map_err(|error| match error {
        ExpandError::Unreadable(path, error) => {
            format!("{}: no se pudo leer: {error}", shown(&path))
        }
        ExpandError::NoText(path) => format!("carpeta sin archivos .txt: {}", shown(&path)),
        ExpandError::NotAFile(path) => format!("no es un archivo: {}", shown(&path)),
    })?;
    let mut total = 0;
    for path in &files {
        let found = std::fs::metadata(path)
            .map_err(|error| format!("{}: no se pudo leer: {error}", shown(path)))?;
        // Una tubería no acabaría de leerse ni se podría cancelar.
        if !found.is_file() {
            return Err(format!("no es un archivo: {}", shown(path)));
        }
        total += found.len();
    }
    shared.lock().progress.total = total;
    tell(told);
    let wrap = |file, weight| Counted {
        file,
        weight,
        shared: shared.clone(),
    };
    let added = files::add(builder, &files, job.reading, wrap);
    let builder = added.map_err(|failed| {
        // Por archivo, la línea se busca aquí; la consola no la dice.
        let line = failed.line.or_else(|| line_at(&failed.path, &failed.cause));
        let line = line.map(|line| format!(", línea {line}"));
        let what = notes::import_error(&failed.cause, LANG);
        format!(
            "{}{}: {what}",
            shown(&failed.path),
            line.unwrap_or_default()
        )
    })?;
    let profile = builder.finish();
    Ok(match job.into {
        Corpus::New {
            fingerprints: false,
            ..
        } => profile.without_fingerprints(),
        _ => profile,
    })
}

/// La línea, desde 1, del byte en que falla la lectura de un archivo, con los
/// finales de línea que se cuentan por líneas: LF, CR y CR LF.
fn line_at(path: &Path, cause: &ImportError) -> Option<u64> {
    let (encoding, offset) = match cause {
        ImportError::Invalid { encoding, offset } | ImportError::Truncated { encoding, offset } => {
            (*encoding, *offset)
        }
        _ => return None,
    };
    let width = match encoding {
        Encoding::Utf16Le | Encoding::Utf16Be => 2,
        Encoding::Utf8 | Encoding::Windows1252 => 1,
    };
    let mut before = io::BufReader::new(File::open(path).ok()?).take(offset);
    let (mut line, mut after_carriage_return) = (1, false);
    let mut unit = [0; 2];
    while before.read_exact(&mut unit[..width]).is_ok() {
        // La marca inicial no es ninguno de estos.
        let code = match (encoding, &unit[..width]) {
            (Encoding::Utf16Le, &[low, 0]) | (Encoding::Utf16Be, &[0, low]) => low,
            (Encoding::Utf8 | Encoding::Windows1252, &[byte]) => byte,
            _ => 0,
        };
        if code == b'\r' || (code == b'\n' && !after_carriage_return) {
            line += 1;
        }
        after_carriage_return = code == b'\r';
    }
    Some(line)
}

/// La versión a la que se añade.
fn base(job: &Job, name: &str, version: u32) -> Result<CorpusProfile, String> {
    reading(&job.project, job.outdated, |read| {
        let store = project::store(read).map_err(|problem| problem.message)?;
        let found = store.load(name, version);
        found.map_err(|error| project::words(&job.project, error).message)
    })
}

/// Los corpus a los que se puede añadir en `path`, sin abrirlo en la sesión.
pub(crate) fn corpora(path: &Path) -> Result<Vec<Target>, Problem> {
    let outdated = project::outdated(path)?;
    let targets = reading(path, outdated, |read| {
        project::targets(read).map_err(|problem| problem.message)
    });
    let targets = targets.map_err(Problem::refused)?;
    let corpora = targets.into_iter();
    Ok(corpora.filter(|it| it.kind == TargetKind::Corpus).collect())
}

/// Lee de `project`. De uno sin convertir se lee una copia convertida, que se
/// borra: el original no se toca hasta publicar.
fn reading<T>(
    project: &Path,
    outdated: bool,
    read: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
    if !outdated {
        return read(project);
    }
    const COPY: &str = "copia.zka";
    let destination = Destination {
        path: project,
        overwrite: true,
        keep: None,
    };
    let draft = Draft::beside(destination).map_err(|error| said(error).message)?;
    let copy = draft.path(COPY);
    // Copiar es leer: con su turno, y a través de SQLite.
    let turn = project::Pass::taken();
    Store::copy_at(project, &copy).map_err(|error| project::words(project, error).message)?;
    drop(turn);
    Store::migrate(&copy).map_err(|error| project::words(project, error).message)?;
    read(&copy)
}

/// Guarda en una sola transacción. Un proyecto nuevo se hace aparte y solo al
/// final recibe su nombre.
fn publish(
    job: &Job,
    profile: &CorpusProfile,
    go: impl FnOnce() -> bool,
) -> Result<Option<Added>, String> {
    let words = |error: StoreError| project::words(&job.project, error).message;
    let publication = |name| Publication {
        corpus: name,
        unused: matches!(job.into, Corpus::New { .. }),
        migrate: job.migrate,
    };
    let (Corpus::New { name, .. } | Corpus::Add { name, .. }) = &job.into;
    if !job.new_project {
        // Mientras, esta misma ventana puede seguir leyéndolo.
        let _writing = project::writing(&job.project)?;
        return Store::publish_at(&job.project, publication(name), profile, go).map_err(words);
    }
    const NAME: &str = "project.zka";
    let destination = Destination {
        path: &job.project,
        overwrite: false,
        keep: None,
    };
    let draft = Draft::beside(destination).map_err(|error| said(error).message)?;
    let path = draft.path(NAME);
    drop(Store::create(&path).map_err(words)?);
    let Some(added) = Store::publish_at(&path, publication(name), profile, go).map_err(words)?
    else {
        return Ok(None);
    };
    draft.publish(NAME).map_err(|error| said(error).message)?;
    Ok(Some(added))
}

#[cfg(test)]
mod tests {
    //! Una lectura de esta misma ventana que dura más de lo que SQLite espera.
    use super::*;
    use std::time::{Duration, Instant};

    /// Un proyecto, el pedido de importar en él y una lectura en marcha.
    fn reading(name: &str) -> (PathBuf, Job, rusqlite::Connection) {
        let folder = std::env::temp_dir().join(format!("zka-lee-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("p.zka");
        drop(Store::create(&path).unwrap());
        std::fs::write(folder.join("a.txt"), "ab").unwrap();
        let request = ImportRequest {
            sources: vec![folder.join("a.txt")],
            unit: Some(Unit::File),
            ..ImportRequest::new(ImportInto::new("t"))
        };
        let job = check(request, Some(&path), 0).unwrap();
        let connection = rusqlite::Connection::open(&path).unwrap();
        connection
            .execute_batch("BEGIN; SELECT * FROM corpus;")
            .unwrap();
        (folder, job, connection)
    }

    #[test]
    fn publishing_waits_for_what_this_window_is_reading() {
        let (folder, job, connection) = reading("espera");
        let reader = project::store(&folder.join("p.zka")).unwrap();
        let mut importer = Importer::default();
        importer.start(job).unwrap();
        // Más de lo que se espera a otro programa.
        std::thread::sleep(Duration::from_secs(7));
        assert_eq!(importer.progress().state, ImportState::Writing);
        connection.execute_batch("COMMIT").unwrap();
        drop((connection, reader));
        importer.wait();
        let progress = importer.progress();
        assert_eq!(progress.state, ImportState::Done, "{:?}", progress.message);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn it_can_be_cancelled_while_it_waits() {
        let (folder, job, connection) = reading("cancela");
        let reader = project::store(&folder.join("p.zka")).unwrap();
        let before = std::fs::read(folder.join("p.zka")).unwrap();
        let mut importer = Importer::default();
        importer.start(job).unwrap();
        std::thread::sleep(Duration::from_secs(1));
        assert!(importer.cancel());
        let asked = Instant::now();
        importer.wait();
        assert!(asked.elapsed() < Duration::from_secs(2));
        assert_eq!(importer.progress().state, ImportState::Cancelled);
        drop((connection, reader));
        assert_eq!(std::fs::read(folder.join("p.zka")).unwrap(), before);
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// Lo que encuentra otro programa que quiere escribir: el mismo binario de
    /// pruebas en otro proceso, que es como se ven los bloqueos de verdad.
    #[test]
    fn another_program() {
        let Some(path) = std::env::var_os("ZKA_OTRO") else {
            return;
        };
        let connection = rusqlite::Connection::open(path).unwrap();
        connection.busy_timeout(Duration::ZERO).unwrap();
        match connection.execute_batch("BEGIN IMMEDIATE; ROLLBACK;") {
            Ok(()) => println!("ESCRIBIRIA"),
            Err(_) => println!("OCUPADO"),
        }
    }

    fn other_program_can_write(path: &Path) -> bool {
        let found = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "importer::tests::another_program", "--nocapture"])
            .env("ZKA_OTRO", path)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&found.stdout);
        assert!(
            said.contains("ESCRIBIRIA") || said.contains("OCUPADO"),
            "{said}"
        );
        said.contains("ESCRIBIRIA")
    }

    #[test]
    fn looking_at_an_old_project_being_converted_does_not_release_its_locks() {
        let folder = std::env::temp_dir().join(format!("zka-suelta-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("v2.zka");
        std::fs::write(&path, include_bytes!("../../../tests/data/proyecto-v2.zka")).unwrap();
        std::fs::write(folder.join("a.txt"), "ab").unwrap();
        let request = ImportRequest {
            project: ImportProject::Existing(path.clone()),
            migrate: true,
            sources: vec![folder.join("a.txt")],
            unit: Some(Unit::File),
            ..ImportRequest::new(ImportInto::new("t"))
        };
        let job = check(request, None, 0).unwrap();
        // Una lectura de esta ventana deja la importación a punto de confirmar.
        let other = folder.join("otro.zka");
        drop(Store::create(&other).unwrap());
        let reader = project::store(&other).unwrap();
        let mut importer = Importer::default();
        importer.start(job).unwrap();
        let started = Instant::now();
        while other_program_can_write(&path) {
            assert!(started.elapsed() < Duration::from_secs(20));
        }
        // Lo que hace el diálogo al elegirlo en «Otro que ya existe».
        assert!(!corpora(&path).unwrap().is_empty());
        assert!(!other_program_can_write(&path));
        drop(reader);
        importer.wait();
        let progress = importer.progress();
        assert_eq!(progress.state, ImportState::Done, "{:?}", progress.message);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
