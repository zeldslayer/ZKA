//! Corpus compuestos: varios perfiles leídos como uno (METRICS §2).

use std::collections::BTreeMap;

use crate::profile::CorpusProfile;
use crate::statistics::{Counts, Family, Pattern, Unavailable, WrongPatternLength};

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

    /// Cuenta en los resultados.
    fn takes_part(&self) -> bool {
        self.given.is_some_and(|given| given > 0.0)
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
pub enum CompositeError {}

/// Varios corpus leídos como uno. No cambia una vez creado.
#[derive(Debug, Clone, PartialEq)]
pub struct Composite {
    /// Por referencia.
    members: Vec<Member>,
    /// Solo en la suma directa.
    counts: Option<Counts>,
}

impl Composite {
    /// Mezcla con pesos fijos: cada componente aporta sus tasas por grafema.
    pub fn mix(
        components: Vec<(Component, f64)>,
        _processing: Processing,
    ) -> Result<Self, CompositeError> {
        let total: f64 = components.iter().map(|(_, weight)| *weight).sum();
        let member = |(component, given): (Component, f64)| Member {
            component,
            given: Some(given),
            weight: Some(given / total),
        };
        let mut members: Vec<Member> = components.into_iter().map(member).collect();
        members.sort_by(|one, other| one.component.reference.cmp(&other.component.reference));
        Ok(Self {
            members,
            counts: None,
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

    /// Una familia completa.
    pub fn family(&self, family: Family) -> Result<FamilyRates, Unavailable> {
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
        let members = self.members.iter().filter(|member| member.takes_part());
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
