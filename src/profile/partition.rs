//! Particiones de documentos completos (D-095, D-104).

use std::collections::BTreeMap;

use crate::statistics::{Counts, Family, Tally};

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

/// Si las particiones ocupadas (M) permiten estimar incertidumbre (D-104).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uncertainty {
    /// M menor que 2.
    Unavailable,
    /// M de 2 a 5.
    Exploratory,
    /// M de 6 en adelante.
    Available,
}

/// Un pliegue de validación: las particiones cuyo índice es f módulo F.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fold {
    /// Cuántos índices de partición agrupa.
    pub partitions: u32,
    /// Documentos y denominadores.
    pub summary: PartitionSummary,
    /// Conteos completos.
    pub counts: Counts,
}

/// Lo guardado de una partición ocupada.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Part {
    pub(super) documents: u64,
    pub(super) unique_documents: u64,
    pub(super) tally: Tally,
}

impl Part {
    /// La suma de varias particiones.
    pub(super) fn merge<'a>(parts: impl Iterator<Item = &'a Self>) -> Self {
        let mut total = Self::default();
        for part in parts {
            total.documents += part.documents;
            total.unique_documents += part.unique_documents;
            total
                .tally
                .add(part.tally.clone())
                .expect("los totales ya se comprobaron al añadir");
        }
        total
    }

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
