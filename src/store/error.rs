//! Por qué falló una operación del almacén.

use std::error::Error;
use std::fmt;

use rusqlite::{ffi, ErrorCode};

use crate::composite::Reference;
use crate::statistics::Family;

/// Motivo por el que una operación del almacén no se hizo.
#[derive(Debug)]
#[non_exhaustive]
pub enum StoreError {
    /// El archivo que se iba a crear ya existe.
    AlreadyExists,
    /// El archivo que se iba a abrir no existe.
    NotFound,
    /// El archivo no es un almacén de perfiles.
    NotAStore,
    /// Lo guardado usa algo que este programa no admite, y no se reinterpreta.
    Incompatible {
        /// Qué es: esquema, huella, Unicode o códec.
        what: &'static str,
        /// Lo que dice el almacén.
        found: String,
    },
    /// El almacén es de la versión anterior: hay que migrarlo con
    /// [`super::Store::migrate`].
    Outdated,
    /// Hay que escribir en el almacén y es de solo lectura.
    ReadOnly,
    /// No hay ningún corpus o compuesto con ese nombre, o no tiene esa versión.
    UnknownProfile,
    /// Un componente del compuesto no existe en el almacén, no tiene ese
    /// contenido o es el mismo corpus que otro.
    ComponentMismatch(Reference),
    /// La estadística externa ya tiene una tabla de esa familia.
    FamilyPresent(Family),
    /// Algún compuesto usa esa versión de corpus.
    InUse,
    /// Otro corpus, u otro compuesto, ya tiene ese nombre.
    NameTaken,
    /// Al importar, el nombre ya se usa con otro contenido y no se pidió una
    /// versión nueva.
    ImportConflict {
        /// Es un compuesto y no un corpus.
        composite: bool,
        /// El nombre.
        name: String,
    },
    /// Lo mismo con una estadística externa.
    ImportExternalConflict {
        /// El nombre.
        name: String,
    },
    /// El nombre no tiene de 1 a 200 caracteres, tiene controles o espacios en los extremos.
    InvalidName,
    /// El contenido está dañado o se ha manipulado.
    Corrupt {
        /// Qué no cuadra.
        reason: String,
    },
    /// Otra conexión lo tiene ocupado.
    Busy,
    /// Falló el disco o SQLite.
    Storage(Box<dyn Error + Send + Sync>),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyExists => f.write_str("el archivo ya existe"),
            Self::NotFound => f.write_str("el archivo no existe"),
            Self::NotAStore => f.write_str("el archivo no es un almacén de perfiles"),
            Self::Incompatible { what, found } => {
                write!(
                    f,
                    "versión de {what} que este programa no admite: {found:?}"
                )
            }
            Self::Outdated => f.write_str("el almacén es de la versión anterior"),
            Self::ReadOnly => f.write_str("el almacén es de solo lectura"),
            Self::UnknownProfile => f.write_str("no existe ese perfil"),
            Self::ComponentMismatch(reference) => {
                write!(f, "{reference} no es el corpus guardado en el almacén")
            }
            Self::FamilyPresent(_) => f.write_str("ya tiene una tabla de esa familia"),
            Self::InUse => f.write_str("algún compuesto usa esa versión"),
            Self::NameTaken => f.write_str("ese nombre ya está en uso"),
            Self::ImportConflict { name, .. } | Self::ImportExternalConflict { name } => {
                write!(f, "{name:?} ya está en uso con otro contenido")
            }
            Self::InvalidName => f.write_str("el nombre no es válido"),
            Self::Corrupt { reason } => write!(f, "el almacén está dañado: {reason}"),
            Self::Busy => f.write_str("el almacén está ocupado"),
            Self::Storage(error) => write!(f, "no se pudo leer o escribir: {error}"),
        }
    }
}

impl Error for StoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Storage(error) => Some(error.as_ref()),
            _ => None,
        }
    }
}

pub(super) fn corrupt(reason: impl Into<String>) -> StoreError {
    StoreError::Corrupt {
        reason: reason.into(),
    }
}

pub(super) fn storage(error: impl Error + Send + Sync + 'static) -> StoreError {
    StoreError::Storage(Box::new(error))
}

/// Traduce los errores de SQLite. No es un `From`: la dependencia no se asoma a
/// la interfaz pública.
pub(super) trait Sql<T> {
    fn sql(self) -> Result<T, StoreError>;
}

impl<T> Sql<T> for rusqlite::Result<T> {
    fn sql(self) -> Result<T, StoreError> {
        use rusqlite::Error as E;
        self.map_err(|error| match error {
            E::SqliteFailure(failure, ref message) => match failure.code {
                ErrorCode::NotADatabase => StoreError::NotAStore,
                ErrorCode::DatabaseCorrupt => corrupt(error.to_string()),
                ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => StoreError::Busy,
                // Lo que se escribe cumple las restricciones: chocan las filas que
                // ya estaban. Las tablas propias no tienen disparadores.
                ErrorCode::ConstraintViolation
                    if failure.extended_code.get() != ffi::SQLITE_CONSTRAINT_TRIGGER =>
                {
                    corrupt(error.to_string())
                }
                // SQLite no le da un código propio.
                ErrorCode::Unknown if message.as_deref() == Some("unsupported file format") => {
                    corrupt("formato de esquema no admitido")
                }
                _ => storage(error),
            },
            // Un valor de otro tipo o que no cabe: alguien cambió la tabla.
            E::InvalidColumnType(..)
            | E::FromSqlConversionFailure(..)
            | E::IntegralValueOutOfRange(..)
            | E::Utf8Error(..)
            | E::QueryReturnedNoRows => corrupt(error.to_string()),
            _ => storage(error),
        })
    }
}
