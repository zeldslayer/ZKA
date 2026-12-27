//! Advertencias descriptivas sobre lo que un corpus puede representar (TP-025,
//! umbrales provisionales).
//!
//! No bloquean ni cambian ningún resultado. Que no haya ninguna no significa que
//! el corpus sea representativo de un idioma, un autor o un uso.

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
            && largest as f64 / graphemes as f64 >= thresholds.concentration)
            .then_some(Warning::HighConcentration { largest, graphemes });
        let repeated =
            (documents > unique).then_some(Warning::RepeatedDocuments { documents, unique });
        [small, concentrated, repeated]
            .into_iter()
            .flatten()
            .collect()
    }
}
