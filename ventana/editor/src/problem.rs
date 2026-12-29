//! Por qué no se hizo algo.

use serde::Serialize;

/// Qué puede hacer la ventana ante un problema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProblemKind {
    /// Solo decirlo.
    Refused,
    /// El archivo cambió por fuera: preguntar si se pisa.
    Changed,
    /// El archivo ya no está: preguntar si se escribe de nuevo.
    Missing,
    /// Ya hay un archivo: preguntar si se reemplaza.
    Exists,
    /// No tiene archivo propio: pedir la ruta.
    NeedsPath,
    /// El proyecto es de una versión anterior y hay que permitir convertirlo.
    Outdated,
    /// El proyecto quedó a medias: ofrecer recuperarlo.
    Interrupted,
}

/// Algo que no se hizo, con su frase. No ha cambiado nada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    /// Qué puede hacer la ventana.
    pub kind: ProblemKind,
    /// La frase que se enseña.
    pub message: String,
}

impl Problem {
    pub(crate) fn new(kind: ProblemKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub(crate) fn refused(message: impl Into<String>) -> Self {
        Self::new(ProblemKind::Refused, message)
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Problem {}
