//! Conteos exactos de ventanas de grafemas y su disponibilidad.

use std::cmp::Ordering;
use std::collections::{BTreeMap, VecDeque};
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
    /// Número de grafemas de cada patrón de la familia.
    pub fn pattern_length(self) -> usize {
        match self {
            Self::Unigrams => 1,
            Self::Bigrams | Self::Skipgrams(_) => 2,
            Self::Trigrams => 3,
        }
    }

    /// Grafemas que abarca una ventana, o `None` si no cabe en `usize`.
    fn span(self) -> Option<usize> {
        match self {
            Self::Skipgrams(between) => between.get().checked_add(2),
            _ => Some(self.pattern_length()),
        }
    }

    /// Patrón de la ventana que termina en el último grafema de `recent`, si cabe.
    fn pattern_ending(self, recent: &VecDeque<String>) -> Option<Pattern> {
        let start = recent.len().checked_sub(self.span()?)?;
        Some(match self {
            Self::Skipgrams(_) => vec![recent[start].clone(), recent[recent.len() - 1].clone()],
            _ => recent.range(start..).cloned().collect(),
        })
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

    /// Estadísticas de un patrón, distinguiendo cero, desconocido e indefinido.
    ///
    /// Cada elemento debe ser un grafema ya normalizado (NFC); en otro caso no
    /// coincide con ningún patrón y su conteo es cero.
    pub fn pattern(
        &self,
        family: Family,
        pattern: &[&str],
    ) -> Result<PatternStatistics, WrongPatternLength> {
        let (expected, found) = (family.pattern_length(), pattern.len());
        if expected != found {
            return Err(WrongPatternLength { expected, found });
        }
        let family = self.family(family).ok_or(Unavailable::FamilyNotCounted);
        let key: Pattern = pattern
            .iter()
            .map(|grapheme| (*grapheme).to_owned())
            .collect();
        let count = family.map(|counted| counted.patterns.get(&key).copied().unwrap_or(0));
        Ok(PatternStatistics {
            count,
            per_grapheme: count.and_then(|c| Ratio::new(c, self.graphemes)),
            share: family.and_then(|counted| Ratio::new(count?, counted.windows)),
        })
    }
}

/// Motivo por el que una estadística no tiene valor. Nunca equivale a cero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unavailable {
    /// La familia no se solicitó al contar.
    FamilyNotCounted,
    /// La familia se contó, pero el denominador es cero.
    ZeroDenominator,
}

/// Cociente exacto de dos conteos. Se compara por valor: 1/2 es igual a 2/4.
#[derive(Debug, Clone, Copy)]
pub struct Ratio {
    numerator: u64,
    denominator: u64,
}

impl Ratio {
    fn new(numerator: u64, denominator: u64) -> Result<Self, Unavailable> {
        if denominator == 0 {
            return Err(Unavailable::ZeroDenominator);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    /// Numerador sin simplificar.
    pub fn numerator(self) -> u64 {
        self.numerator
    }

    /// Denominador sin simplificar, siempre positivo.
    pub fn denominator(self) -> u64 {
        self.denominator
    }
}

impl PartialEq for Ratio {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Ratio {}

impl PartialOrd for Ratio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Ratio {
    /// Producto cruzado en `u128`: exacto para cualquier par de `u64`.
    fn cmp(&self, other: &Self) -> Ordering {
        let cross = |a: u64, b: u64| u128::from(a) * u128::from(b);
        cross(self.numerator, other.denominator).cmp(&cross(other.numerator, self.denominator))
    }
}

/// Estadísticas de un patrón dentro de su familia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatternStatistics {
    /// Ocurrencias (C).
    pub count: Result<u64, Unavailable>,
    /// Ocurrencias por grafema (C/N).
    pub per_grapheme: Result<Ratio, Unavailable>,
    /// Fracción de las ventanas de la familia (C/T).
    pub share: Result<Ratio, Unavailable>,
}

/// El patrón consultado no tiene los grafemas que exige la familia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WrongPatternLength {
    /// Grafemas que exige la familia.
    pub expected: usize,
    /// Grafemas recibidos.
    pub found: usize,
}

/// Un conteo superaría `u64`. No se publica ningún resultado parcial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CountOverflow;

impl std::fmt::Display for CountOverflow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("un conteo supera el máximo de 64 bits")
    }
}

impl std::error::Error for CountOverflow {}

impl std::fmt::Display for WrongPatternLength {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "la familia exige {} grafemas y el patrón tiene {}",
            self.expected, self.found
        )
    }
}

impl std::error::Error for WrongPatternLength {}

/// Cuenta las familias solicitadas; repetir una familia no la cuenta dos veces.
pub fn count(corpus: &ProcessedCorpus, families: &[Family]) -> Result<Counts, CountOverflow> {
    let mut accumulator = Accumulator::new(families);
    for run in corpus.documents().iter().flatten() {
        for grapheme in run {
            accumulator.push(grapheme.clone())?;
        }
        accumulator.end_run();
    }
    Ok(accumulator.finish())
}

/// Contador grafema a grafema. Único lugar del núcleo donde se forman ventanas.
pub(crate) struct Accumulator {
    counts: Counts,
    /// Últimos grafemas del tramo en curso, los que aún pueden iniciar una ventana.
    recent: VecDeque<String>,
    /// Ventana más larga entre las familias solicitadas.
    longest_span: usize,
}

impl Accumulator {
    pub(crate) fn new(families: &[Family]) -> Self {
        let families = families
            .iter()
            .map(|family| (*family, FamilyCounts::default()))
            .collect();
        Self::resume(Counts {
            graphemes: 0,
            families,
        })
    }

    /// Sigue contando sobre unos conteos ya hechos, al inicio de un tramo.
    pub(crate) fn resume(counts: Counts) -> Self {
        let longest_span = counts.families.keys().filter_map(|f| f.span()).max();
        Self {
            longest_span: longest_span.unwrap_or(1),
            counts,
            recent: VecDeque::new(),
        }
    }

    pub(crate) fn push(&mut self, grapheme: String) -> Result<(), CountOverflow> {
        increment(&mut self.counts.graphemes)?;
        if self.recent.len() == self.longest_span {
            self.recent.pop_front();
        }
        self.recent.push_back(grapheme);
        for (family, counted) in &mut self.counts.families {
            if let Some(pattern) = family.pattern_ending(&self.recent) {
                increment(&mut counted.windows)?;
                increment(counted.patterns.entry(pattern).or_default())?;
            }
        }
        Ok(())
    }

    /// Termina el tramo: ninguna ventana posterior lo cruza.
    pub(crate) fn end_run(&mut self) {
        self.recent.clear();
    }

    /// Patrones distintos de todas las familias más los grafemas de la ventana en curso.
    pub(crate) fn entries(&self) -> usize {
        let patterns: usize = self
            .counts
            .families
            .values()
            .map(|f| f.patterns.len())
            .sum();
        patterns + self.recent.len()
    }

    pub(crate) fn finish(self) -> Counts {
        self.counts
    }
}

fn increment(counter: &mut u64) -> Result<(), CountOverflow> {
    *counter = counter.checked_add(1).ok_or(CountOverflow)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Extremos aritméticos que ningún corpus real puede alcanzar por la interfaz pública.
    use super::*;

    #[test]
    fn counting_past_the_maximum_fails_without_wrapping() {
        let mut counter = u64::MAX - 1;
        assert_eq!(increment(&mut counter), Ok(()));
        assert_eq!(increment(&mut counter), Err(CountOverflow));
        assert_eq!(counter, u64::MAX);
    }

    #[test]
    fn ratios_compare_exactly_where_floating_point_cannot() {
        let ratio = |n, d| Ratio::new(n, d).unwrap();
        assert_eq!(ratio(1, 2), ratio(2, 4));
        assert_eq!(ratio(0, 5), ratio(0, 9));
        let (below, one) = (ratio(u64::MAX - 1, u64::MAX), ratio(u64::MAX, u64::MAX));
        assert_eq!((u64::MAX - 1) as f64 / u64::MAX as f64, 1.0);
        assert!(below < one);
        assert!(ratio(1, u64::MAX) > ratio(0, 1));
    }
}
