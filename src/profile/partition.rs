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

/// Hay al menos dos pliegues con grafemas, lo que exige una validación cruzada.
pub fn supports_cross_validation(folds: &[Fold]) -> bool {
    let occupied = folds.iter().filter(|fold| fold.summary.graphemes > 0);
    occupied.take(2).count() == 2
}

/// Lo guardado de una partición ocupada.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Part {
    pub(crate) documents: u64,
    pub(crate) unique_documents: u64,
    pub(crate) tally: Tally,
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

/// (ΣN)² / ΣN² con enteros de 128 bits y una sola división; `None` si la suma
/// es cero o los cuadrados no caben.
pub(super) fn concentration(sizes: impl Iterator<Item = u64>) -> Option<f64> {
    let (mut sum, mut squares) = (0_u128, 0_u128);
    for size in sizes.map(u128::from) {
        sum = sum.checked_add(size)?;
        squares = squares.checked_add(size.checked_mul(size)?)?;
    }
    let squared = sum.checked_mul(sum)?;
    (squares > 0).then(|| squared as f64 / squares as f64)
}

#[cfg(test)]
mod tests {
    //! T-104.7 y los extremos que ningún corpus real alcanza.
    use super::*;

    #[test]
    fn concentration_is_the_squared_sum_over_the_sum_of_squares() {
        assert_eq!(concentration([100; 10].into_iter()), Some(10.0));
        let one_heavy = std::iter::once(2100).chain([100; 9]);
        assert_eq!(concentration(one_heavy), Some(2.0));
        assert_eq!(concentration([0, 0].into_iter()), None);
        assert_eq!(concentration(std::iter::empty()), None);
        // El cuadrado de la suma no cabe en 128 bits.
        assert_eq!(concentration([u64::MAX; 2].into_iter()), None);
        assert_eq!(concentration([u64::MAX].into_iter()), Some(1.0));
    }
}
