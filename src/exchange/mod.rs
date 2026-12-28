//! Intercambio de corpus, compuestos y estadística externa entre proyectos: el formato
//! `ZKA-EXCHANGE`, un JSON que no lleva textos, rutas ni fechas. Su contrato
//! está en `docs/U7.md`.

use std::fmt;
use std::io::{self, Read, Write};

use crate::composite::{Component, CompositeError, Reference};
use crate::corpus::ProfileError;
use crate::external::{ExternalProfile, TableError};

mod wire;

/// Un corpus, un compuesto con sus componentes o una estadística externa, como
/// viajan de un proyecto
/// a otro. Solo se obtiene de un almacén o leyendo un intercambio, así que lo
/// que contiene ya está comprobado.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// Por nombre y versión.
    pub(crate) corpora: Vec<Exchanged>,
    pub(crate) composite: Option<Composed>,
    /// Si la hay, va sola.
    pub(crate) external: Option<Outside>,
}

/// Una estadística externa con su nombre y versión de origen.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Outside {
    pub(crate) name: String,
    pub(crate) version: u32,
    pub(crate) profile: ExternalProfile,
}

/// Un compuesto de los corpus del documento, todos los cuales usa.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Composed {
    pub(crate) name: String,
    pub(crate) version: u32,
    pub(crate) mixed: bool,
    /// La mezcla junta reglas de procesamiento distintas.
    pub(crate) differs: bool,
    /// Por referencia, como los corpus, con el peso dado en la mezcla.
    pub(crate) components: Vec<(Reference, Option<f64>)>,
}

/// Lo que se admite al leer: un archivo ajeno no decide cuánta memoria se usa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadLimits {
    /// Bytes del JSON.
    pub max_bytes: u64,
    /// Patrones guardados, sumando particiones, familias y corpus, y elementos
    /// de todas las demás listas: corpus, familias, reglas, grafemas, huellas,
    /// particiones, componentes, tablas externas y sus filas…
    pub max_patterns: usize,
}

impl Default for ReadLimits {
    fn default() -> Self {
        Self {
            max_bytes: 2 << 30,
            max_patterns: 20_000_000,
        }
    }
}

/// Por qué no se leyó un intercambio. No hay resultado parcial.
#[derive(Debug)]
#[non_exhaustive]
pub enum ExchangeError {
    /// No es el JSON del contrato: sintaxis, campos o tipos.
    Syntax {
        /// Línea, desde 1.
        line: usize,
        /// Columna en bytes, desde 1.
        column: usize,
        /// Qué no cuadra.
        reason: Reason,
    },
    /// Otro formato, versión, Unicode o esquema de huella: no se reinterpreta.
    Unsupported {
        /// El campo de cabecera.
        field: &'static str,
        /// Lo que dice.
        found: String,
    },
    /// El JSON tiene su forma, pero lo que dice no se sostiene.
    Invalid {
        /// Dónde, como `corpora[0].partitions[22]`.
        place: String,
        /// Qué no cuadra.
        reason: Reason,
    },
    /// El JSON ocupa más de lo admitido.
    TooLarge {
        /// Límite aplicado.
        max_bytes: u64,
    },
    /// Hay más patrones o grafemas de los admitidos.
    TooManyPatterns {
        /// Límite aplicado.
        max_patterns: usize,
    },
    /// Falló la lectura.
    Io(io::Error),
}

/// Qué no cuadra, sin idioma fijado: quien lo enseña elige.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Reason {
    /// Un motivo del formato, en los dos idiomas.
    Fixed {
        /// En español.
        es: &'static str,
        /// En inglés.
        en: &'static str,
    },
    /// Las reglas de un corpus no valen.
    Rules(ProfileError),
    /// Con esos corpus no se puede formar el compuesto.
    Composite(CompositeError),
    /// Unas filas no forman una tabla.
    Table(TableError),
    /// Lo que dice el lector de JSON, en inglés.
    Json(String),
}

/// En español, salvo lo que dice el lector de JSON.
impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fixed { es, .. } => f.write_str(es),
            Self::Rules(error) => error.fmt(f),
            Self::Composite(error) => error.fmt(f),
            Self::Table(error) => error.fmt(f),
            Self::Json(text) => f.write_str(text),
        }
    }
}

impl fmt::Display for ExchangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax {
                line,
                column,
                reason,
            } => write!(f, "línea {line}, columna {column}: {reason}"),
            Self::Unsupported { field, found } => {
                write!(f, "{field} que este programa no admite: {found:?}")
            }
            Self::Invalid { place, reason } => write!(f, "{place}: {reason}"),
            Self::TooLarge { max_bytes } => write!(f, "ocupa más de {max_bytes} bytes"),
            Self::TooManyPatterns { max_patterns } => {
                write!(f, "hay más de {max_patterns} patrones")
            }
            Self::Io(error) => write!(f, "no se pudo leer: {error}"),
        }
    }
}

impl std::error::Error for ExchangeError {}

/// Un corpus y la versión del programa que lo publicó.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Exchanged {
    pub(crate) component: Component,
    pub(crate) program: String,
    /// El archivo lleva la lista de huellas, aunque esté vacía; si no, `null`.
    pub(crate) fingerprints: bool,
}

impl Document {
    /// Escribe el intercambio por partes, sin formar antes el texto entero.
    pub fn write(&self, out: impl Write) -> io::Result<()> {
        wire::write(self, out)
    }

    /// Lee un intercambio y comprueba todo lo que dice.
    pub fn read(source: impl Read, limits: &ReadLimits) -> Result<Self, ExchangeError> {
        wire::read(source, limits)
    }

    /// Los corpus, por nombre y versión, con las referencias del proyecto de
    /// origen.
    pub fn corpora(&self) -> impl ExactSizeIterator<Item = &Component> {
        self.corpora.iter().map(|exchanged| &exchanged.component)
    }

    /// Nombre y versión de origen del compuesto, si lo hay.
    pub fn composite(&self) -> Option<(&str, u32)> {
        let composite = self.composite.as_ref()?;
        Some((&composite.name, composite.version))
    }

    /// Nombre y versión de origen de la estadística externa, y su contenido.
    pub fn external(&self) -> Option<(&str, u32, &ExternalProfile)> {
        let external = self.external.as_ref()?;
        Some((&external.name, external.version, &external.profile))
    }
}
