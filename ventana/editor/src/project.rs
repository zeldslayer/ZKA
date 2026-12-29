//! El proyecto, abierto solo para leer: nunca se crea, se migra ni se cambia.

use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, RwLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use zka_core::composite::Composite;
use zka_core::explore::{Kind, Source};
use zka_core::presentation::foreign::{cited, visible};
use zka_core::presentation::Text;
use zka_core::profile::CorpusProfile;
use zka_core::store::{Store, StoreError};

use crate::files::{read, shown, with_suffix, SIDECARS, SQLITE};
use crate::{Problem, ProblemKind};

/// De qué clase es un texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    /// Un corpus.
    Corpus,
    /// Una mezcla o una suma.
    Composite,
    /// Una tabla de frecuencias ajena.
    External,
}

/// Un texto de un proyecto con el que analizar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// Corpus o compuesto.
    pub kind: TargetKind,
    /// Su nombre.
    pub name: String,
    /// Su versión.
    pub version: u32,
    /// Cómo se lee, como en las órdenes: `nombre@1`, `compose:nombre@1`.
    #[serde(default)]
    pub label: String,
}

impl Target {
    /// El de ese nombre y versión.
    pub fn new(kind: TargetKind, name: &str, version: u32) -> Self {
        let prefix = match kind {
            TargetKind::Corpus => "",
            TargetKind::Composite => "compose:",
            TargetKind::External => "external:",
        };
        Self {
            kind,
            name: name.to_owned(),
            version,
            label: visible(&format!("{prefix}{name}@{version}")),
        }
    }
}

/// Un texto cargado.
pub(crate) enum Loaded {
    Corpus(Box<CorpusProfile>),
    Composite(Composite),
}

impl Loaded {
    pub fn text(&self) -> Text<'_> {
        match self {
            Self::Corpus(profile) => Text::Corpus(profile),
            Self::Composite(composite) => Text::Composite(composite),
        }
    }
}

pub(crate) fn words(path: &Path, error: StoreError) -> Problem {
    let what = match error {
        StoreError::NotFound => "el proyecto no existe".to_owned(),
        StoreError::NotAStore => "el archivo no es un proyecto de ZKA".to_owned(),
        StoreError::Outdated => "el proyecto es de una versión anterior y habría que migrarlo; \
             solo se hace al importar en él, si se permite"
            .to_owned(),
        StoreError::UnknownProfile => "no existe ese nombre o esa versión".to_owned(),
        StoreError::NameTaken => "ese nombre ya está en uso".to_owned(),
        StoreError::Busy => BUSY.to_owned(),
        other => cited(&other.to_string()),
    };
    Problem::refused(format!("{what}: {}", shown(path)))
}

const JOURNAL: &str = "-journal";
const BUSY: &str = "el proyecto está ocupado, lo está usando otro programa";

/// Los proyectos en los que esta ventana está escribiendo.
static WRITING: RwLock<Vec<PathBuf>> = RwLock::new(Vec::new());

fn whole(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

/// Mientras vive, la ventana puede abrir ese proyecto aunque tenga el diario de
/// su propia escritura.
pub(crate) struct Writing(PathBuf);

impl Drop for Writing {
    fn drop(&mut self) {
        let mut writing = WRITING.write().unwrap_or_else(|it| it.into_inner());
        if let Some(at) = writing.iter().position(|it| *it == self.0) {
            writing.remove(at);
        }
    }
}

/// Anuncia que se va a escribir en `path`, si ahora se puede abrir sin
/// cambiarlo.
pub(crate) fn writing(path: &Path) -> Result<Writing, String> {
    unchanged(path).map_err(|problem| problem.message)?;
    let whole = whole(path);
    let mut writing = WRITING.write().unwrap_or_else(|it| it.into_inner());
    writing.push(whole.clone());
    Ok(Writing(whole))
}

/// Por qué no se puede tocar `path`: esta ventana está escribiendo en él.
pub(crate) fn being_written(path: &Path) -> Option<String> {
    let writing = WRITING.read().unwrap_or_else(|it| it.into_inner());
    let found = writing.contains(&whole(path));
    found.then(|| format!("se está importando en ese archivo: {}", shown(path)))
}

/// Abrir `path` no lo cambiaría: con algo a medias, SQLite lo desharía, y en
/// modo WAL lo cambiaría `Store::open`. Un diario que no hay que deshacer no
/// impide abrirlo.
fn unchanged(path: &Path) -> Result<(), Problem> {
    // Lo de al lado está junto al archivo de verdad, no junto a un enlace a él.
    let real = whole(path);
    let beside = |suffix: &str| std::fs::symlink_metadata(with_suffix(&real, suffix)).is_ok();
    let head = read(path, 20).unwrap_or_default();
    // Los bytes 18 y 19 de la cabecera son 2 en modo WAL.
    let wal = head.starts_with(SQLITE) && head.get(18..20).is_some_and(|it| it.contains(&2));
    let other = SIDECARS.iter().filter(|it| **it != JOURNAL);
    if wal || other.clone().any(|suffix| beside(suffix)) {
        return Err(Problem::refused(format!(
            "el proyecto está en uso o quedó algo a medias, y abrirlo lo cambiaría: {}",
            shown(path)
        )));
    }
    if beside(JOURNAL) && Store::interrupted_at(path).map_err(|error| words(path, error))? {
        let mut journal = real.file_name().unwrap_or_default().to_owned();
        journal.push(JOURNAL);
        let what = format!(
            "el proyecto quedó a medias al guardar. No borres «{}»: dañaría el proyecto. \
             «Recuperar» deshace lo que quedó incompleto: {}",
            shown(Path::new(&journal)),
            shown(path)
        );
        return Err(Problem::new(ProblemKind::Interrupted, what));
    }
    Ok(())
}

/// Deshace lo que quedó a medias, si es así, y verifica el proyecto.
pub(crate) fn recover(path: &Path) -> Result<(), Problem> {
    if let Some(what) = being_written(path) {
        return Err(Problem::refused(what));
    }
    Store::recover_at(path).map_err(|error| words(path, error))
}

/// Quién lee ahora en esta ventana y si se está confirmando una escritura: el
/// que confirma no puede con alguien leyendo, y SQLite solo espera un tiempo.
#[derive(Default)]
struct Turns {
    reading: usize,
    committing: bool,
}

static TURNS: (Mutex<Turns>, Condvar) = (
    Mutex::new(Turns {
        reading: 0,
        committing: false,
    }),
    Condvar::new(),
);

fn turns() -> std::sync::MutexGuard<'static, Turns> {
    TURNS.0.lock().unwrap_or_else(|it| it.into_inner())
}

/// Turno de lectura, que se deja al soltarlo.
pub(crate) struct Pass;

impl Pass {
    pub(crate) fn taken() -> Self {
        let mut held = turns();
        while held.committing {
            held = TURNS.1.wait(held).unwrap_or_else(|it| it.into_inner());
        }
        held.reading += 1;
        Self
    }
}

impl Drop for Pass {
    fn drop(&mut self) {
        turns().reading -= 1;
        TURNS.1.notify_all();
    }
}

/// Nadie de esta ventana lee, ni empieza a leer, mientras viva.
pub(crate) struct Alone;

impl Drop for Alone {
    fn drop(&mut self) {
        turns().committing = false;
        TURNS.1.notify_all();
    }
}

/// Espera a que acaben las lecturas en marcha; `None` si entretanto se desiste.
pub(crate) fn alone(give_up: impl Fn() -> bool) -> Option<Alone> {
    let mut held = turns();
    while held.reading > 0 || held.committing {
        if give_up() {
            return None;
        }
        let woken = TURNS.1.wait_timeout(held, Duration::from_millis(20));
        held = woken.unwrap_or_else(|it| it.into_inner()).0;
    }
    held.committing = true;
    Some(Alone)
}

/// Un almacén abierto para leer, con su turno.
pub(crate) struct Reader {
    store: Store,
    _turn: Pass,
}

impl std::ops::Deref for Reader {
    type Target = Store;

    fn deref(&self) -> &Store {
        &self.store
    }
}

/// Abre el almacén si abrirlo no lo cambia.
fn opened(path: &Path) -> Result<Result<Reader, StoreError>, Problem> {
    let turn = Pass::taken();
    let writing = WRITING.read().unwrap_or_else(|it| it.into_inner());
    // Si escribe esta ventana, el diario es suyo, y además no se puede mirar el
    // archivo: en Linux, cerrar otro descriptor suelta los bloqueos de SQLite.
    if !writing.contains(&whole(path)) {
        unchanged(path)?;
    }
    Ok(Store::open(path).map(|store| Reader { store, _turn: turn }))
}

pub(crate) fn store(path: &Path) -> Result<Reader, Problem> {
    opened(path)?.map_err(|error| words(path, error))
}

/// Es de una versión anterior; cualquier otro problema al abrirlo es un error.
pub(crate) fn outdated(path: &Path) -> Result<bool, Problem> {
    match opened(path)? {
        Ok(_) => Ok(false),
        Err(StoreError::Outdated) => Ok(true),
        Err(error) => Err(words(path, error)),
    }
}

/// Los corpus y compuestos del proyecto.
pub(crate) fn targets(path: &Path) -> Result<Vec<Target>, Problem> {
    let store = store(path)?;
    let corpora = store.list().map_err(|error| words(path, error))?;
    let composites = store
        .list_composites()
        .map_err(|error| words(path, error))?;
    let corpora = corpora
        .iter()
        .map(|entry| Target::new(TargetKind::Corpus, &entry.corpus, entry.version));
    let composites = composites
        .iter()
        .map(|entry| Target::new(TargetKind::Composite, &entry.name, entry.version));
    let external = store.list_external().map_err(|error| words(path, error))?;
    let external = external
        .iter()
        .map(|entry| Target::new(TargetKind::External, &entry.name, entry.version));
    Ok(corpora.chain(composites).chain(external).collect())
}

/// Un texto tal como lo carga el explorador.
pub(crate) fn source(path: &Path, target: &Target) -> Result<Source, Problem> {
    let store = store(path)?;
    let kind = match target.kind {
        TargetKind::Corpus => Kind::Corpus,
        TargetKind::Composite => Kind::Composite,
        TargetKind::External => Kind::External,
    };
    let found = Source::load(&store, kind, &target.name, target.version);
    found.map_err(|error| words(path, error))
}

pub(crate) fn load(path: &Path, target: &Target) -> Result<Loaded, Problem> {
    let store = store(path)?;
    let (name, version) = (&target.name, target.version);
    let loaded = match target.kind {
        TargetKind::Corpus => store
            .load(name, version)
            .map(|profile| Loaded::Corpus(Box::new(profile))),
        TargetKind::Composite => store.load_composite(name, version).map(Loaded::Composite),
        TargetKind::External => {
            return Err(Problem::refused(
                "analizar con una estadística externa aún no se puede",
            ))
        }
    };
    loaded.map_err(|error| words(path, error))
}

#[cfg(test)]
mod tests {
    //! Lo que pasa a mitad de una publicación solo se ve desde dentro de ella.
    use super::*;
    use zka_core::files::DEFAULT_LIMITS;
    use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
    use zka_core::store::Publication;

    #[test]
    fn what_this_window_is_writing_can_still_be_read() {
        let folder = std::env::temp_dir().join(format!("zka-escribe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("p.zka");
        let configuration = Configuration {
            processing: Default::default(),
            families: vec![zka_core::statistics::Family::Unigrams],
        };
        let builder = ProfileBuilder::new(configuration, PartitionCount::default(), DEFAULT_LIMITS);
        let profile = builder.add_text(&["ab"]).unwrap().finish();
        Store::create(&path)
            .unwrap()
            .publish("t", &profile)
            .unwrap();
        let publication = Publication {
            corpus: "u",
            unused: true,
            migrate: false,
        };
        let guard = writing(&path).unwrap();
        let mut seen = 0;
        let added = Store::publish_at(&path, publication, &profile, || {
            // Hay diario, el de esta escritura: se lee lo confirmado.
            assert!(with_suffix(&path, "-journal").exists());
            seen = targets(&path).unwrap().len();
            let over = crate::files::publish_file(&path, b"x", true, None);
            assert_eq!(over.unwrap_err().message, being_written(&path).unwrap());
            load(&path, &Target::new(TargetKind::Corpus, "t", 1)).unwrap();
            true
        });
        assert!(added.unwrap().is_some());
        assert_eq!((seen, targets(&path).unwrap().len()), (1, 2));
        drop(guard);
        // Sin anunciarlo, un diario sigue siendo motivo para no abrirlo.
        std::fs::write(with_suffix(&path, "-journal"), b"x").unwrap();
        assert!(targets(&path).is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
