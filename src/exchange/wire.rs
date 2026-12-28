//! La forma del JSON: sus campos, en el orden en que se escriben.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::{self, BufReader, Read, Write};
use std::marker::PhantomData;

use serde::de::{self, Deserializer};
use serde::ser::{SerializeSeq, Serializer};
use serde::{Deserialize, Serialize};

use super::{Composed, Document, ExchangeError, Exchanged, Outside, ReadLimits, Reason};
use crate::composite::{Component, Composite, Processing, Reference};
use crate::corpus::{Action, Profile};
use crate::external::{ExternalProfile, Percent, Table, TableBuilder, TableError, Values};
use crate::identity::{Fingerprint, SCHEME};
use crate::import::Encoding;
use crate::profile::{
    Configuration, CorpusProfile, Observations as Observed, Origins, Part, PartitionCount, Stored,
};
use crate::statistics::{Dictionary, Family, Key, Pattern, Tally};
use crate::store::{composite_digest, content_digest, external_digest, unicode, valid_name};

const FORMAT: &str = "ZKA-EXCHANGE";
const VERSION: u32 = 1;

/// `C` son los corpus y `E` la estadística externa.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File<C, E> {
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
    #[serde(deserialize_with = "optional_object")]
    composite: Option<Composition>,
    #[serde(
        deserialize_with = "optional_object",
        bound(deserialize = "E: Deserialize<'de>")
    )]
    external: Option<E>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Composition {
    name: String,
    version: u32,
    mode: String,
    rules_may_differ: bool,
    #[serde(deserialize_with = "objects")]
    components: Vec<Weighted>,
    sha256: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Weighted {
    corpus: String,
    version: u32,
    #[serde(deserialize_with = "Option::deserialize")]
    weight: Option<String>,
}

/// `T` son las tablas.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct External<T> {
    name: String,
    version: u32,
    #[serde(deserialize_with = "Option::deserialize")]
    source: Option<String>,
    tables: T,
    sha256: String,
}

/// `R` son las filas.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Frequencies<R> {
    family: String,
    values: String,
    #[serde(deserialize_with = "Option::deserialize")]
    total: Option<String>,
    complete: bool,
    patterns: R,
}

const COUNTS: &str = "counts";
const PERCENTAGES: &str = "percentages";

const MIX: &str = "mix";
const SUM: &str = "sum";

/// `F` son las huellas y `P` las particiones, que al escribir se producen según
/// se escriben.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Corpus<F, P> {
    name: String,
    version: u32,
    program: String,
    partition_count: u32,
    #[serde(deserialize_with = "counted")]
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
    #[serde(deserialize_with = "counted")]
    graphemes: Vec<String>,
    partitions: P,
    #[serde(deserialize_with = "counted")]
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
    #[serde(deserialize_with = "counted")]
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
    /// Patrones y grafemas que aún admite la lectura en curso, y su límite.
    static ROOM: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
    /// El motivo propio con que se rechazó la forma del JSON.
    static OWN: Cell<Option<Reason>> = const { Cell::new(None) };
}

fn why(es: &'static str, en: &'static str) -> Reason {
    Reason::Fixed { es, en }
}

/// Un rechazo del propio formato mientras serde lee: la línea y la columna las
/// pone serde, y el motivo se recoge aparte.
fn own_error<E: de::Error>(reason: Reason) -> E {
    OWN.set(Some(reason));
    E::custom("refused")
}

/// Cuenta un patrón o un grafema antes de guardarlo.
fn take_room<E: de::Error>() -> Result<(), E> {
    let (room, max_patterns) = ROOM.get();
    let Some(room) = room.checked_sub(1) else {
        return Err(refuse(ExchangeError::TooManyPatterns { max_patterns }));
    };
    ROOM.set((room, max_patterns));
    Ok(())
}

/// Una fuente que no da más de `max_bytes`.
struct Bounded<R> {
    source: R,
    read: u64,
    max_bytes: u64,
}

impl<R: Read> Read for Bounded<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let found = self.source.read(buffer)?;
        self.read = self.read.saturating_add(found as u64);
        if self.read > self.max_bytes {
            let max_bytes = self.max_bytes;
            REFUSAL.set(Some(ExchangeError::TooLarge { max_bytes }));
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(found)
    }
}

/// Una lista cuyos elementos se cuentan según se leen.
struct Counted<T>(Vec<T>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Counted<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(ReadCounted(PhantomData))
    }
}

struct ReadCounted<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> de::Visitor<'de> for ReadCounted<T> {
    type Value = Counted<T>;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a list")
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Counted<T>, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            take_room()?;
            items.push(item);
        }
        Ok(Counted(items))
    }
}

fn counted<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Counted::deserialize(deserializer).map(|found| found.0)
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
        f.write_str("an object")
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
    let found: Vec<Object<T>> = counted(deserializer)?;
    Ok(found.into_iter().map(|found| found.0).collect())
}

/// Un objeto o `null`, que no puede faltar.
fn optional_object<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let found = Option::<Object<T>>::deserialize(deserializer)?;
    Ok(found.map(|found| found.0))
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
        f.write_str("a decimal integer in a string")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Count, E> {
        canonical(text)
            .map(Count)
            .ok_or_else(|| own_error(why("número no canónico", "number not in canonical form")))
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
        f.write_str("a list of patterns")
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Patterns, A::Error> {
        let mut patterns = Patterns {
            length: 0,
            entries: Vec::new(),
        };
        while let Some(ReadEntry { key, length, count }) = seq.next_element()? {
            take_room()?;
            // Cero si no todos tienen la misma: ninguna familia la admite.
            let mixed = !patterns.entries.is_empty() && patterns.length != length;
            patterns.length = if mixed { 0 } else { length };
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
        f.write_str("an identifier or a count")
    }

    fn visit_u64<E: de::Error>(self, id: u64) -> Result<Item, E> {
        let id = u32::try_from(id)
            .map_err(|_| own_error(why("identificador fuera", "identifier out of range")))?;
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
        f.write_str("identifiers and a count")
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<ReadEntry, A::Error> {
        let wrong = || {
            own_error(why(
                "un patrón son de 1 a 3 identificadores y un conteo",
                "a pattern is 1 to 3 identifiers and a count",
            ))
        };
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
        composite: document
            .composite
            .as_ref()
            .map(|composed| composition(composed, &document.corpora)),
        external: document.external.as_ref().map(external),
    };
    let mut out = io::BufWriter::new(out);
    serde_json::to_writer(&mut out, &file)?;
    out.flush()
}

/// Las filas de una tabla, según se escriben.
struct Rows<'a>(&'a Table);

impl Serialize for Rows<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let table = self.0;
        serializer.collect_seq(table.rows().iter().map(|(pattern, &value)| {
            let value = match table.values() {
                Values::Counts { .. } => value.to_string(),
                Values::Percentages => Table::percent_of(value).to_string(),
            };
            (pattern, value)
        }))
    }
}

type WrittenTables<'a> = Vec<Frequencies<Rows<'a>>>;

fn external(outside: &Outside) -> External<WrittenTables<'_>> {
    let table = |table| {
        let table: &Table = table;
        let (values, total) = match table.values() {
            Values::Counts { total } => (COUNTS, total),
            Values::Percentages => (PERCENTAGES, None),
        };
        Frequencies {
            family: family(table.family()),
            values: values.into(),
            total: total.map(|total| total.to_string()),
            complete: table.complete(),
            patterns: Rows(table),
        }
    };
    External {
        name: outside.name.clone(),
        version: outside.version,
        source: outside.profile.source().map(str::to_owned),
        tables: outside.profile.tables().iter().map(table).collect(),
        sha256: hex(&external_digest(&outside.profile)),
    }
}

/// El resumen de un compuesto sobre los de los corpus que lleva el archivo,
/// que van en el orden de sus componentes.
fn composite_sha256(
    mixed: bool,
    differs: bool,
    components: &[(Reference, Option<f64>)],
    corpora: &[Exchanged],
) -> String {
    let weighted = components.iter().zip(corpora);
    let weighted = weighted.map(|((_, weight), corpus)| {
        let digest = content_digest(&corpus.component.profile, &corpus.program);
        (digest, weight.map(f64::to_bits))
    });
    hex(&composite_digest(mixed, differs, weighted.collect()))
}

fn composition(composed: &Composed, corpora: &[Exchanged]) -> Composition {
    let component = |(reference, weight): &(Reference, Option<f64>)| Weighted {
        corpus: reference.corpus.clone(),
        version: reference.version,
        // La forma más corta que devuelve los mismos 64 bits.
        weight: weight.map(|weight| weight.to_string()),
    };
    Composition {
        name: composed.name.clone(),
        version: composed.version,
        mode: if composed.mixed { MIX } else { SUM }.into(),
        rules_may_differ: composed.differs,
        components: composed.components.iter().map(component).collect(),
        sha256: composite_sha256(
            composed.mixed,
            composed.differs,
            &composed.components,
            corpora,
        ),
    }
}

fn corpus(exchanged: &Exchanged) -> Corpus<Prints<'_>, Partitions<'_>> {
    let Exchanged {
        component,
        program,
        fingerprints,
    } = exchanged;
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
        fingerprints: profile
            .manifest()
            .filter(|_| *fingerprints)
            .map(|_| Prints(profile)),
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

type ReadCorpus = Corpus<Counted<Object<Print>>, Counted<Object<Partition>>>;
type ReadExternal = External<Counted<Object<Frequencies<ReadRows>>>>;
type ReadFile = Object<File<Counted<Object<ReadCorpus>>, ReadExternal>>;

/// Las filas leídas de una tabla: patrón y valor.
struct ReadRows(Vec<(Pattern, String)>);

impl<'de> Deserialize<'de> for ReadRows {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(ReadEveryRow)
    }
}

struct ReadEveryRow;

impl<'de> de::Visitor<'de> for ReadEveryRow {
    type Value = ReadRows;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a list of patterns and values")
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<ReadRows, A::Error> {
        let mut rows = Vec::new();
        while let Some((ShortPattern(pattern), value)) = seq.next_element()? {
            take_room()?;
            rows.push((pattern, value));
        }
        Ok(ReadRows(rows))
    }
}

/// Un patrón de como mucho tres grafemas, sin guardar más.
struct ShortPattern(Pattern);

impl<'de> Deserialize<'de> for ShortPattern {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(ReadShortPattern)
    }
}

struct ReadShortPattern;

impl<'de> de::Visitor<'de> for ReadShortPattern {
    type Value = ShortPattern;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a pattern of at most three graphemes")
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<ShortPattern, A::Error> {
        let mut pattern = Vec::new();
        while let Some(grapheme) = seq.next_element()? {
            if pattern.len() == 3 {
                return Err(own_error(why(
                    "un patrón tiene como mucho tres grafemas",
                    "a pattern has at most three graphemes",
                )));
            }
            pattern.push(grapheme);
        }
        Ok(ShortPattern(pattern))
    }
}

pub(super) fn read(source: impl Read, limits: &ReadLimits) -> Result<Document, ExchangeError> {
    REFUSAL.set(None);
    OWN.set(None);
    ROOM.set((limits.max_patterns, limits.max_patterns));
    let source = Bounded {
        source,
        read: 0,
        max_bytes: limits.max_bytes,
    };
    let file: ReadFile = serde_json::from_reader(BufReader::new(source))
        .map_err(|error| REFUSAL.take().unwrap_or_else(|| syntax(error)))?;
    let file = file.0;
    if file.external.is_some() && (file.composite.is_some() || !file.corpora.0.is_empty()) {
        return Err(invalid(
            "external",
            why(
                "con estadística externa no van corpus ni compuesto",
                "with external statistics there is no corpus or composite",
            ),
        ));
    }
    if file.external.is_none() && file.composite.is_none() && file.corpora.0.len() != 1 {
        return Err(invalid(
            "corpora",
            why(
                "sin compuesto va exactamente un corpus",
                "without a composite there is exactly one corpus",
            ),
        ));
    }
    let corpora = file.corpora.0.into_iter().enumerate();
    let corpora = corpora.map(|(at, corpus)| restore(corpus.0, &format!("corpora[{at}]")));
    let corpora: Vec<Exchanged> = corpora.collect::<Result<_, _>>()?;
    let references = corpora.iter().map(|corpus| &corpus.component.reference);
    ordered(references, "corpora")?;
    let composite = file.composite;
    let composite = composite.map(|found| restore_composite(found, &corpora));
    Ok(Document {
        composite: composite.transpose()?,
        external: file.external.map(restore_external).transpose()?,
        corpora,
    })
}

/// La estadística externa que describe el JSON, si todo lo que dice se sostiene.
fn restore_external(found: ReadExternal) -> Result<Outside, ExchangeError> {
    let wrong = |reason| invalid("external", reason);
    if valid_name(&found.name).ok().as_ref() != Some(&found.name) {
        return Err(wrong(why("nombre no válido", "invalid name")));
    }
    if found.version == 0 {
        return Err(wrong(why(
            "la versión 0 no existe",
            "there is no version 0",
        )));
    }
    if found.source.as_deref() == Some("") {
        return Err(wrong(why(
            "la procedencia está vacía",
            "the source is empty",
        )));
    }
    let tables = found.tables.0.into_iter().enumerate();
    let tables =
        tables.map(|(at, table)| restore_table(table.0, &format!("external.tables[{at}]")));
    let tables: Vec<Table> = tables.collect::<Result<_, _>>()?;
    ordered(tables.iter().map(Table::family), "external.tables")?;
    let profile =
        ExternalProfile::new(found.source, tables).map_err(|error| wrong(Reason::Table(error)))?;
    if hex(&external_digest(&profile)) != found.sha256 {
        return Err(wrong(why(
            "el contenido no coincide con su resumen",
            "the content does not match its digest",
        )));
    }
    Ok(Outside {
        name: found.name,
        version: found.version,
        profile,
    })
}

fn restore_table(found: Frequencies<ReadRows>, place: &str) -> Result<Table, ExchangeError> {
    let wrong = |reason| invalid(place, reason);
    let table = |error: TableError| wrong(Reason::Table(error));
    let family = parse_family(&found.family)
        .ok_or_else(|| wrong(why("familia no válida", "invalid family")))?;
    let count = |text: &str| {
        canonical::<u64>(text)
            .ok_or_else(|| wrong(why("número no canónico", "number not in canonical form")))
    };
    let total = found.total.as_deref().map(count).transpose()?;
    let values = match found.values.as_str() {
        COUNTS => Values::Counts { total },
        PERCENTAGES if total.is_none() => Values::Percentages,
        PERCENTAGES => {
            return Err(wrong(why(
                "una tabla de porcentajes no lleva total",
                "a percentage table has no total",
            )))
        }
        _ => return Err(wrong(why("clase de valores desconocida", "unknown values"))),
    };
    let ReadRows(rows) = found.patterns;
    ordered(rows.iter().map(|(pattern, _)| pattern), place)?;
    let mut builder = TableBuilder::new(family, values);
    for (pattern, value) in rows {
        match values {
            Values::Counts { .. } => builder.count(pattern, count(&value)?),
            Values::Percentages => {
                let percent = canonical::<Percent>(&value).ok_or_else(|| {
                    wrong(why(
                        "porcentaje no canónico",
                        "percentage not in canonical form",
                    ))
                })?;
                builder.percent(pattern, percent)
            }
        }
        .map_err(table)?;
    }
    builder.finish(found.complete).map_err(table)
}

/// El compuesto que describe el JSON, si se puede formar con esos corpus.
fn restore_composite(found: Composition, corpora: &[Exchanged]) -> Result<Composed, ExchangeError> {
    let wrong = |reason| invalid("composite", reason);
    if valid_name(&found.name).ok().as_ref() != Some(&found.name) {
        return Err(wrong(why("nombre no válido", "invalid name")));
    }
    if found.version == 0 {
        return Err(wrong(why(
            "la versión 0 no existe",
            "there is no version 0",
        )));
    }
    let mixed = match found.mode.as_str() {
        MIX => true,
        SUM => false,
        _ => return Err(wrong(why("modo desconocido", "unknown mode"))),
    };
    let mut components = Vec::new();
    for component in found.components {
        let weight =
            match component.weight {
                None => None,
                Some(text) => Some(canonical(&text).ok_or_else(|| {
                    wrong(why("peso no canónico", "weight not in canonical form"))
                })?),
            };
        if weight.is_some() != mixed {
            return Err(wrong(why(
                "el peso no corresponde al modo",
                "the weight does not match the mode",
            )));
        }
        let reference = Reference {
            corpus: component.corpus,
            version: component.version,
        };
        components.push((reference, weight));
    }
    ordered(
        components.iter().map(|(reference, _)| reference),
        "composite",
    )?;
    let used = components.iter().map(|(reference, _)| reference);
    if !used.eq(corpora.iter().map(|corpus| &corpus.component.reference)) {
        return Err(wrong(why(
            "los componentes no son los corpus del archivo",
            "the components are not the corpora in the file",
        )));
    }
    // Componerlos es la única forma de saber que se puede.
    let profiles = corpora.iter().map(|corpus| corpus.component.clone());
    let composite = if mixed {
        let weights = components.iter().filter_map(|(_, weight)| *weight);
        let processing = if found.rules_may_differ {
            Processing::MayDiffer
        } else {
            Processing::MustMatch
        };
        Composite::mix(profiles.zip(weights).collect(), processing)
    } else {
        Composite::sum(profiles.collect())
    };
    let composite = composite.map_err(|error| wrong(Reason::Composite(error)))?;
    if composite.differs() != found.rules_may_differ {
        return Err(wrong(why(
            "las reglas de los corpus no son las declaradas",
            "the rules of the corpora are not the declared ones",
        )));
    }
    if composite_sha256(mixed, found.rules_may_differ, &components, corpora) != found.sha256 {
        return Err(wrong(why(
            "el contenido no coincide con su resumen",
            "the content does not match its digest",
        )));
    }
    Ok(Composed {
        name: found.name,
        version: found.version,
        mixed,
        differs: found.rules_may_differ,
        components,
    })
}

fn syntax(error: serde_json::Error) -> ExchangeError {
    if error.is_io() {
        return ExchangeError::Io(error.into());
    }
    ExchangeError::Syntax {
        line: error.line(),
        column: error.column(),
        reason: OWN
            .take()
            .unwrap_or_else(|| Reason::Json(error.to_string())),
    }
}

fn invalid(place: &str, reason: Reason) -> ExchangeError {
    ExchangeError::Invalid {
        place: place.into(),
        reason,
    }
}

/// El corpus que describe el JSON, si todo lo que dice se sostiene.
fn restore(corpus: ReadCorpus, place: &str) -> Result<Exchanged, ExchangeError> {
    let wrong = |reason| invalid(place, reason);
    if valid_name(&corpus.name).ok().as_ref() != Some(&corpus.name) {
        return Err(wrong(why("nombre no válido", "invalid name")));
    }
    if corpus.version == 0 {
        return Err(wrong(why(
            "la versión 0 no existe",
            "there is no version 0",
        )));
    }
    let processing = restore_rules(&corpus.rules, place)?;
    let families = corpus.families.iter();
    let families: Vec<Family> = families
        .map(|name| {
            parse_family(name).ok_or_else(|| wrong(why("familia no válida", "invalid family")))
        })
        .collect::<Result<_, _>>()?;
    ordered(families.iter(), &format!("{place}.families"))?;
    let listed = corpus.fingerprints.is_some();
    let parts = restore_parts(
        corpus.partitions.0,
        &families,
        corpus.graphemes.len(),
        place,
    )?;
    let manifest = match corpus.fingerprints {
        None => BTreeMap::new(),
        Some(prints) => {
            if prints.0.is_empty() && corpus.documents.total.0 > 0 {
                return Err(wrong(why(
                    "la lista de huellas está vacía y hay documentos",
                    "the fingerprint list is empty and there are documents",
                )));
            }
            restore_manifest(prints.0, place)?
        }
    };
    let observations = restore_observations(corpus.observations, place)?;
    let documents = corpus.documents;
    let stored = Stored {
        configuration: Configuration {
            processing,
            families,
        },
        partition_count: PartitionCount::new(corpus.partition_count).ok_or_else(|| {
            wrong(why(
                "número de particiones fuera de rango",
                "number of partitions out of range",
            ))
        })?,
        dictionary: Dictionary::restore(corpus.graphemes).ok_or_else(|| {
            wrong(why(
                "el diccionario no está en orden",
                "the dictionary is not in order",
            ))
        })?,
        parts,
        documents: documents.total.0,
        manifest,
        observations,
        origins: Origins {
            files: documents.files.0,
            lines: documents.lines.0,
            texts: documents.texts.0,
            empty_lines: documents.empty_lines.0,
        },
    };
    let profile = CorpusProfile::restore(stored).map_err(|[es, en]| wrong(why(es, en)))?;
    if documents.unique.0 != profile.unique_documents() {
        return Err(wrong(why(
            "los documentos distintos no son los de las particiones",
            "the distinct documents are not those of the partitions",
        )));
    }
    check_totals(&profile, &corpus.totals, &corpus.empty_partitions, place)?;
    if hex(&content_digest(&profile, &corpus.program)) != corpus.sha256 {
        return Err(wrong(why(
            "el contenido no coincide con su resumen",
            "the content does not match its digest",
        )));
    }
    Ok(Exchanged {
        component: Component {
            reference: Reference {
                corpus: corpus.name,
                version: corpus.version,
            },
            profile,
        },
        program: corpus.program,
        fingerprints: listed,
    })
}

/// Lo que el archivo dice además y que se calcula del perfil.
fn check_totals(
    profile: &CorpusProfile,
    totals: &Totals,
    empty: &[(u32, u32)],
    place: &str,
) -> Result<(), ExchangeError> {
    let counts = profile.counts();
    let families = profile.configuration().families.iter();
    let windows = families.filter_map(|family| Some(counts.family(*family)?.windows()));
    let stated = totals.windows.iter().map(|count| count.0);
    if totals.graphemes.0 != counts.graphemes() || !stated.eq(windows) {
        return Err(invalid(
            &format!("{place}.totals"),
            why(
                "no son la suma de las particiones",
                "they are not the sum of the partitions",
            ),
        ));
    }
    let count = profile.partition_count().get();
    if empty != empty_partitions(count, profile.parts().keys().copied()) {
        return Err(invalid(
            &format!("{place}.empty_partitions"),
            why(
                "no son los tramos de índices sin documentos",
                "they are not the ranges of indexes without documents",
            ),
        ));
    }
    Ok(())
}

/// Cada uno mayor que el anterior: en orden y sin repetir.
fn increasing<T: PartialOrd>(found: impl Iterator<Item = T>) -> bool {
    let mut previous = None;
    found.into_iter().all(|item| {
        let follows = previous.as_ref().is_none_or(|previous| *previous < item);
        previous = Some(item);
        follows
    })
}

fn ordered<T: PartialOrd>(
    found: impl Iterator<Item = T>,
    place: &str,
) -> Result<(), ExchangeError> {
    increasing(found).then_some(()).ok_or_else(|| {
        invalid(
            place,
            why("fuera de orden o repetido", "out of order or repeated"),
        )
    })
}

fn restore_rules(rules: &[Rule], place: &str) -> Result<Profile, ExchangeError> {
    let mut found = Vec::new();
    for rule in rules {
        let action = [Action::Preserve, Action::Remove, Action::Boundary]
            .into_iter()
            .find(|action| action_name(*action) == rule.action)
            .ok_or_else(|| invalid(place, why("acción desconocida", "unknown action")))?;
        found.push((rule.grapheme.as_str(), action));
    }
    let processing = Profile::new(found.iter().copied())
        .map_err(|error| invalid(place, Reason::Rules(error)))?;
    if !processing.rules().eq(found) {
        return Err(invalid(
            place,
            why(
                "las reglas no están en orden y normalizadas",
                "the rules are not in order and normalized",
            ),
        ));
    }
    Ok(processing)
}

fn restore_parts(
    partitions: Vec<Object<Partition>>,
    families: &[Family],
    graphemes: usize,
    place: &str,
) -> Result<BTreeMap<u32, Part>, ExchangeError> {
    let indexes = partitions.iter().map(|partition| partition.0.index);
    ordered(indexes, &format!("{place}.partitions"))?;
    let mut parts = BTreeMap::new();
    for Object(partition) in partitions {
        let place = format!("{place}.partitions[{}]", partition.index);
        let wrong = |reason| invalid(&place, reason);
        if partition.families.len() != families.len() {
            return Err(wrong(why(
                "faltan o sobran bloques",
                "missing or extra blocks",
            )));
        }
        let mut tables = Vec::new();
        for (family, block) in families.iter().zip(partition.families) {
            let Patterns { length, entries } = block.patterns;
            if !entries.is_empty() && length != family.pattern_length() {
                return Err(wrong(why(
                    "un patrón no tiene los grafemas de su familia",
                    "a pattern does not have the graphemes of its family",
                )));
            }
            // Las posiciones que la familia no usa quedaron a cero.
            let mut ids = entries.iter().flat_map(|(key, _)| key);
            if ids.any(|id| *id as usize >= graphemes) {
                return Err(wrong(why(
                    "identificador fuera del diccionario",
                    "identifier outside the dictionary",
                )));
            }
            if entries.iter().any(|(_, count)| *count == 0) {
                return Err(wrong(why("conteo cero", "zero count")));
            }
            ordered(entries.iter().map(|(key, _)| *key), &place)?;
            tables.push((block.windows.0, entries));
        }
        let part = Part {
            documents: partition.documents.0,
            unique_documents: partition.unique.0,
            tally: Tally::restore(partition.graphemes.0, tables).ok_or_else(|| {
                wrong(why(
                    "un total no es la suma de sus conteos",
                    "a total is not the sum of its counts",
                ))
            })?,
        };
        parts.insert(partition.index, part);
    }
    Ok(parts)
}

fn restore_manifest(
    prints: Vec<Object<Print>>,
    place: &str,
) -> Result<BTreeMap<Fingerprint, u64>, ExchangeError> {
    let place = format!("{place}.fingerprints");
    let mut found = Vec::new();
    for Object(print) in prints {
        let fingerprint = parse_fingerprint(&print.sha256)
            .ok_or_else(|| invalid(&place, why("huella no válida", "invalid fingerprint")))?;
        found.push((fingerprint, print.copies.0));
    }
    ordered(found.iter().map(|(fingerprint, _)| *fingerprint), &place)?;
    Ok(found.into_iter().collect())
}

fn restore_observations(seen: Observations, place: &str) -> Result<Observed, ExchangeError> {
    let place = format!("{place}.observations");
    let mut encodings = Vec::new();
    for encoded in seen.encodings {
        let encoding = parse_encoding(&encoded.encoding)
            .ok_or_else(|| invalid(&place, why("codificación desconocida", "unknown encoding")))?;
        encodings.push((encoding, encoded.documents.0));
    }
    ordered(encodings.iter().map(|(encoding, _)| *encoding), &place)?;
    let mut invisible = Vec::new();
    for found in seen.invisible {
        let character = parse_character(&found.character)
            .filter(|c| character_name(*c) == found.character)
            .ok_or_else(|| invalid(&place, why("carácter no válido", "invalid character")))?;
        invisible.push((character, found.occurrences.0));
    }
    ordered(invisible.iter().map(|(character, _)| *character), &place)?;
    Ok(Observed {
        encodings: encodings.into_iter().collect(),
        byte_order_marks: seen.byte_order_marks.0,
        line_endings_changed: seen.line_endings_changed.0,
        composition_changed: seen.composition_changed.0,
        repaired_documents: seen.repaired_documents.0,
        replacements: seen.replacements.0,
        invisible: invisible.into_iter().collect(),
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
