//! La forma del JSON: sus campos, en el orden en que se escriben.

use std::io::{self, Write};

use serde::ser::{SerializeSeq, Serializer};
use serde::Serialize;

use super::{Document, Exchanged};
use crate::corpus::Action;
use crate::identity::SCHEME;
use crate::import::Encoding;
use crate::profile::CorpusProfile;
use crate::statistics::{Family, Key};
use crate::store::{content_digest, unicode};

const FORMAT: &str = "ZKA-EXCHANGE";
const VERSION: u32 = 1;

/// `C` son los corpus.
#[derive(Serialize)]
struct File<C> {
    format: String,
    version: u32,
    program: String,
    unicode: String,
    fingerprint_scheme: String,
    corpora: C,
    composite: Option<()>,
}

/// `F` son las huellas y `P` las particiones, que al escribir se producen según
/// se escriben.
#[derive(Serialize)]
struct Corpus<F, P> {
    name: String,
    version: u32,
    program: String,
    partition_count: u32,
    families: Vec<String>,
    rules: Vec<Rule>,
    documents: Documents,
    observations: Observations,
    fingerprints: Option<F>,
    totals: Totals,
    graphemes: Vec<String>,
    partitions: P,
    empty_partitions: Vec<(u32, u32)>,
    sha256: String,
}

#[derive(Serialize)]
struct Rule {
    grapheme: String,
    action: String,
}

#[derive(Serialize)]
struct Documents {
    total: Count,
    unique: Count,
    files: Count,
    lines: Count,
    texts: Count,
    empty_lines: Count,
}

#[derive(Serialize)]
struct Observations {
    encodings: Vec<Encoded>,
    byte_order_marks: Count,
    line_endings_changed: Count,
    composition_changed: Count,
    repaired_documents: Count,
    replacements: Count,
    invisible: Vec<Invisible>,
}

#[derive(Serialize)]
struct Encoded {
    encoding: String,
    documents: Count,
}

#[derive(Serialize)]
struct Invisible {
    character: String,
    occurrences: Count,
}

#[derive(Serialize)]
struct Print {
    sha256: String,
    copies: Count,
}

#[derive(Serialize)]
struct Totals {
    graphemes: Count,
    windows: Vec<Count>,
}

#[derive(Serialize)]
struct Partition {
    index: u32,
    documents: Count,
    unique: Count,
    graphemes: Count,
    families: Vec<Block>,
}

#[derive(Serialize)]
struct Block {
    windows: Count,
    patterns: Patterns,
}

/// Un entero de 64 bits, que en el JSON es una cadena decimal.
#[derive(Clone, Copy)]
struct Count(u64);

impl Serialize for Count {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

/// Los patrones de un bloque: `length` identificadores y el conteo.
struct Patterns {
    length: usize,
    entries: Vec<(Key, u64)>,
}

impl Serialize for Patterns {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let length = self.length;
        serializer.collect_seq(self.entries.iter().map(|(key, count)| Entry {
            ids: &key[..length],
            count: Count(*count),
        }))
    }
}

struct Entry<'a> {
    ids: &'a [u32],
    count: Count,
}

impl Serialize for Entry<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.ids.len() + 1))?;
        for id in self.ids {
            seq.serialize_element(id)?;
        }
        seq.serialize_element(&self.count)?;
        seq.end()
    }
}

/// Las huellas de un perfil, según se escriben.
struct Prints<'a>(&'a CorpusProfile);

impl Serialize for Prints<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let manifest = self.0.manifest().into_iter().flatten();
        serializer.collect_seq(manifest.map(|(fingerprint, copies)| Print {
            sha256: fingerprint.to_string(),
            copies: Count(*copies),
        }))
    }
}

/// Las particiones de un perfil, según se escriben.
struct Partitions<'a>(&'a CorpusProfile);

impl Serialize for Partitions<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let families = &self.0.configuration().families;
        serializer.collect_seq(self.0.parts().iter().map(|(index, part)| {
            let block = |(family, (windows, entries)): (&Family, (u64, Vec<_>))| Block {
                windows: Count(windows),
                patterns: Patterns {
                    length: family.pattern_length(),
                    entries,
                },
            };
            Partition {
                index: *index,
                documents: Count(part.documents),
                unique: Count(part.unique_documents),
                graphemes: Count(part.tally.graphemes()),
                families: families
                    .iter()
                    .zip(part.tally.tables())
                    .map(block)
                    .collect(),
            }
        }))
    }
}

pub(super) fn write(document: &Document, out: impl Write) -> io::Result<()> {
    let file = File {
        format: FORMAT.into(),
        version: VERSION,
        program: env!("CARGO_PKG_VERSION").into(),
        unicode: unicode(),
        fingerprint_scheme: SCHEME.into(),
        corpora: document.corpora.iter().map(corpus).collect::<Vec<_>>(),
        composite: None,
    };
    let mut out = io::BufWriter::new(out);
    serde_json::to_writer(&mut out, &file)?;
    out.flush()
}

fn corpus(exchanged: &Exchanged) -> Corpus<Prints<'_>, Partitions<'_>> {
    let Exchanged { component, program } = exchanged;
    let profile = &component.profile;
    let configuration = profile.configuration();
    let origins = profile.origins();
    let seen = profile.observations();
    let counts = profile.counts();
    let rules = configuration.processing.rules();
    let windows = configuration.families.iter().filter_map(|family| {
        let counted = counts.family(*family)?;
        Some(Count(counted.windows()))
    });
    Corpus {
        name: component.reference.corpus.clone(),
        version: component.reference.version,
        program: program.clone(),
        partition_count: profile.partition_count().get(),
        families: configuration.families.iter().map(|f| family(*f)).collect(),
        rules: rules
            .map(|(grapheme, action)| Rule {
                grapheme: grapheme.into(),
                action: action_name(action).into(),
            })
            .collect(),
        documents: Documents {
            total: Count(profile.documents()),
            unique: Count(profile.unique_documents()),
            files: Count(origins.files),
            lines: Count(origins.lines),
            texts: Count(origins.texts),
            empty_lines: Count(origins.empty_lines),
        },
        observations: Observations {
            encodings: seen
                .encodings
                .iter()
                .map(|(encoding, documents)| Encoded {
                    encoding: encoding_name(*encoding).into(),
                    documents: Count(*documents),
                })
                .collect(),
            byte_order_marks: Count(seen.byte_order_marks),
            line_endings_changed: Count(seen.line_endings_changed),
            composition_changed: Count(seen.composition_changed),
            repaired_documents: Count(seen.repaired_documents),
            replacements: Count(seen.replacements),
            invisible: seen
                .invisible
                .iter()
                .map(|(character, occurrences)| Invisible {
                    character: format!("U+{:04X}", u32::from(*character)),
                    occurrences: Count(*occurrences),
                })
                .collect(),
        },
        fingerprints: profile.manifest().map(|_| Prints(profile)),
        totals: Totals {
            graphemes: Count(counts.graphemes()),
            windows: windows.collect(),
        },
        graphemes: profile.dictionary().names().map(str::to_owned).collect(),
        partitions: Partitions(profile),
        empty_partitions: empty_partitions(
            profile.partition_count().get(),
            profile.parts().keys().copied(),
        ),
        sha256: hex(&content_digest(profile, program)),
    }
}

/// Los tramos cerrados de los índices menores que `count` que no están en
/// `occupied`, que va en orden creciente y por debajo de `count`.
fn empty_partitions(count: u32, occupied: impl Iterator<Item = u32>) -> Vec<(u32, u32)> {
    let mut ranges = Vec::new();
    let mut next = 0;
    for index in occupied.chain([count]) {
        if next < index {
            ranges.push((next, index - 1));
        }
        next = index.saturating_add(1);
    }
    ranges
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn family(family: Family) -> String {
    match family {
        Family::Skipgrams(between) => format!("s{between}"),
        _ => format!("n{}", family.pattern_length()),
    }
}

fn action_name(action: Action) -> &'static str {
    match action {
        Action::Preserve => "preserve",
        Action::Remove => "remove",
        Action::Boundary => "boundary",
    }
}

fn encoding_name(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::Utf8 => "utf-8",
        Encoding::Utf16Le => "utf-16le",
        Encoding::Utf16Be => "utf-16be",
        Encoding::Windows1252 => "windows-1252",
    }
}
