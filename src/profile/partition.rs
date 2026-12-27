//! Particiones de documentos completos (D-095, D-104).

use std::collections::BTreeMap;

use crate::statistics::{Family, Tally};

/// Número de particiones de un perfil (K): de 1 a 65.536.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartitionCount(u32);

impl PartitionCount {
    /// `None` si no está entre 1 y 65.536.
    pub fn new(count: u32) -> Option<Self> {
        (1..=65_536).contains(&count).then_some(Self(count))
    }

    /// El número de particiones.
    pub fn get(self) -> u32 {
        self.0
    }
}

impl Default for PartitionCount {
    fn default() -> Self {
        Self(256)
    }
}

/// Qué hay en una partición o en un grupo de ellas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionSummary {
    /// Documentos, con multiplicidad.
    pub documents: u64,
    /// Documentos distintos.
    pub unique_documents: u64,
    /// Grafemas procesados (N).
    pub graphemes: u64,
    /// Ventanas de cada familia (T).
    pub windows: BTreeMap<Family, u64>,
}

/// Lo guardado de una partición ocupada.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Part {
    pub(super) documents: u64,
    pub(super) unique_documents: u64,
    pub(super) tally: Tally,
}

impl Part {
    /// Resumen de las familias dadas, en el orden en que se contaron.
    pub(super) fn summary(&self, families: &[Family]) -> PartitionSummary {
        let windows = self.tally.windows().chain(std::iter::repeat(0));
        PartitionSummary {
            documents: self.documents,
            unique_documents: self.unique_documents,
            graphemes: self.tally.graphemes(),
            windows: families.iter().copied().zip(windows).collect(),
        }
    }
}
