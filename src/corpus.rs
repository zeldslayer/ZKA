//! Texto ya decodificado convertido en grafemas procesados.

use std::collections::BTreeMap;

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

/// Tratamiento de un grafema al procesar el texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Action {
    /// Conserva el grafema.
    #[default]
    Preserve,
    /// Elimina el grafema y une a sus vecinos.
    Remove,
    /// Elimina el grafema e interrumpe la continuidad.
    Boundary,
}

/// Perfil de procesamiento: acción por grafema. Lo no mencionado se conserva.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Profile {
    rules: BTreeMap<String, Action>,
}

/// Motivo por el que un perfil no es válido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    /// La clave de la regla, ya normalizada, no es exactamente un grafema.
    NotASingleGrapheme(String),
    /// Dos reglas asignan acciones distintas al mismo grafema normalizado.
    ConflictingRules(String),
}

impl std::fmt::Display for ProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotASingleGrapheme(key) => {
                write!(f, "la regla {key:?} no es exactamente un grafema")
            }
            Self::ConflictingRules(key) => {
                write!(f, "reglas contradictorias para el grafema {key:?}")
            }
        }
    }
}

impl std::error::Error for ProfileError {}

impl Profile {
    /// Crea un perfil. Las claves reciben la misma normalización que el texto.
    pub fn new<'a, I>(rules: I) -> Result<Self, ProfileError>
    where
        I: IntoIterator<Item = (&'a str, Action)>,
    {
        let mut accepted = BTreeMap::new();
        for (key, action) in rules {
            let mut key = graphemes(key);
            if key.len() != 1 {
                return Err(ProfileError::NotASingleGrapheme(key.concat()));
            }
            let grapheme = key.remove(0);
            match accepted.get(&grapheme) {
                Some(previous) if *previous != action => {
                    return Err(ProfileError::ConflictingRules(grapheme));
                }
                _ => accepted.insert(grapheme, action),
            };
        }
        Ok(Self { rules: accepted })
    }

    /// Acción aplicable a un grafema normalizado.
    pub fn action_for(&self, grapheme: &str) -> Action {
        self.rules.get(grapheme).copied().unwrap_or_default()
    }

    /// Las reglas, con sus claves ya normalizadas, en orden de bytes.
    pub fn rules(&self) -> impl ExactSizeIterator<Item = (&str, Action)> {
        self.rules
            .iter()
            .map(|(key, action)| (key.as_str(), *action))
    }

    /// Alguna regla une a los vecinos de un grafema eliminado.
    pub(crate) fn removes(&self) -> bool {
        self.rules.values().any(|action| *action == Action::Remove)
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
///
/// Por segmento: CRLF y CR a LF, NFC, división en grafemas extendidos y una
/// única pasada de reglas. Cada tramo superviviente se normaliza y segmenta de
/// nuevo, sin volver a filtrar (Q11). Los tramos vacíos no se emiten.
pub fn process(documents: &[Document], profile: &Profile) -> ProcessedCorpus {
    let documents = documents
        .iter()
        .map(|document| {
            document
                .segments
                .iter()
                .flat_map(|segment| process_segment(segment, profile))
                .collect()
        })
        .collect();
    ProcessedCorpus { documents }
}

fn process_segment(segment: &str, profile: &Profile) -> Vec<Run> {
    let mut surviving = vec![String::new()];
    for grapheme in graphemes(segment) {
        match profile.action_for(&grapheme) {
            Action::Preserve => surviving
                .last_mut()
                .expect("siempre hay un tramo abierto")
                .push_str(&grapheme),
            Action::Remove => {}
            Action::Boundary => surviving.push(String::new()),
        }
    }
    surviving
        .iter()
        .map(|run| graphemes(run))
        .filter(|run| !run.is_empty())
        .collect()
}

/// Normalización base: CRLF y CR a LF, y después NFC. Única definición del núcleo.
///
/// Es perezosa: solo retiene la secuencia combinante en curso.
pub(crate) fn base_chars(chars: impl Iterator<Item = char>) -> impl Iterator<Item = char> {
    unify_line_endings(chars).nfc()
}

/// Primera etapa de la normalización base: CRLF y CR a LF.
pub(crate) fn unify_line_endings(chars: impl Iterator<Item = char>) -> impl Iterator<Item = char> {
    let mut after_carriage_return = false;
    chars.filter_map(move |c| {
        let completes_pair = after_carriage_return && c == '\n';
        after_carriage_return = c == '\r';
        match c {
            _ if completes_pair => None,
            '\r' => Some('\n'),
            _ => Some(c),
        }
    })
}

/// Normaliza y divide en grafemas extendidos.
pub(crate) fn graphemes(text: &str) -> Run {
    let base: String = base_chars(text.chars()).collect();
    base.graphemes(true).map(str::to_owned).collect()
}
