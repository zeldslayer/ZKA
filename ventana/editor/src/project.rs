//! El proyecto, abierto solo para leer: nunca se crea, se migra ni se cambia.

use std::path::Path;

use serde::{Deserialize, Serialize};
use zka_core::composite::Composite;
use zka_core::explore::{Kind, Source};
use zka_core::presentation::foreign::{cited, visible};
use zka_core::presentation::Text;
use zka_core::profile::CorpusProfile;
use zka_core::store::{Store, StoreError};

use crate::files::{read, shown, with_suffix, SIDECARS, SQLITE};
use crate::Problem;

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

fn words(path: &Path, error: StoreError) -> Problem {
    let what = match error {
        StoreError::NotFound => "el proyecto no existe".to_owned(),
        StoreError::NotAStore => "el archivo no es un proyecto de ZKA".to_owned(),
        StoreError::Outdated => "el proyecto es de una versión anterior y habría que migrarlo; \
             la ventana no lo cambia. Se migra al usarlo con la consola de ZKA"
            .to_owned(),
        StoreError::UnknownProfile => "no existe ese nombre o esa versión".to_owned(),
        StoreError::Busy => "el proyecto está ocupado".to_owned(),
        other => cited(&other.to_string()),
    };
    Problem::refused(format!("{what}: {}", shown(path)))
}

/// Abre el almacén si abrirlo no lo cambia: con un diario a un lado, SQLite lo
/// aplicaría, y en modo WAL lo cambiaría `Store::open`.
fn store(path: &Path) -> Result<Store, Problem> {
    let pending = SIDECARS
        .iter()
        .any(|suffix| std::fs::symlink_metadata(with_suffix(path, suffix)).is_ok());
    let head = read(path, 20).unwrap_or_default();
    // Los bytes 18 y 19 de la cabecera son 2 en modo WAL.
    let wal = head.starts_with(SQLITE) && head.get(18..20).is_some_and(|it| it.contains(&2));
    if pending || wal {
        return Err(Problem::refused(format!(
            "el proyecto está en uso o quedó algo a medias, y abrirlo lo cambiaría: {}",
            shown(path)
        )));
    }
    Store::open(path).map_err(|error| words(path, error))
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
