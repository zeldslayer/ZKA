//! Por qué no se hizo una orden: su código de salida y su texto en cada idioma.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use zka_core::composite::CompositeError;
use zka_core::import::{AnalysisError, ImportError};
use zka_core::statistics::CountOverflow;
use zka_core::store::StoreError;

use crate::text::{self, Lang};

pub const SYSTEM: u8 = 1;
pub const USAGE: u8 = 2;
pub const MISSING: u8 = 3;
pub const INVALID: u8 = 4;
pub const DAMAGED: u8 = 5;
pub const CONFLICT: u8 = 6;

#[derive(Debug)]
pub enum Failure {
    /// Un motivo propio del programa, ya en el idioma elegido.
    Message(u8, String),
    Store(StoreError),
    Import(AnalysisError),
    /// Un fallo al leer una ruta y, si se sabe, en qué línea.
    Reading {
        path: PathBuf,
        line: Option<u64>,
        cause: ImportError,
    },
    Composite(CompositeError),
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
            Self::Store(error) => store_code(error),
            Self::Import(error) => import_code(&error.cause),
            Self::Reading { cause, .. } => import_code(cause),
            Self::Composite(_) => INVALID,
            Self::Io(_) => SYSTEM,
        }
    }

    pub fn message(&self, lang: Lang) -> String {
        match self {
            Self::Message(_, message) => message.clone(),
            Self::Store(error) => text::store_error(error, lang),
            Self::Import(error) => text::import_error(&error.cause, lang),
            Self::Reading { path, line, cause } => {
                let word = lang.pick("línea", "line");
                let line = line.map(|line| format!(", {word} {line}"));
                let cause = text::import_error(cause, lang);
                let line = line.unwrap_or_default();
                format!("{}{line}: {cause}", path.display())
            }
            Self::Composite(error) => text::composite_error(error, lang),
            Self::Io(error) => {
                let what = lang.pick("no se pudo leer o escribir", "could not read or write");
                format!("{what}: {error}")
            }
        }
    }
}

fn store_code(error: &StoreError) -> u8 {
    match error {
        StoreError::NotFound | StoreError::UnknownProfile => MISSING,
        StoreError::NotAStore | StoreError::Incompatible { .. } | StoreError::Corrupt { .. } => {
            DAMAGED
        }
        StoreError::AlreadyExists
        | StoreError::InUse
        | StoreError::NameTaken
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
