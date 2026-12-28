//! La forma del JSON: sus campos, en el orden en que se escriben.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::{self, BufReader, Read, Write};
use std::marker::PhantomData;

use serde::de::{self, Deserializer};
use serde::ser::{SerializeSeq, Serializer};
use serde::{Deserialize, Serialize};

use super::{Document, ExchangeError, Exchanged, ReadLimits};
use crate::composite::{Component, Reference};
use crate::corpus::{Action, Profile};
use crate::identity::{Fingerprint, SCHEME};
use crate::import::Encoding;
use crate::profile::{
    Configuration, CorpusProfile, Observations as Observed, Origins, Part, PartitionCount, Stored,
};
use crate::statistics::{Dictionary, Family, Key, Tally};
use crate::store::{content_digest, unicode};

const FORMAT: &str = "ZKA-EXCHANGE";
const VERSION: u32 = 1;

/// `C` son los corpus.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File<C> {
    #[serde(deserialize_with = "own_format")]
    format: String,
    #[serde(deserialize_with = "own_version")]
    version: u32,
    program: String,
    #[serde(deserialize_with = "own_unicode")]
    unicode: String,
    #[serde(deserialize_with = "own_scheme")]
    fingerprint_scheme: String,
    corpora: C,
    #[serde(deserialize_with = "Option::deserialize")]
    composite: Option<()>,
}

/// `F` son las huellas y `P` las particiones, que al escribir se producen según
/// se escriben.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Corpus<F, P> {
    name: String,
    version: u32,
    program: String,
    partition_count: u32,
    families: Vec<String>,
    #[serde(deserialize_with = "objects")]
    rules: Vec<Rule>,
    #[serde(deserialize_with = "object")]
    documents: Documents,
    #[serde(deserialize_with = "object")]
    observations: Observations,
    #[serde(
        deserialize_with = "Option::deserialize",
        bound(deserialize = "F: Deserialize<'de>")
    )]
    fingerprints: Option<F>,
    #[serde(deserialize_with = "object")]
    totals: Totals,
    graphemes: Vec<String>,
    partitions: P,
    empty_partitions: Vec<(u32, u32)>,
    sha256: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    grapheme: String,
    action: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Documents {
    total: Count,
    unique: Count,
    files: Count,
    lines: Count,
    texts: Count,
    empty_lines: Count,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Observations {
    #[serde(deserialize_with = "objects")]
    encodings: Vec<Encoded>,
    byte_order_marks: Count,
    line_endings_changed: Count,
    composition_changed: Count,
    repaired_documents: Count,
    replacements: Count,
    #[serde(deserialize_with = "objects")]
    invisible: Vec<Invisible>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Encoded {
    encoding: String,
    documents: Count,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Invisible {
    character: String,
    occurrences: Count,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Print {
    sha256: String,
    copies: Count,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Totals {
    graphemes: Count,
    windows: Vec<Count>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Partition {
    index: u32,
    documents: Count,
    unique: Count,
    graphemes: Count,
    #[serde(deserialize_with = "objects")]
    families: Vec<Block>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Block {
    windows: Count,
    patterns: Patterns,
}

thread_local! {
    /// Por qué se detuvo la lectura en curso, si no fue por la forma del JSON:
    /// serde solo deja pasar un texto.
    static REFUSAL: Cell<Option<ExchangeError>> = const { Cell::new(None) };
}

/// Detiene la lectura con ese motivo.
fn refuse<E: de::Error>(reason: ExchangeError) -> E {
    REFUSAL.set(Some(reason));
    E::custom("refused")
}

/// Un campo de cabecera que solo admite un valor. Se mira al leerlo: un archivo
/// de otra versión puede traer después campos que aquí no se conocen.
fn own<'de, D, T>(deserializer: D, field: &'static str, expected: T) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + PartialEq + std::fmt::Display,
{
    let found = T::deserialize(deserializer)?;
    if found != expected {
        let found = found.to_string();
        return Err(refuse(ExchangeError::Unsupported { field, found }));
    }
    Ok(found)
}

fn own_format<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    own(deserializer, "format", FORMAT.to_owned())
}

fn own_version<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    own(deserializer, "version", VERSION)
}

fn own_unicode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    own(deserializer, "unicode", unicode())
}

fn own_scheme<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    own(deserializer, "fingerprint_scheme", SCHEME.to_owned())
}

/// Un objeto escrito como objeto: serde admitiría también una lista con sus
/// valores en orden.
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(ReadObject(PhantomData))
    }
}

struct ReadObject<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> de::Visitor<'de> for ReadObject<T> {
    type Value = Object<T>;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("un objeto")
    }

    fn visit_map<A: de::MapAccess<'de>>(self, map: A) -> Result<Object<T>, A::Error> {
        T::deserialize(de::value::MapAccessDeserializer::new(map)).map(Object)
    }
}

fn object<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Object::deserialize(deserializer).map(|found| found.0)
}

fn objects<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let found = Vec::<Object<T>>::deserialize(deserializer)?;
    Ok(found.into_iter().map(|found| found.0).collect())
}

/// Un entero de 64 bits, que en el JSON es una cadena decimal.
#[derive(Clone, Copy)]
struct Count(u64);

impl Serialize for Count {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Count {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(ReadCount)
    }
}

struct ReadCount;

impl de::Visitor<'_> for ReadCount {
    type Value = Count;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("un entero decimal en una cadena")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Count, E> {
        canonical(text)
            .map(Count)
            .ok_or_else(|| E::custom("número no canónico"))
    }
}

/// El valor escrito exactamente como se escribiría.
fn canonical<T: std::str::FromStr + std::fmt::Display>(text: &str) -> Option<T> {
    let value: T = text.parse().ok()?;
    (value.to_string() == text).then_some(value)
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

impl<'de> Deserialize<'de> for Patterns {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(ReadPatterns)
    }
}

struct ReadPatterns;

impl<'de> de::Visitor<'de> for ReadPatterns {
    type Value = Patterns;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("una lista de patrones")
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Patterns, A::Error> {
        let mut patterns = Patterns {
            length: 0,
            entries: Vec::new(),
        };
        while let Some(ReadEntry { key, length, count }) = seq.next_element()? {
            patterns.length = length;
            patterns.entries.push((key, count));
        }
        Ok(patterns)
    }
}

/// Un patrón leído: de uno a tres identificadores y, al final, el conteo.
struct ReadEntry {
    key: Key,
    length: usize,
    count: u64,
}

impl<'de> Deserialize<'de> for ReadEntry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(ReadOneEntry)
    }
}

/// Un elemento de un patrón: un identificador o el conteo.
enum Item {
    Id(u32),
    Count(u64),
}

impl<'de> Deserialize<'de> for Item {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ReadItem)
    }
}

struct ReadItem;

impl de::Visitor<'_> for ReadItem {
    type Value = Item;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("un identificador o un conteo")
    }

    fn visit_u64<E: de::Error>(self, id: u64) -> Result<Item, E> {
        let id = u32::try_from(id).map_err(|_| E::custom("identificador fuera"))?;
        Ok(Item::Id(id))
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Item, E> {
        ReadCount.visit_str(text).map(|count| Item::Count(count.0))
    }
}

struct ReadOneEntry;

impl<'de> de::Visitor<'de> for ReadOneEntry {
    type Value = ReadEntry;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("identificadores y un conteo")
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<ReadEntry, A::Error> {
        let wrong = || de::Error::custom("un patrón son de 1 a 3 identificadores y un conteo");
        let (mut key, mut length) = ([0; 3], 0);
        loop {
            match seq.next_element::<Item>()?.ok_or_else(wrong)? {
                Item::Id(id) => {
                    *key.get_mut(length).ok_or_else(wrong)? = id;
                    length += 1;
                }
                Item::Count(count) => {
                    if length == 0 || seq.next_element::<de::IgnoredAny>()?.is_some() {
                        return Err(wrong());
                    }
                    return Ok(ReadEntry { key, length, count });
                }
            }
        }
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
                    character: character_name(*character),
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

type ReadCorpus = Corpus<Vec<Object<Print>>, Vec<Object<Partition>>>;
type ReadFile = Object<File<Vec<Object<ReadCorpus>>>>;

pub(super) fn read(source: impl Read, _limits: &ReadLimits) -> Result<Document, ExchangeError> {
    REFUSAL.set(None);
    let file: ReadFile = serde_json::from_reader(BufReader::new(source))
        .map_err(|error| REFUSAL.take().unwrap_or_else(|| syntax(error)))?;
    let corpora = file.0.corpora.into_iter().enumerate();
    let corpora = corpora.map(|(at, corpus)| restore(corpus.0, &format!("corpora[{at}]")));
    Ok(Document {
        corpora: corpora.collect::<Result<_, _>>()?,
    })
}

fn syntax(error: serde_json::Error) -> ExchangeError {
    if error.is_io() {
        return ExchangeError::Io(error.into());
    }
    ExchangeError::Syntax {
        line: error.line(),
        column: error.column(),
        reason: error.to_string(),
    }
}

fn invalid(place: &str, reason: impl Into<String>) -> ExchangeError {
    ExchangeError::Invalid {
        place: place.into(),
        reason: reason.into(),
    }
}

/// El corpus que describe el JSON.
fn restore(corpus: ReadCorpus, place: &str) -> Result<Exchanged, ExchangeError> {
    let mut rules = Vec::new();
    for rule in &corpus.rules {
        let action = [Action::Preserve, Action::Remove, Action::Boundary]
            .into_iter()
            .find(|action| action_name(*action) == rule.action)
            .ok_or_else(|| invalid(place, "acción desconocida"))?;
        rules.push((rule.grapheme.as_str(), action));
    }
    let processing = Profile::new(rules).map_err(|error| invalid(place, error.to_string()))?;
    let families = corpus.families.iter();
    let families: Vec<Family> = families
        .map(|name| parse_family(name).ok_or_else(|| invalid(place, "familia no válida")))
        .collect::<Result<_, _>>()?;
    let mut parts = BTreeMap::new();
    for Object(partition) in corpus.partitions {
        let tables = partition.families.into_iter();
        let tables = tables.map(|block| (block.windows.0, block.patterns.entries));
        let tally = Tally::restore(partition.graphemes.0, tables.collect())
            .ok_or_else(|| invalid(place, "un total no es la suma de sus conteos"))?;
        let part = Part {
            documents: partition.documents.0,
            unique_documents: partition.unique.0,
            tally,
        };
        parts.insert(partition.index, part);
    }
    let mut manifest = BTreeMap::new();
    for Object(print) in corpus.fingerprints.into_iter().flatten() {
        let fingerprint =
            parse_fingerprint(&print.sha256).ok_or_else(|| invalid(place, "huella no válida"))?;
        manifest.insert(fingerprint, print.copies.0);
    }
    let seen = corpus.observations;
    let mut encodings = BTreeMap::new();
    for encoded in seen.encodings {
        let encoding = parse_encoding(&encoded.encoding)
            .ok_or_else(|| invalid(place, "codificación desconocida"))?;
        encodings.insert(encoding, encoded.documents.0);
    }
    let mut invisible = BTreeMap::new();
    for found in seen.invisible {
        let character = parse_character(&found.character)
            .filter(|c| character_name(*c) == found.character)
            .ok_or_else(|| invalid(place, "carácter no válido"))?;
        invisible.insert(character, found.occurrences.0);
    }
    let documents = corpus.documents;
    let stored = Stored {
        configuration: Configuration {
            processing,
            families,
        },
        partition_count: PartitionCount::new(corpus.partition_count)
            .ok_or_else(|| invalid(place, "número de particiones fuera de rango"))?,
        dictionary: Dictionary::restore(corpus.graphemes)
            .ok_or_else(|| invalid(place, "el diccionario no está en orden"))?,
        parts,
        documents: documents.total.0,
        manifest,
        observations: Observed {
            encodings,
            byte_order_marks: seen.byte_order_marks.0,
            line_endings_changed: seen.line_endings_changed.0,
            composition_changed: seen.composition_changed.0,
            repaired_documents: seen.repaired_documents.0,
            replacements: seen.replacements.0,
            invisible,
        },
        origins: Origins {
            files: documents.files.0,
            lines: documents.lines.0,
            texts: documents.texts.0,
            empty_lines: documents.empty_lines.0,
        },
    };
    let profile = CorpusProfile::restore(stored).map_err(|reason| invalid(place, reason))?;
    Ok(Exchanged {
        component: Component {
            reference: Reference {
                corpus: corpus.name,
                version: corpus.version,
            },
            profile,
        },
        program: corpus.program,
    })
}

fn parse_family(name: &str) -> Option<Family> {
    let found = match name {
        "n1" => Some(Family::Unigrams),
        "n2" => Some(Family::Bigrams),
        "n3" => Some(Family::Trigrams),
        _ => {
            let between = name.strip_prefix('s')?.parse().ok()?;
            Some(Family::Skipgrams(between))
        }
    };
    found.filter(|found| family(*found) == name)
}

fn parse_encoding(name: &str) -> Option<Encoding> {
    let all = [
        Encoding::Utf8,
        Encoding::Utf16Le,
        Encoding::Utf16Be,
        Encoding::Windows1252,
    ];
    all.into_iter().find(|found| encoding_name(*found) == name)
}

fn character_name(character: char) -> String {
    format!("U+{:04X}", u32::from(character))
}

/// `U+` y el punto de código.
fn parse_character(text: &str) -> Option<char> {
    let code = u32::from_str_radix(text.strip_prefix("U+")?, 16).ok()?;
    char::from_u32(code)
}

/// 64 cifras hexadecimales.
fn parse_fingerprint(text: &str) -> Option<Fingerprint> {
    let mut bytes = [0; 32];
    if text.len() != 2 * bytes.len() {
        return None;
    }
    for (at, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(text.get(2 * at..2 * at + 2)?, 16).ok()?;
    }
    Some(Fingerprint::from_bytes(bytes)).filter(|found| found.to_string() == text)
}
