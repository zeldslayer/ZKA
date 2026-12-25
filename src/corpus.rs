//! Texto ya decodificado convertido en grafemas procesados.

use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

/// Unidad de texto de entrada con límites propios: segmentos ordenados que
/// ninguna ventana estadística puede cruzar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Document {
    segments: Vec<String>,
}

impl Document {
    /// Crea un documento a partir de sus segmentos, en orden.
    pub fn from_segments<I, S>(segments: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            segments: segments.into_iter().map(Into::into).collect(),
        }
    }
}

/// Tramo continuo de grafemas procesados.
pub type Run = Vec<String>;

/// Corpus procesado. Conserva los documentos y, dentro de cada uno, sus tramos.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProcessedCorpus {
    documents: Vec<Vec<Run>>,
}

impl ProcessedCorpus {
    /// Documentos en orden de entrada, cada uno con sus tramos no vacíos.
    pub fn documents(&self) -> &[Vec<Run>] {
        &self.documents
    }
}

/// Procesa documentos y devuelve sus grafemas sin fusionar límites.
pub fn process(documents: &[Document]) -> ProcessedCorpus {
    let documents = documents
        .iter()
        .map(|document| {
            document
                .segments
                .iter()
                .map(|segment| graphemes(segment))
                .filter(|run| !run.is_empty())
                .collect()
        })
        .collect();
    ProcessedCorpus { documents }
}

/// Normalización base de un segmento: CRLF y CR a LF, y después NFC.
fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n").nfc().collect()
}

/// Normaliza y divide en grafemas extendidos.
fn graphemes(text: &str) -> Run {
    normalize(text).graphemes(true).map(str::to_owned).collect()
}
