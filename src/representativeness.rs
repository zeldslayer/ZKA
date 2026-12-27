//! Advertencias descriptivas sobre lo que un corpus puede representar (TP-025,
//! umbrales provisionales).
//!
//! No bloquean ni cambian ningún resultado. Que no haya ninguna no significa que
//! el corpus sea representativo de un idioma, un autor o un uso.

use crate::composite::{shared_documents, Composite, Member, Reference};
use crate::profile::CorpusProfile;

/// A partir de dónde se advierte.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thresholds {
    /// Grafemas por debajo de los cuales una muestra es pequeña.
    pub small_sample: u64,
    /// Peso normalizado desde el que una muestra pequeña pesa mucho.
    pub high_weight: f64,
    /// Fracción de los grafemas en una sola partición.
    pub concentration: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            small_sample: 10_000,
            high_weight: 0.20,
            concentration: 0.50,
        }
    }
}

/// Margen relativo con el que se da por alcanzado un umbral.
const ROUNDING: f64 = 1e-12;

/// El valor llega al umbral, salvo por el redondeo de calcularlo.
fn reaches(value: f64, threshold: f64) -> bool {
    value >= threshold * (1.0 - ROUNDING)
}

/// Algo que conviene saber de un corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// Tiene grafemas, pero menos que el umbral.
    SmallSample {
        /// Grafemas procesados (N).
        graphemes: u64,
    },
    /// Una partición reúne una fracción alta de los grafemas.
    HighConcentration {
        /// Grafemas de la partición mayor.
        largest: u64,
        /// Grafemas procesados (N).
        graphemes: u64,
    },
    /// Hay documentos repetidos.
    RepeatedDocuments {
        /// Documentos, con multiplicidad.
        documents: u64,
        /// Documentos distintos.
        unique: u64,
    },
}

/// Algo que conviene saber de un compuesto. Solo se advierte de los corpus que
/// intervienen.
#[derive(Debug, Clone, PartialEq)]
pub enum CompositeWarning {
    /// Una advertencia de uno de sus corpus.
    Component {
        /// De cuál.
        reference: Reference,
        /// Qué.
        warning: Warning,
    },
    /// En una mezcla, una muestra pequeña con mucho peso.
    SmallSampleHighWeight {
        /// De qué corpus.
        reference: Reference,
        /// Grafemas procesados (N).
        graphemes: u64,
        /// Peso normalizado.
        weight: f64,
    },
    /// Se mezclan corpus procesados con reglas distintas.
    DifferentProcessing,
    /// Dos corpus tienen documentos en común.
    Overlap {
        /// El de referencia menor.
        one: Reference,
        /// El otro.
        other: Reference,
        /// Documentos distintos en común.
        documents: u64,
    },
    /// No conserva huellas: no se sabe si comparte documentos con los demás.
    UnverifiableOverlap {
        /// Qué corpus.
        reference: Reference,
    },
}

impl Composite {
    /// Las advertencias del compuesto: las de cada corpus por orden de
    /// referencia y después las del conjunto.
    pub fn warnings(&self, thresholds: &Thresholds) -> Vec<CompositeWarning> {
        let members: Vec<&Member> = self.taking_part().collect();
        let mut warnings = Vec::new();
        for member in &members {
            let component = member.component();
            let reference = &component.reference;
            for warning in component.profile.warnings(thresholds) {
                warnings.push(CompositeWarning::Component {
                    reference: reference.clone(),
                    warning,
                });
            }
            let graphemes = component.profile.counts().graphemes();
            let mixed = self.counts().is_none();
            let weight = member.weight().filter(|weight| {
                mixed
                    && reaches(*weight, thresholds.high_weight)
                    && graphemes < thresholds.small_sample
            });
            if let Some(weight) = weight {
                warnings.push(CompositeWarning::SmallSampleHighWeight {
                    reference: reference.clone(),
                    graphemes,
                    weight,
                });
            }
        }
        if self.differs() {
            warnings.push(CompositeWarning::DifferentProcessing);
        }
        let components = members.iter().map(|member| member.component());
        for (at, one) in components.clone().enumerate() {
            for other in components.clone().skip(at + 1) {
                let shared = shared_documents(&one.profile, &other.profile);
                if let Some(documents @ 1..) = shared {
                    warnings.push(CompositeWarning::Overlap {
                        one: one.reference.clone(),
                        other: other.reference.clone(),
                        documents,
                    });
                }
            }
        }
        if members.len() > 1 {
            let bare = components.filter(|c| c.profile.manifest().is_none());
            warnings.extend(bare.map(|c| CompositeWarning::UnverifiableOverlap {
                reference: c.reference.clone(),
            }));
        }
        warnings
    }
}

impl CorpusProfile {
    /// Las advertencias de este corpus, en el orden de [`Warning`].
    pub fn warnings(&self, thresholds: &Thresholds) -> Vec<Warning> {
        let graphemes = self.counts().graphemes();
        let largest = self.parts().values().map(|part| part.tally.graphemes());
        let largest = largest.max().unwrap_or(0);
        let (documents, unique) = (self.documents(), self.unique_documents());
        let small = (1..thresholds.small_sample)
            .contains(&graphemes)
            .then_some(Warning::SmallSample { graphemes });
        let concentrated = (graphemes > 0
            && reaches(largest as f64 / graphemes as f64, thresholds.concentration))
        .then_some(Warning::HighConcentration { largest, graphemes });
        let repeated =
            (documents > unique).then_some(Warning::RepeatedDocuments { documents, unique });
        [small, concentrated, repeated]
            .into_iter()
            .flatten()
            .collect()
    }
}
