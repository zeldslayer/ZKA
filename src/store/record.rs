//! La forma canónica de una versión: lo que dice cada tabla y cómo se traduce
//! de y a un perfil.

use std::collections::BTreeMap;
use std::num::NonZeroUsize;

use sha2::{Digest, Sha256};

use super::codec;
use super::error::{corrupt, StoreError};
use crate::corpus::{Action, Profile};
use crate::identity::{Fingerprint, SCHEME};
use crate::import::Encoding;
use crate::profile::{
    Configuration, CorpusProfile, Observations, Origins, Part, PartitionCount, Stored,
};
use crate::statistics::{Dictionary, Family, Tally};

/// Versión del formato de los bloques.
const CODEC: i64 = 1;

/// Encabezado del resumen: cambia si cambia la forma canónica.
const CANONICAL_FORM: &str = "ZKA-STORE/1";

/// Versión de este programa, solo como dato de procedencia.
const PROGRAM: &str = env!("CARGO_PKG_VERSION");

/// Versión de Unicode con la que se normaliza y se segmenta.
fn unicode() -> String {
    let (a, b, c) = unicode_normalization::UNICODE_VERSION;
    let (d, e, f) = unicode_segmentation::UNICODE_VERSION;
    let normalization = format!("{a}.{b}.{c}");
    let segmentation = format!("{d}.{e}.{f}");
    if normalization == segmentation {
        normalization
    } else {
        format!("{normalization}+{segmentation}")
    }
}

/// Las filas de una versión, cada tabla en su orden canónico.
pub(super) struct Record {
    pub(super) scheme: String,
    pub(super) unicode: String,
    pub(super) codec: i64,
    pub(super) program: String,
    pub(super) partitions: u32,
    /// Documentos, las cinco sumas de observaciones y los cuatro orígenes, en el
    /// orden de las columnas.
    pub(super) counters: [u64; 10],
    pub(super) rules: Vec<(String, i64)>,
    /// Clase y grafemas intermedios.
    pub(super) families: Vec<(i64, u64)>,
    pub(super) encodings: Vec<(i64, u64)>,
    pub(super) invisible: Vec<(u32, u64)>,
    pub(super) manifest: Vec<([u8; 32], u64)>,
    pub(super) graphemes: Vec<String>,
    pub(super) parts: Vec<PartRecord>,
}

/// Una partición con documentos.
pub(super) struct PartRecord {
    pub(super) index: u32,
    pub(super) documents: u64,
    pub(super) unique_documents: u64,
    pub(super) graphemes: u64,
    /// Por familia: total de ventanas y entradas codificadas.
    pub(super) blocks: Vec<(u64, Vec<u8>)>,
}

impl Record {
    pub(super) fn of(profile: &CorpusProfile) -> Self {
        let configuration = profile.configuration();
        let seen = profile.observations();
        let origins = profile.origins();
        let families = &configuration.families;
        let part = |(index, part): (&u32, &Part)| {
            let blocks =
                families
                    .iter()
                    .zip(part.tally.tables())
                    .map(|(family, (windows, entries))| {
                        (windows, codec::encode(&entries, family.pattern_length()))
                    });
            PartRecord {
                index: *index,
                documents: part.documents,
                unique_documents: part.unique_documents,
                graphemes: part.tally.graphemes(),
                blocks: blocks.collect(),
            }
        };
        Self {
            scheme: SCHEME.into(),
            unicode: unicode(),
            codec: CODEC,
            program: PROGRAM.into(),
            partitions: profile.partition_count().get(),
            counters: [
                profile.documents(),
                seen.byte_order_marks,
                seen.line_endings_changed,
                seen.composition_changed,
                seen.repaired_documents,
                seen.replacements,
                origins.files,
                origins.lines,
                origins.texts,
                origins.empty_lines,
            ],
            rules: configuration
                .processing
                .rules()
                .map(|(grapheme, action)| (grapheme.into(), action_code(action)))
                .collect(),
            families: families.iter().map(|f| family_code(*f)).collect(),
            encodings: seen
                .encodings
                .iter()
                .map(|(encoding, documents)| (encoding_code(*encoding), *documents))
                .collect(),
            invisible: seen
                .invisible
                .iter()
                .map(|(character, count)| (u32::from(*character), *count))
                .collect(),
            manifest: profile
                .manifest()
                .iter()
                .map(|(fingerprint, copies)| (*fingerprint.as_bytes(), *copies))
                .collect(),
            graphemes: profile.dictionary().names().map(str::to_owned).collect(),
            parts: profile.parts().iter().map(part).collect(),
        }
    }

    /// SHA-256 de todo lo anterior en la forma canónica de `docs/U4.md`: cada
    /// número como `u64` big-endian, cada texto o bloque precedido de su
    /// longitud y cada tabla precedida de su número de filas. No incluye el
    /// nombre del corpus ni el número de versión.
    pub(super) fn digest(&self) -> [u8; 32] {
        let mut out = Canonical(Sha256::new());
        out.text(CANONICAL_FORM);
        out.text(&self.scheme);
        out.text(&self.unicode);
        out.number(self.codec as u64);
        out.text(&self.program);
        out.number(self.partitions.into());
        for counter in self.counters {
            out.number(counter);
        }
        out.number(self.rules.len() as u64);
        for (grapheme, action) in &self.rules {
            out.text(grapheme);
            out.number(*action as u64);
        }
        for pairs in [&self.families, &self.encodings] {
            out.number(pairs.len() as u64);
            for (code, value) in pairs {
                out.number(*code as u64);
                out.number(*value);
            }
        }
        out.number(self.invisible.len() as u64);
        for (character, count) in &self.invisible {
            out.number((*character).into());
            out.number(*count);
        }
        out.number(self.manifest.len() as u64);
        for (fingerprint, copies) in &self.manifest {
            out.0.update(fingerprint);
            out.number(*copies);
        }
        out.number(self.graphemes.len() as u64);
        for grapheme in &self.graphemes {
            out.text(grapheme);
        }
        out.number(self.parts.len() as u64);
        for part in &self.parts {
            out.number(part.index.into());
            out.number(part.documents);
            out.number(part.unique_documents);
            out.number(part.graphemes);
            for (windows, entries) in &part.blocks {
                out.number(*windows);
                out.bytes(entries);
            }
        }
        out.0.finalize().into()
    }

    pub(super) fn profile(self) -> Result<CorpusProfile, StoreError> {
        let [documents, byte_order_marks, line_endings_changed, composition_changed, repaired_documents, replacements, files, lines, texts, empty_lines] =
            self.counters;

        let mut rules = Vec::new();
        for (grapheme, code) in &self.rules {
            rules.push((grapheme.as_str(), action(*code)?));
        }
        let processing = Profile::new(rules).map_err(|error| corrupt(error.to_string()))?;
        let mut families = Vec::new();
        for (kind, between) in self.families {
            families.push(family(kind, between)?);
        }

        let mut encodings = BTreeMap::new();
        for (code, count) in self.encodings {
            encodings.insert(encoding(code)?, count);
        }
        let mut invisible = BTreeMap::new();
        for (code, count) in self.invisible {
            let character = char::from_u32(code).ok_or_else(|| corrupt("carácter inexistente"))?;
            invisible.insert(character, count);
        }

        let graphemes = self.graphemes.len() as u64;
        let mut parts = BTreeMap::new();
        for record in self.parts {
            let mut tables = Vec::new();
            for (family, (windows, bytes)) in families.iter().zip(record.blocks) {
                let entries = codec::decode(&bytes, family.pattern_length(), graphemes);
                tables.push((windows, entries.map_err(corrupt)?));
            }
            let part = Part {
                documents: record.documents,
                unique_documents: record.unique_documents,
                tally: Tally::restore(record.graphemes, tables),
            };
            parts.insert(record.index, part);
        }

        let manifest = self.manifest.into_iter();
        let stored = Stored {
            configuration: Configuration {
                processing,
                families,
            },
            partition_count: PartitionCount::new(self.partitions)
                .ok_or_else(|| corrupt("número de particiones fuera de rango"))?,
            dictionary: Dictionary::restore(self.graphemes),
            parts,
            documents,
            manifest: manifest
                .map(|(bytes, copies)| (Fingerprint::from_bytes(bytes), copies))
                .collect(),
            observations: Observations {
                encodings,
                byte_order_marks,
                line_endings_changed,
                composition_changed,
                repaired_documents,
                replacements,
                invisible,
            },
            origins: Origins {
                files,
                lines,
                texts,
                empty_lines,
            },
        };
        CorpusProfile::restore(stored).map_err(corrupt)
    }
}

/// Escritor de la forma canónica.
struct Canonical(Sha256);

impl Canonical {
    fn number(&mut self, value: u64) {
        self.0.update(value.to_be_bytes());
    }

    fn bytes(&mut self, bytes: &[u8]) {
        self.number(bytes.len() as u64);
        self.0.update(bytes);
    }

    fn text(&mut self, text: &str) {
        self.bytes(text.as_bytes());
    }
}

fn action_code(action: Action) -> i64 {
    match action {
        Action::Preserve => 0,
        Action::Remove => 1,
        Action::Boundary => 2,
    }
}

fn action(code: i64) -> Result<Action, StoreError> {
    match code {
        0 => Ok(Action::Preserve),
        1 => Ok(Action::Remove),
        2 => Ok(Action::Boundary),
        _ => Err(corrupt("acción desconocida")),
    }
}

fn encoding_code(encoding: Encoding) -> i64 {
    match encoding {
        Encoding::Utf8 => 0,
        Encoding::Utf16Le => 1,
        Encoding::Utf16Be => 2,
        Encoding::Windows1252 => 3,
    }
}

fn encoding(code: i64) -> Result<Encoding, StoreError> {
    match code {
        0 => Ok(Encoding::Utf8),
        1 => Ok(Encoding::Utf16Le),
        2 => Ok(Encoding::Utf16Be),
        3 => Ok(Encoding::Windows1252),
        _ => Err(corrupt("codificación desconocida")),
    }
}

fn family_code(family: Family) -> (i64, u64) {
    match family {
        Family::Unigrams => (0, 0),
        Family::Bigrams => (1, 0),
        Family::Trigrams => (2, 0),
        Family::Skipgrams(between) => (3, between.get() as u64),
    }
}

fn family(kind: i64, between: u64) -> Result<Family, StoreError> {
    let skip = || {
        let between = usize::try_from(between).ok()?;
        NonZeroUsize::new(between).map(Family::Skipgrams)
    };
    match (kind, between) {
        (0, 0) => Ok(Family::Unigrams),
        (1, 0) => Ok(Family::Bigrams),
        (2, 0) => Ok(Family::Trigrams),
        (3, _) => skip().ok_or_else(|| corrupt("separación de skipgram no válida")),
        _ => Err(corrupt("familia desconocida")),
    }
}
