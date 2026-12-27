//! Corpus compuestos: varios perfiles leídos como uno (METRICS §2).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::identity::Fingerprint;
use crate::profile::{CorpusProfile, Uncertainty};
use crate::statistics::{
    CountOverflow, Counts, Family, Pattern, Ratio, Unavailable, WrongPatternLength,
};

/// Un corpus guardado: nombre y versión.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Reference {
    /// Nombre del corpus.
    pub corpus: String,
    /// Número de la versión.
    pub version: u32,
}

/// Un perfil que entra en un compuesto, con la referencia que lo identifica.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    /// De qué corpus es.
    pub reference: Reference,
    /// Sus conteos.
    pub profile: CorpusProfile,
}

/// Qué hacer si los componentes de una mezcla se procesaron con reglas distintas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Processing {
    /// Rechazar la mezcla.
    MustMatch,
    /// Aceptarla y advertirlo.
    MayDiffer,
}

/// Un componente dentro de un compuesto.
#[derive(Debug, Clone, PartialEq)]
pub struct Member {
    component: Component,
    given: Option<f64>,
    weight: Option<f64>,
}

impl Member {
    /// El componente.
    pub fn component(&self) -> &Component {
        &self.component
    }

    /// El peso que se dio; `None` en la suma directa.
    pub fn given(&self) -> Option<f64> {
        self.given
    }

    /// El peso normalizado.
    pub fn weight(&self) -> Option<f64> {
        self.weight
    }

    /// Cuenta en los resultados: peso positivo en la mezcla, algún grafema en
    /// la suma directa.
    fn takes_part(&self) -> bool {
        match self.given {
            Some(given) => given > 0.0,
            None => self.graphemes() > 0,
        }
    }

    fn graphemes(&self) -> u64 {
        self.component.profile.counts().graphemes()
    }
}

/// Tasas de un patrón observado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatternRates {
    /// Ocurrencias por grafema.
    pub per_grapheme: f64,
    /// Fracción de las ventanas de la familia.
    pub share: f64,
}

/// Una familia de un compuesto. Un patrón ausente vale cero.
#[derive(Debug, Clone, PartialEq)]
pub struct FamilyRates {
    /// Ventanas por grafema.
    pub windows_per_grapheme: f64,
    /// Patrones observados.
    pub patterns: BTreeMap<Pattern, PatternRates>,
}

/// Tasas de un patrón consultado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rates {
    /// Ocurrencias por grafema.
    pub per_grapheme: Result<f64, Unavailable>,
    /// Fracción de las ventanas de la familia.
    pub share: Result<f64, Unavailable>,
}

/// Motivo por el que no se puede componer.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CompositeError {
    /// No hay ningún componente.
    NoComponents,
    /// La misma referencia figura dos veces.
    Repeated(Reference),
    /// Los corpus se procesaron con reglas distintas.
    DifferentProcessing,
    /// El peso no es finito, es negativo o es tan pequeño frente al mayor que
    /// no se puede normalizar.
    InvalidWeight(Reference),
    /// Ningún peso es positivo.
    NoPositiveWeight,
    /// Un corpus sin grafemas no tiene tasas que ponderar.
    EmptyWithWeight(Reference),
    /// Los totales de la suma directa no caben en 64 bits.
    CountOverflow,
}

impl fmt::Display for Reference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "«{}» (versión {})", self.corpus, self.version)
    }
}

impl fmt::Display for CompositeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoComponents => f.write_str("no hay ningún corpus que componer"),
            Self::Repeated(reference) => write!(f, "{reference} figura dos veces"),
            Self::DifferentProcessing => {
                f.write_str("los corpus se procesaron con reglas distintas")
            }
            Self::InvalidWeight(reference) => write!(f, "el peso de {reference} no es válido"),
            Self::NoPositiveWeight => f.write_str("ningún peso es positivo"),
            Self::EmptyWithWeight(reference) => {
                write!(f, "{reference} no tiene grafemas y su peso es positivo")
            }
            Self::CountOverflow => CountOverflow.fmt(f),
        }
    }
}

impl std::error::Error for CompositeError {}

/// Peso normalizado positivo más pequeño que se admite. Con él, ningún término
/// de una mezcla llega a ser subnormal, sea cual sea N.
const SMALLEST_WEIGHT: f64 = 1e-200;

/// Varios corpus leídos como uno. No cambia una vez creado.
#[derive(Debug, Clone, PartialEq)]
pub struct Composite {
    /// Por referencia.
    members: Vec<Member>,
    /// Solo en la suma directa.
    counts: Option<Counts>,
    /// Se mezclan corpus procesados con reglas distintas, porque se aceptó.
    differs: bool,
}

impl Composite {
    /// Suma directa: los conteos enteros de todos, como un solo corpus.
    pub fn sum(components: Vec<Component>) -> Result<Self, CompositeError> {
        let member = |component| Member {
            component,
            given: None,
            weight: None,
        };
        let mut members = sorted(components.into_iter().map(member))?;
        if differs(members.iter()) {
            return Err(CompositeError::DifferentProcessing);
        }
        let counts: Vec<&Counts> = members
            .iter()
            .map(|member| member.component.profile.counts())
            .collect();
        // Cada familia distinta se mira una vez: miembros por familias.
        let families: BTreeSet<Family> = members
            .iter()
            .flat_map(|member| &member.component.profile.configuration().families)
            .copied()
            .collect();
        let families: Vec<Family> = families
            .into_iter()
            .filter(|family| lacking(&members, *family).is_empty())
            .collect();
        let counts = Counts::sum(&counts, &families).map_err(|_| CompositeError::CountOverflow)?;
        let total = counts.graphemes();
        if total > 0 {
            for member in &mut members {
                member.weight = Some(ratio(member.graphemes(), total));
            }
        }
        Ok(Self {
            members,
            counts: Some(counts),
            differs: false,
        })
    }

    /// Mezcla con pesos fijos: cada componente aporta sus tasas por grafema.
    pub fn mix(
        components: Vec<(Component, f64)>,
        processing: Processing,
    ) -> Result<Self, CompositeError> {
        let member = |(component, given): (Component, f64)| Member {
            component,
            given: Some(given),
            weight: None,
        };
        let mut members = sorted(components.into_iter().map(member))?;
        let differs = differs(members.iter().filter(|m| m.takes_part()));
        if differs && processing == Processing::MustMatch {
            return Err(CompositeError::DifferentProcessing);
        }
        normalize(&mut members)?;
        let empty = |member: &&Member| member.takes_part() && member.graphemes() == 0;
        if let Some(member) = members.iter().find(empty) {
            let reference = member.component.reference.clone();
            return Err(CompositeError::EmptyWithWeight(reference));
        }
        Ok(Self {
            members,
            counts: None,
            differs,
        })
    }

    /// Los componentes, por referencia.
    pub fn members(&self) -> &[Member] {
        &self.members
    }

    /// Conteos totales: solo los tiene la suma directa.
    pub fn counts(&self) -> Option<&Counts> {
        self.counts.as_ref()
    }

    /// Los corpus que impiden usar una familia: los que intervienen y no la
    /// cuentan o, si no interviene ninguno, todos los que no la cuentan. Sin
    /// ellos, la familia está disponible; no se renormalizan los pesos.
    pub fn lacking(&self, family: Family) -> Vec<&Reference> {
        lacking(&self.members, family)
    }

    /// Documentos, con multiplicidad: de todos en la suma directa y de los que
    /// intervienen en la mezcla. `None` si no caben en 64 bits.
    pub fn documents(&self) -> Option<u64> {
        self.population().try_fold(0, |total: u64, member| {
            total.checked_add(member.component.profile.documents())
        })
    }

    /// Documentos distintos de la unión de esos mismos corpus; `None` si no se
    /// puede saber porque varios tienen documentos y alguno no tiene huellas.
    pub fn unique_documents(&self) -> Option<u64> {
        let profiles: Vec<&CorpusProfile> = self
            .population()
            .map(|member| &member.component.profile)
            .filter(|profile| profile.documents() > 0)
            .collect();
        if let [only] = profiles[..] {
            return Some(only.unique_documents());
        }
        let mut union = BTreeSet::<&Fingerprint>::new();
        for profile in profiles {
            union.extend(profile.manifest()?.keys());
        }
        Some(union.len() as u64)
    }

    /// Qué incertidumbre permite el compuesto: la del peor de los que
    /// intervienen. Con documentos comunes no es estimable; si no se puede
    /// saber si los hay, es como mucho exploratoria.
    pub fn uncertainty(&self) -> Uncertainty {
        let profiles: Vec<&CorpusProfile> = self
            .taking_part()
            .map(|member| &member.component.profile)
            .collect();
        let each = |wanted| profiles.iter().any(|p| p.uncertainty() == wanted);
        // Una pasada: en un manifiesto no se repiten huellas, así que una ya
        // vista es de otro corpus.
        let mut seen = BTreeSet::new();
        let mut fingerprints = profiles.iter().filter_map(|p| p.manifest()).flatten();
        let overlapping = fingerprints.any(|(fingerprint, _)| !seen.insert(fingerprint));
        let unverifiable = profiles.len() > 1 && profiles.iter().any(|p| p.manifest().is_none());
        if profiles.is_empty() || each(Uncertainty::Unavailable) || overlapping {
            Uncertainty::Unavailable
        } else if each(Uncertainty::Exploratory) || unverifiable {
            Uncertainty::Exploratory
        } else {
            Uncertainty::Available
        }
    }

    /// F pliegues significan lo mismo en todos los que intervienen: F de 2 a
    /// cada K, y el mismo K o F divisor de todos.
    pub fn has_coherent_folds(&self, folds: u32) -> bool {
        let partitions: Vec<u32> = self
            .taking_part()
            .map(|member| member.component.profile.partition_count().get())
            .collect();
        let same = partitions.windows(2).all(|pair| pair[0] == pair[1]);
        !partitions.is_empty()
            && folds >= 2
            && partitions.iter().all(|k| folds <= *k)
            && (same || partitions.iter().all(|k| k % folds == 0))
    }

    /// Los corpus cuyos documentos forman el compuesto.
    fn population(&self) -> impl Iterator<Item = &Member> {
        let all = self.counts.is_some();
        self.members.iter().filter(move |m| all || m.takes_part())
    }

    /// Los miembros que intervienen en los resultados.
    pub(crate) fn taking_part(&self) -> impl Iterator<Item = &Member> {
        self.members.iter().filter(|member| member.takes_part())
    }

    /// Se mezclan corpus procesados con reglas distintas.
    pub(crate) fn differs(&self) -> bool {
        self.differs
    }

    /// Una familia completa.
    pub fn family(&self, family: Family) -> Result<FamilyRates, Unavailable> {
        if let Some(counts) = &self.counts {
            return family_of(counts, family);
        }
        let windows_per_grapheme = self.windows_per_grapheme(family)?;
        let mut terms = BTreeMap::<&Pattern, Vec<f64>>::new();
        for (weight, counts) in self.weighted() {
            let counted = counts.family(family);
            let counted = counted.ok_or(Unavailable::FamilyNotCounted)?;
            for (pattern, count) in counted.patterns() {
                let term = weight * ratio(*count, counts.graphemes());
                terms.entry(pattern).or_default().push(term);
            }
        }
        let patterns = terms.into_iter().map(|(pattern, terms)| {
            let per_grapheme = sum(terms);
            let share = per_grapheme / windows_per_grapheme;
            let rates = PatternRates {
                per_grapheme,
                share,
            };
            (pattern.clone(), rates)
        });
        Ok(FamilyRates {
            windows_per_grapheme,
            patterns: patterns.collect(),
        })
    }

    /// Las tasas de un patrón; los grafemas, como en [`Counts::pattern`].
    pub fn pattern(&self, family: Family, pattern: &[&str]) -> Result<Rates, WrongPatternLength> {
        let (expected, found) = (family.pattern_length(), pattern.len());
        if expected != found {
            return Err(WrongPatternLength { expected, found });
        }
        if let Some(counts) = &self.counts {
            let found = counts.pattern(family, pattern)?;
            let value = |exact: Result<Ratio, _>| {
                exact.map(|exact| ratio(exact.numerator(), exact.denominator()))
            };
            return Ok(Rates {
                per_grapheme: value(found.per_grapheme),
                share: value(found.share),
            });
        }
        let mut terms = Vec::new();
        for (weight, counts) in self.weighted() {
            let count = match counts.pattern(family, pattern)?.count {
                Ok(count) => count,
                Err(unavailable) => return Ok(Rates::unavailable(unavailable)),
            };
            terms.push(weight * ratio(count, counts.graphemes()));
        }
        let per_grapheme = sum(terms);
        let share = self.windows_per_grapheme(family).and_then(|windows| {
            (windows > 0.0)
                .then(|| per_grapheme / windows)
                .ok_or(Unavailable::ZeroDenominator)
        });
        Ok(Rates {
            per_grapheme: Ok(per_grapheme),
            share,
        })
    }

    fn windows_per_grapheme(&self, family: Family) -> Result<f64, Unavailable> {
        let term = |(weight, counts): (f64, &Counts)| {
            let counted = counts.family(family);
            let counted = counted.ok_or(Unavailable::FamilyNotCounted)?;
            Ok(weight * ratio(counted.windows(), counts.graphemes()))
        };
        Ok(sum(self.weighted().map(term).collect::<Result<_, _>>()?))
    }

    /// Los conteos que se promedian, cada uno con su peso.
    fn weighted(&self) -> impl Iterator<Item = (f64, &Counts)> {
        let members = self.taking_part();
        members.filter_map(|member| Some((member.weight?, member.component.profile.counts())))
    }
}

impl Rates {
    fn unavailable(reason: Unavailable) -> Self {
        Self {
            per_grapheme: Err(reason),
            share: Err(reason),
        }
    }
}

/// Documentos distintos que dos corpus tienen en común; `None` si alguno no
/// conserva sus huellas.
pub(crate) fn shared_documents(one: &CorpusProfile, other: &CorpusProfile) -> Option<u64> {
    let (one, other) = (one.manifest()?, other.manifest()?);
    Some(one.keys().filter(|f| other.contains_key(f)).count() as u64)
}

/// No todos tienen las mismas reglas de procesamiento.
fn differs<'a>(members: impl Iterator<Item = &'a Member>) -> bool {
    let mut rules = members.map(|m| &m.component.profile.configuration().processing);
    let first = rules.next();
    rules.any(|other| Some(other) != first)
}

/// Los miembros que deciden algo del conjunto: los que intervienen o, si no
/// interviene ninguno, todos.
fn scope(members: &[Member]) -> impl Iterator<Item = &Member> {
    let none = !members.iter().any(Member::takes_part);
    members.iter().filter(move |m| none || m.takes_part())
}

fn lacking(members: &[Member], family: Family) -> Vec<&Reference> {
    let missing = |m: &&Member| m.component.profile.counts().family(family).is_none();
    let found = scope(members).filter(missing);
    found.map(|m| &m.component.reference).collect()
}

/// Los miembros por referencia, que es el orden de los errores y las
/// advertencias; ningún resultado depende de él.
fn sorted(members: impl Iterator<Item = Member>) -> Result<Vec<Member>, CompositeError> {
    let mut members: Vec<Member> = members.collect();
    if members.is_empty() {
        return Err(CompositeError::NoComponents);
    }
    members.sort_by(|one, other| one.component.reference.cmp(&other.component.reference));
    let mut pairs = members.windows(2);
    if let Some(pair) = pairs.find(|p| p[0].component.reference == p[1].component.reference) {
        return Err(CompositeError::Repeated(
            pair[0].component.reference.clone(),
        ));
    }
    Ok(members)
}

/// Normaliza los pesos de los miembros de una mezcla.
fn normalize(members: &mut [Member]) -> Result<(), CompositeError> {
    let given: Vec<f64> = members.iter().filter_map(|member| member.given).collect();
    let normalized = normalized_weights(&given).map_err(|invalid| match invalid {
        Some(at) => CompositeError::InvalidWeight(members[at].component.reference.clone()),
        None => CompositeError::NoPositiveWeight,
    })?;
    for (member, weight) in members.iter_mut().zip(normalized) {
        member.weight = Some(weight);
    }
    Ok(())
}

/// Los pesos normalizados; si no valen, la posición del primero que no sirve o
/// nada si ninguno es positivo. Solo depende de los pesos, así que el almacén
/// los comprueba antes de leer ningún corpus.
///
/// Dividirlos antes por el mayor evita que su suma desborde y conserva los muy
/// pequeños cuando todos lo son.
pub(crate) fn normalized_weights(given: &[f64]) -> Result<Vec<f64>, Option<usize>> {
    let usable = |weight: f64| weight.is_finite() && weight >= 0.0;
    let largest = given
        .iter()
        .copied()
        .filter(|weight| usable(*weight))
        .fold(0.0, f64::max);
    // Sin ningún peso positivo nada se divide: el total queda en cero.
    let scaled = |weight: f64| {
        if usable(weight) && weight > 0.0 {
            weight / largest
        } else {
            0.0
        }
    };
    let total = sum(given.iter().map(|weight| scaled(*weight)).collect());
    let normalized = given.iter().enumerate().map(|(at, &weight)| {
        let normalized = if weight > 0.0 {
            scaled(weight) / total
        } else {
            0.0
        };
        if !usable(weight) || (weight > 0.0 && normalized < SMALLEST_WEIGHT) {
            return Err(Some(at));
        }
        Ok(normalized)
    });
    let normalized = normalized.collect::<Result<Vec<_>, _>>()?;
    if total == 0.0 {
        return Err(None);
    }
    Ok(normalized)
}

/// Una familia de unos conteos exactos.
fn family_of(counts: &Counts, family: Family) -> Result<FamilyRates, Unavailable> {
    let counted = counts.family(family);
    let counted = counted.ok_or(Unavailable::FamilyNotCounted)?;
    if counts.graphemes() == 0 {
        return Err(Unavailable::ZeroDenominator);
    }
    let rates = |(pattern, count): (&Pattern, &u64)| {
        let rates = PatternRates {
            per_grapheme: ratio(*count, counts.graphemes()),
            share: ratio(*count, counted.windows()),
        };
        (pattern.clone(), rates)
    };
    Ok(FamilyRates {
        windows_per_grapheme: ratio(counted.windows(), counts.graphemes()),
        patterns: counted.patterns().iter().map(rates).collect(),
    })
}

/// Cociente de dos conteos. Dividir antes de ponderar hace que repetir un corpus
/// no cambie ningún bit.
fn ratio(count: u64, total: u64) -> f64 {
    count as f64 / total as f64
}

/// De menor a mayor: el resultado no depende del orden de los componentes.
fn sum(mut terms: Vec<f64>) -> f64 {
    terms.sort_unstable_by(f64::total_cmp);
    terms.into_iter().fold(0.0, |total, term| total + term)
}

#[cfg(test)]
mod tests {
    //! Tamaños que ningún texto real alcanza.
    use super::*;
    use crate::profile::{Configuration, Observations, Origins, Part, PartitionCount, Stored};
    use crate::statistics::{Dictionary, Tally};

    /// Un documento de `graphemes` grafemas con esos bigramas sobre `a` y `b`.
    fn component(name: &str, graphemes: u64, bigrams: &[([u32; 3], u64)]) -> Component {
        let windows = bigrams.iter().map(|(_, count)| count).sum();
        let part = Part {
            documents: 1,
            unique_documents: 1,
            tally: Tally::restore(graphemes, vec![(windows, bigrams.to_vec())]).unwrap(),
        };
        let stored = Stored {
            configuration: Configuration {
                processing: Default::default(),
                families: vec![Family::Bigrams],
            },
            partition_count: PartitionCount::new(1).unwrap(),
            dictionary: Dictionary::restore(vec!["a".into(), "b".into()]).unwrap(),
            parts: [(0, part)].into(),
            documents: 1,
            manifest: [(Fingerprint::from_bytes([0; 32]), 1)].into(),
            observations: Observations {
                encodings: [(crate::import::Encoding::Utf8, 1)].into(),
                ..Default::default()
            },
            origins: Origins {
                texts: 1,
                ..Default::default()
            },
        };
        Component {
            reference: Reference {
                corpus: name.into(),
                version: 1,
            },
            profile: CorpusProfile::restore(stored).unwrap(),
        }
    }

    #[test]
    fn the_smallest_weight_keeps_the_share_of_the_largest_corpus() {
        let without = component("sin", 1, &[]);
        let huge = component("enorme", u64::MAX, &[([0, 1, 0], 1), ([1, 0, 0], 2)]);
        let components = vec![(without, 1.0), (huge, 1e-199)];
        let mix = Composite::mix(components, Processing::MustMatch).unwrap();
        let rates = mix.pattern(Family::Bigrams, &["a", "b"]).unwrap();
        assert!(rates.per_grapheme.unwrap().is_normal());
        assert!((rates.share.unwrap() * 3.0 - 1.0).abs() <= 1e-14);
    }
}
