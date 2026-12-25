//! Conteos exactos de ventanas de grafemas y su disponibilidad.

use std::collections::BTreeMap;
use std::num::NonZeroUsize;

use crate::corpus::ProcessedCorpus;

/// Familia de ventanas estadísticas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Family {
    /// Grafemas individuales.
    Unigrams,
    /// Dos grafemas consecutivos.
    Bigrams,
    /// Tres grafemas consecutivos.
    Trigrams,
    /// Pares ordenados separados por ese número de grafemas intermedios.
    Skipgrams(NonZeroUsize),
}

impl Family {
    fn size(self) -> usize {
        match self {
            Self::Unigrams => 1,
            Self::Bigrams => 2,
            Self::Trigrams => 3,
            Self::Skipgrams(_) => todo!("U1.7"),
        }
    }
}

/// Grafemas de un patrón, en orden. En los skipgrams, solo los extremos.
pub type Pattern = Vec<String>;

/// Conteo completo de una familia: un patrón ausente vale cero.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FamilyCounts {
    windows: u64,
    patterns: BTreeMap<Pattern, u64>,
}

impl FamilyCounts {
    /// Total de ventanas de la familia (T).
    pub fn windows(&self) -> u64 {
        self.windows
    }

    /// Patrones observados con su conteo, siempre positivo.
    pub fn patterns(&self) -> &BTreeMap<Pattern, u64> {
        &self.patterns
    }
}

/// Resultado del conteo. Solo contiene las familias solicitadas.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Counts {
    graphemes: u64,
    families: BTreeMap<Family, FamilyCounts>,
}

impl Counts {
    /// Total de grafemas procesados (N).
    pub fn graphemes(&self) -> u64 {
        self.graphemes
    }

    /// Conteo de una familia, o `None` si no se solicitó.
    pub fn family(&self, family: Family) -> Option<&FamilyCounts> {
        self.families.get(&family)
    }
}

/// Un conteo superaría `u64`. No se publica ningún resultado parcial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CountOverflow;

/// Cuenta las familias solicitadas; repetir una familia no la cuenta dos veces.
pub fn count(corpus: &ProcessedCorpus, families: &[Family]) -> Result<Counts, CountOverflow> {
    let mut counts = Counts::default();
    for family in families {
        counts.families.entry(*family).or_default();
    }
    for run in corpus.documents().iter().flatten() {
        for _ in run {
            increment(&mut counts.graphemes)?;
        }
        for (family, counted) in &mut counts.families {
            for window in run.windows(family.size()) {
                increment(&mut counted.windows)?;
                increment(counted.patterns.entry(window.to_vec()).or_default())?;
            }
        }
    }
    Ok(counts)
}

fn increment(counter: &mut u64) -> Result<(), CountOverflow> {
    *counter = counter.checked_add(1).ok_or(CountOverflow)?;
    Ok(())
}
