//! Por qué no se hizo una orden: su código de salida y su texto en cada idioma.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use zka_core::composite::CompositeError;
use zka_core::exchange::ExchangeError;
use zka_core::external::{Problem, ReadError};
use zka_core::import::{AnalysisError, ImportError};
use zka_core::keyboard;
use zka_core::statistics::CountOverflow;
use zka_core::store::StoreError;

use crate::text::{self, Lang};

pub const SYSTEM: u8 = 1;
pub const USAGE: u8 = 2;
pub const MISSING: u8 = 3;
pub const INVALID: u8 = 4;
pub const DAMAGED: u8 = 5;
pub const CONFLICT: u8 = 6;

/// Las clases de cosas que tienen nombre en un proyecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Corpus,
    Composite,
    External,
}

#[derive(Debug)]
pub enum Failure {
    /// Un motivo propio del programa, ya en el idioma elegido.
    Message(u8, String),
    Store(StoreError),
    /// Un fallo al crear, abrir o copiar el proyecto que está en esa ruta.
    Project {
        path: PathBuf,
        error: StoreError,
    },
    /// El nombre o la versión pedidos no están.
    Missing {
        /// Qué se buscaba.
        wanted: Owner,
        /// Como se escribió, sin `corpus:`, `compose:` ni `external:`.
        written: String,
        name: String,
        /// El nombre está, pero no esa versión.
        name_exists: bool,
        /// Hay uno de otra clase con ese nombre.
        other: Option<Owner>,
    },
    /// Una tabla externa que no se pudo leer.
    Table {
        path: PathBuf,
        error: ReadError,
    },
    Import(AnalysisError),
    /// Un fallo al leer una ruta y, si se sabe, en qué línea.
    Reading {
        path: PathBuf,
        line: Option<u64>,
        cause: ImportError,
    },
    Composite(CompositeError),
    /// Un teclado, propio o de KLE, que no se pudo interpretar.
    Keyboard {
        path: PathBuf,
        error: keyboard::ReadError,
    },
    /// Un archivo de intercambio que no se pudo leer.
    Exchange {
        path: PathBuf,
        error: ExchangeError,
    },
    Io(std::io::Error),
}

impl Failure {
    pub fn new(code: u8, message: impl Into<String>) -> Self {
        Self::Message(code, message.into())
    }

    pub fn usage(message: impl Into<String>) -> Self {
        Self::new(USAGE, message)
    }

    pub fn reading(path: PathBuf, line: Option<u64>, cause: ImportError) -> Self {
        Self::Reading { path, line, cause }
    }

    /// No se pudo abrir o recorrer una ruta.
    pub fn read(path: &Path, error: std::io::Error) -> Self {
        Self::reading(path.to_owned(), None, ImportError::Read(error))
    }

    /// La salida se cerró antes de tiempo. Los fallos al leer archivos van en
    /// [`Failure::Reading`], así que un `Io` así es de la salida.
    pub fn closed_output(&self) -> bool {
        matches!(self, Self::Io(error) if error.kind() == ErrorKind::BrokenPipe)
    }

    pub fn code(&self) -> u8 {
        match self {
            Self::Message(code, _) => *code,
            Self::Store(error) | Self::Project { error, .. } => store_code(error),
            Self::Missing { .. } => MISSING,
            Self::Import(error) => import_code(&error.cause),
            Self::Reading { cause, .. } => import_code(cause),
            Self::Composite(_) | Self::Keyboard { .. } => INVALID,
            Self::Table { error, .. } => match error.problem {
                Problem::ValuesUnknown
                | Problem::TotalWithPercentages
                | Problem::TotalWithFamilies => USAGE,
                _ => INVALID,
            },
            Self::Exchange { error, .. } => match error {
                ExchangeError::Io(_) => SYSTEM,
                _ => INVALID,
            },
            Self::Io(_) => SYSTEM,
        }
    }

    pub fn message(&self, lang: Lang) -> String {
        match self {
            Self::Message(_, message) => message.clone(),
            Self::Store(error) => text::store_error(error, lang),
            Self::Project { path, error } => project_error(path, error, lang),
            Self::Missing {
                wanted,
                written,
                name,
                name_exists,
                other,
            } => {
                let what = match (name_exists, wanted) {
                    (true, _) => lang.pick("no existe la versión", "no such version"),
                    (false, Owner::Composite) => {
                        lang.pick("no existe el compuesto", "no such composite")
                    }
                    (false, Owner::Corpus) => lang.pick("no existe el corpus", "no such corpus"),
                    (false, Owner::External) => lang.pick(
                        "no existe la estadística externa",
                        "no such external statistics",
                    ),
                };
                let hint = other.map_or_else(String::new, |other| {
                    let (hint, prefix) = match other {
                        Owner::Corpus => {
                            (lang.pick("hay un corpus", "there is a corpus"), "corpus")
                        }
                        Owner::Composite => (
                            lang.pick("hay un compuesto", "there is a composite"),
                            "compose",
                        ),
                        Owner::External => (
                            lang.pick(
                                "hay una estadística externa",
                                "there are external statistics",
                            ),
                            "external",
                        ),
                    };
                    let write = lang.pick("con ese nombre: se escribe", "with that name: write");
                    format!("; {hint} {write} {prefix}:{name}")
                });
                format!("{what}: {written}{hint}")
            }
            Self::Table { path, error } => {
                let word = lang.pick("línea", "line");
                let line = error.line.map(|line| format!("{word} {line}: "));
                let problem = text::table_problem(&error.problem, lang);
                format!("{}: {}{problem}", path.display(), line.unwrap_or_default())
            }
            Self::Import(error) => text::import_error(&error.cause, lang),
            Self::Reading { path, line, cause } => {
                let word = lang.pick("línea", "line");
                let line = line.map(|line| format!(", {word} {line}"));
                let cause = text::import_error(cause, lang);
                let line = line.unwrap_or_default();
                format!("{}{line}: {cause}", path.display())
            }
            Self::Composite(error) => text::composite_error(error, lang),
            Self::Keyboard { path, error } => {
                let cause = text::read_error(error, lang);
                format!("{}: {cause}", path.display())
            }
            Self::Exchange { path, error } => {
                let cause = text::exchange_error(error, lang);
                format!("{}: {cause}", path.display())
            }
            Self::Io(error) => {
                let what = lang.pick("no se pudo leer o escribir", "could not read or write");
                format!("{what}: {error}")
            }
        }
    }
}

/// El fallo con la ruta del proyecto y, si lo que estorba es un diario de
/// SQLite, la del diario.
fn project_error(path: &Path, error: &StoreError, lang: Lang) -> String {
    let shown = path.display();
    match error {
        StoreError::NotFound => {
            let what = lang.pick("el proyecto no existe", "the project does not exist");
            let how = lang.pick(
                "se elige con --project o ZKA_PROJECT",
                "choose it with --project or ZKA_PROJECT",
            );
            format!("{what}: {shown} ({how})")
        }
        StoreError::AlreadyExists => match leftover(path) {
            Some(journal) => {
                let what = lang.pick(
                    "no se puede crear por este archivo, que quedó de otro proyecto",
                    "cannot create it because of this file, left by another project",
                );
                format!("{what}: {}", journal.display())
            }
            None => format!("{}: {shown}", text::store_error(error, lang)),
        },
        _ => format!("{shown}: {}", text::store_error(error, lang)),
    }
}

/// El diario que impide crear `path`, si el propio `path` no existe.
fn leftover(path: &Path) -> Option<PathBuf> {
    let exists = |path: &Path| std::fs::symlink_metadata(path).is_ok();
    if exists(path) {
        return None;
    }
    ["-journal", "-wal", "-shm"].into_iter().find_map(|suffix| {
        let mut journal = path.as_os_str().to_owned();
        journal.push(suffix);
        Some(PathBuf::from(journal)).filter(|journal| exists(journal))
    })
}

fn store_code(error: &StoreError) -> u8 {
    match error {
        StoreError::NotFound | StoreError::UnknownProfile => MISSING,
        StoreError::NotAStore | StoreError::Incompatible { .. } | StoreError::Corrupt { .. } => {
            DAMAGED
        }
        StoreError::AlreadyExists
        | StoreError::FamilyPresent(_)
        | StoreError::InUse
        | StoreError::NameTaken
        | StoreError::ImportConflict { .. }
        | StoreError::ImportExternalConflict { .. }
        | StoreError::ComponentMismatch(_)
        | StoreError::Busy => CONFLICT,
        StoreError::InvalidName => USAGE,
        _ => SYSTEM,
    }
}

fn import_code(error: &ImportError) -> u8 {
    match error {
        ImportError::Read(_) | ImportError::SourceChanged => SYSTEM,
        _ => INVALID,
    }
}

impl From<StoreError> for Failure {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl From<AnalysisError> for Failure {
    fn from(error: AnalysisError) -> Self {
        Self::Import(error)
    }
}

impl From<CompositeError> for Failure {
    fn from(error: CompositeError) -> Self {
        Self::Composite(error)
    }
}

impl From<CountOverflow> for Failure {
    fn from(_: CountOverflow) -> Self {
        Self::Import(AnalysisError {
            document: 0,
            cause: ImportError::CountOverflow,
        })
    }
}

impl From<std::io::Error> for Failure {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}
