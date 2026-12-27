//! Conteos exactos de ventanas de grafemas y su disponibilidad.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::num::NonZeroUsize;

use crate::corpus::ProcessedCorpus;

mod table_hash;
use table_hash::Seeded;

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
    /// Suma exacta de varios conteos en las familias dadas. Uno que no tenga
    /// una familia no le aporta nada.
    pub(crate) fn sum(parts: &[&Self], families: &[Family]) -> Result<Self, CountOverflow> {
        let mut total = Self {
            graphemes: 0,
            families: families.iter().map(|f| (*f, Default::default())).collect(),
        };
        for part in parts {
            total.graphemes = sum(total.graphemes, part.graphemes)?;
            for (family, into) in &mut total.families {
                let Some(added) = part.families.get(family) else {
                    continue;
                };
                into.windows = sum(into.windows, added.windows)?;
                for (pattern, count) in &added.patterns {
                    let counted = into.patterns.entry(pattern.clone()).or_default();
                    *counted = sum(*counted, *count)?;
                }
            }
        }
        Ok(total)
    }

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
            accumulator.push(grapheme)?;
        }
        accumulator.end_run();
    }
    Ok(accumulator.finish())
}

/// Diccionario reversible de grafemas (D-064): cada uno distinto tiene un número.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Dictionary {
    ids: HashMap<Box<str>, u32>,
    names: Vec<Box<str>>,
    /// Grafemas distintos que admite.
    capacity: u64,
}

impl Default for Dictionary {
    fn default() -> Self {
        Self::with_capacity(u32::MAX.into())
    }
}

impl Dictionary {
    fn with_capacity(capacity: u64) -> Self {
        Self {
            ids: HashMap::new(),
            names: Vec::new(),
            capacity,
        }
    }

    /// Número del grafema, asignando uno nuevo si no se había visto.
    pub(crate) fn intern(&mut self, grapheme: &str) -> Result<u32, CountOverflow> {
        if let Some(id) = self.ids.get(grapheme) {
            return Ok(*id);
        }
        let id = u32::try_from(self.names.len()).map_err(|_| CountOverflow)?;
        if u64::from(id) >= self.capacity {
            return Err(CountOverflow);
        }
        self.names.push(grapheme.into());
        self.ids.insert(grapheme.into(), id);
        Ok(id)
    }

    /// El diccionario de esos grafemas, numerados en su orden; `None` si no
    /// están en orden creciente, alguno está vacío o no caben en `u32`.
    pub(crate) fn restore(grapheme_names: Vec<String>) -> Option<Self> {
        let increasing = grapheme_names.windows(2).all(|pair| pair[0] < pair[1]);
        let empty = grapheme_names.first().is_some_and(String::is_empty);
        let mut dictionary = Self::default();
        if !increasing || empty || grapheme_names.len() as u64 > dictionary.capacity {
            return None;
        }
        for (id, name) in (0..).zip(grapheme_names) {
            let name: Box<str> = name.into();
            dictionary.ids.insert(name.clone(), id);
            dictionary.names.push(name);
        }
        Some(dictionary)
    }

    /// Los grafemas en el orden de sus números.
    pub(crate) fn names(&self) -> impl ExactSizeIterator<Item = &str> {
        self.names.iter().map(|name| &**name)
    }

    /// Grafemas distintos vistos.
    pub(crate) fn len(&self) -> usize {
        self.names.len()
    }

    pub(crate) fn name(&self, id: u32) -> &str {
        &self.names[id as usize]
    }

    /// Renumera en el orden de los grafemas, para que dos diccionarios con los
    /// mismos sean iguales. Devuelve el número nuevo de cada número anterior.
    pub(crate) fn canonicalize(&mut self) -> Vec<u32> {
        let mut order: Vec<u32> = (0..).take(self.names.len()).collect();
        order.sort_unstable_by_key(|id| &self.names[*id as usize]);
        let mut renamed = vec![0; order.len()];
        let mut names = Vec::with_capacity(order.len());
        for (new, old) in (0..).zip(order) {
            renamed[old as usize] = new;
            names.push(std::mem::take(&mut self.names[old as usize]));
        }
        for id in self.ids.values_mut() {
            *id = renamed[*id as usize];
        }
        self.names = names;
        renamed
    }
}

/// Identificadores de un patrón; las posiciones que la familia no usa valen 0.
pub(crate) type Key = [u32; 3];

/// Conteo de una familia con identificadores en lugar de grafemas.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Table {
    windows: u64,
    patterns: HashMap<Key, u64, Seeded>,
}

/// Conteos con identificadores: grafemas y una tabla por familia, en el orden de
/// las familias de quien los crea.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Tally {
    graphemes: u64,
    tables: Vec<Table>,
}

impl Tally {
    fn new(families: usize) -> Self {
        Self {
            graphemes: 0,
            tables: vec![Table::default(); families],
        }
    }

    pub(crate) fn graphemes(&self) -> u64 {
        self.graphemes
    }

    /// Ventanas de cada familia; nada si no se le sumó ningún conteo.
    pub(crate) fn windows(&self) -> impl Iterator<Item = u64> + '_ {
        self.tables.iter().map(|table| table.windows)
    }

    /// Los conteos con esos grafemas y, por familia, total de ventanas y entradas.
    /// `None` si algún total no es la suma de sus conteos.
    pub(crate) fn restore(graphemes: u64, tables: Vec<(u64, Vec<(Key, u64)>)>) -> Option<Self> {
        let table = |(windows, entries): (u64, Vec<(Key, u64)>)| {
            let counted = entries.iter().try_fold(0, |total, (_, c)| sum(total, *c));
            (counted == Ok(windows)).then(|| Table {
                windows,
                patterns: entries.into_iter().collect(),
            })
        };
        Some(Self {
            graphemes,
            tables: tables.into_iter().map(table).collect::<Option<_>>()?,
        })
    }

    /// Total de ventanas y entradas en orden de tupla, por familia.
    pub(crate) fn tables(&self) -> impl Iterator<Item = (u64, Vec<(Key, u64)>)> + '_ {
        self.tables.iter().map(|table| {
            let mut entries: Vec<_> = table.patterns.iter().map(|(k, c)| (*k, *c)).collect();
            entries.sort_unstable();
            (table.windows, entries)
        })
    }

    /// Patrones distintos sumando todas las familias.
    pub(crate) fn entries(&self) -> usize {
        self.tables.iter().map(|table| table.patterns.len()).sum()
    }

    /// Suma otros conteos de las mismas familias. Devuelve los patrones nuevos.
    pub(crate) fn add(&mut self, other: Self) -> Result<usize, CountOverflow> {
        let before = self.entries();
        self.tables.resize_with(other.tables.len(), Table::default);
        self.graphemes = sum(self.graphemes, other.graphemes)?;
        for (table, added) in self.tables.iter_mut().zip(other.tables) {
            table.windows = sum(table.windows, added.windows)?;
            for (key, count) in added.patterns {
                let total = table.patterns.entry(key).or_default();
                *total = sum(*total, count)?;
            }
        }
        Ok(self.entries() - before)
    }

    /// Cambia cada identificador por el que indica `renamed`.
    pub(crate) fn rename(&mut self, families: &[Family], renamed: &[u32]) {
        for (table, family) in self.tables.iter_mut().zip(families) {
            let length = family.pattern_length();
            table.patterns = std::mem::take(&mut table.patterns)
                .into_iter()
                .map(|(mut key, count)| {
                    for id in &mut key[..length] {
                        *id = renamed[*id as usize];
                    }
                    (key, count)
                })
                .collect();
        }
    }
}

/// Los conteos públicos de la suma de `tallies`.
pub(crate) fn materialize<'a>(
    dictionary: &Dictionary,
    families: &[Family],
    tallies: impl IntoIterator<Item = &'a Tally>,
) -> Result<Counts, CountOverflow> {
    let mut total = Tally::new(families.len());
    for tally in tallies {
        total.add(tally.clone())?;
    }
    let families = families
        .iter()
        .zip(total.tables)
        .map(|(family, table)| {
            let length = family.pattern_length();
            let patterns = table.patterns.into_iter().map(|(key, count)| {
                let names = key[..length].iter().map(|id| dictionary.name(*id).into());
                (names.collect(), count)
            });
            let counted = FamilyCounts {
                windows: table.windows,
                patterns: patterns.collect(),
            };
            (*family, counted)
        })
        .collect();
    Ok(Counts {
        graphemes: total.graphemes,
        families,
    })
}

/// Patrón de la ventana que termina en el último grafema de `recent`, si cabe.
fn pattern_ending(family: Family, recent: &VecDeque<u32>) -> Option<Key> {
    let start = recent.len().checked_sub(family.span()?)?;
    let last = recent.len() - 1;
    Some(match family {
        Family::Unigrams => [recent[last], 0, 0],
        Family::Bigrams | Family::Skipgrams(_) => [recent[start], recent[last], 0],
        Family::Trigrams => [recent[start], recent[start + 1], recent[last]],
    })
}

/// Contador grafema a grafema. Único lugar del núcleo donde se forman ventanas.
pub(crate) struct Accumulator {
    dictionary: Dictionary,
    /// Ordenadas y sin repetir.
    families: Vec<Family>,
    tally: Tally,
    /// Últimos grafemas del tramo en curso, los que aún pueden iniciar una ventana.
    recent: VecDeque<u32>,
    /// Ventana más larga entre las familias solicitadas.
    longest_span: usize,
    /// Patrones ya guardados fuera, que también ocupan `max_entries`.
    pub(crate) stored: usize,
}

impl Accumulator {
    pub(crate) fn new(families: &[Family]) -> Self {
        Self::resume(families, Dictionary::default())
    }

    /// Cuenta desde cero con un diccionario ya empezado.
    pub(crate) fn resume(families: &[Family], dictionary: Dictionary) -> Self {
        let families: BTreeSet<Family> = families.iter().copied().collect();
        let longest_span = families.iter().filter_map(|f| f.span()).max();
        Self {
            dictionary,
            tally: Tally::new(families.len()),
            families: families.into_iter().collect(),
            recent: VecDeque::new(),
            longest_span: longest_span.unwrap_or(1),
            stored: 0,
        }
    }

    pub(crate) fn push(&mut self, grapheme: &str) -> Result<(), CountOverflow> {
        increment(&mut self.tally.graphemes)?;
        if self.families.is_empty() {
            return Ok(());
        }
        let id = self.dictionary.intern(grapheme)?;
        if self.recent.len() == self.longest_span {
            self.recent.pop_front();
        }
        self.recent.push_back(id);
        for (family, table) in self.families.iter().zip(&mut self.tally.tables) {
            if let Some(pattern) = pattern_ending(*family, &self.recent) {
                increment(&mut table.windows)?;
                increment(table.patterns.entry(pattern).or_default())?;
            }
        }
        Ok(())
    }

    /// Termina el tramo: ninguna ventana posterior lo cruza.
    pub(crate) fn end_run(&mut self) {
        self.recent.clear();
    }

    /// Patrones guardados, patrones en curso y grafemas de la ventana en curso.
    pub(crate) fn entries(&self) -> usize {
        self.stored + self.tally.entries() + self.recent.len()
    }

    /// Lo retenido supera `max_entries`: los patrones con los grafemas de la
    /// ventana, o los grafemas distintos, que se guardan aunque no formen ninguno.
    pub(crate) fn exceeds(&self, max_entries: usize) -> bool {
        self.entries() > max_entries || self.dictionary.len() > max_entries
    }

    /// Entrega lo contado y empieza de cero, sin olvidar el diccionario.
    ///
    /// Las tablas nuevas reservan lo que ocupó este documento, y no más: casi
    /// todos se parecen al anterior y así no se redimensionan en cada uno.
    pub(crate) fn take(&mut self) -> Tally {
        self.recent.clear();
        let reserved = |table: &Table| Table {
            windows: 0,
            patterns: HashMap::with_capacity_and_hasher(table.patterns.len(), Seeded::default()),
        };
        let next = Tally {
            graphemes: 0,
            tables: self.tally.tables.iter().map(reserved).collect(),
        };
        std::mem::replace(&mut self.tally, next)
    }

    pub(crate) fn into_dictionary(self) -> Dictionary {
        self.dictionary
    }

    pub(crate) fn finish(self) -> Counts {
        materialize(&self.dictionary, &self.families, [&self.tally])
            .expect("una sola suma desde cero no desborda")
    }
}

fn sum(one: u64, other: u64) -> Result<u64, CountOverflow> {
    one.checked_add(other).ok_or(CountOverflow)
}

fn increment(counter: &mut u64) -> Result<(), CountOverflow> {
    *counter = sum(*counter, 1)?;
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
    fn adding_counts_past_the_maximum_fails_without_wrapping() {
        let full = Counts {
            graphemes: u64::MAX,
            families: BTreeMap::new(),
        };
        let one = Counts {
            graphemes: 1,
            families: BTreeMap::new(),
        };
        assert_eq!(Counts::sum(&[&full, &one], &[]), Err(CountOverflow));
        let counted = |windows, count| Counts {
            graphemes: 0,
            families: [(
                Family::Unigrams,
                FamilyCounts {
                    windows,
                    patterns: [(vec!["a".to_owned()], count)].into(),
                },
            )]
            .into(),
        };
        for (windows, count) in [(u64::MAX, 0), (0, u64::MAX)] {
            let parts = [&counted(windows, count), &counted(1, 1)];
            assert_eq!(Counts::sum(&parts, &[Family::Unigrams]), Err(CountOverflow));
        }
    }

    #[test]
    fn the_dictionary_fails_instead_of_reusing_an_identifier() {
        let mut dictionary = Dictionary::with_capacity(2);
        assert_eq!(dictionary.intern("a"), Ok(0));
        assert_eq!(dictionary.intern("b"), Ok(1));
        assert_eq!(dictionary.intern("a"), Ok(0));
        assert_eq!(dictionary.intern("c"), Err(CountOverflow));
        assert_eq!(dictionary.name(1), "b");
        assert_eq!(Dictionary::default().capacity, u64::from(u32::MAX));
    }

    /// Cuántos patrones caben sin redimensionar en la tabla del documento en curso.
    fn reserved(accumulator: &Accumulator) -> usize {
        accumulator.tally.tables[0].patterns.capacity()
    }

    #[test]
    fn a_document_reserves_what_the_previous_one_used() {
        let mut accumulator = Accumulator::new(&[Family::Unigrams]);
        for number in 0..1000 {
            accumulator.push(&number.to_string()).unwrap();
        }
        assert_eq!(accumulator.take().entries(), 1000);
        assert!(reserved(&accumulator) >= 1000);
        // Solo cuenta lo que ocupó el último: no arrastra el máximo.
        accumulator.push("1").unwrap();
        accumulator.take();
        assert!((1..100).contains(&reserved(&accumulator)));
    }

    #[test]
    fn without_families_no_grapheme_is_numbered() {
        let mut accumulator = Accumulator::new(&[]);
        for grapheme in ["a", "b", "a"] {
            accumulator.push(grapheme).unwrap();
        }
        assert_eq!(accumulator.dictionary.len(), 0);
        assert_eq!(accumulator.finish().graphemes(), 3);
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
