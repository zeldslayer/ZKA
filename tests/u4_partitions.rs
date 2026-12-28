//! A3: particiones y pliegues (D-095, D-104, Q22). Valores de `docs/ENCARGO-U4A.md`.

use std::io;
use std::num::NonZeroUsize;

use zka_core::corpus::{Action, Profile};
use zka_core::import::{EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::profile::{
    supports_cross_validation, Configuration, CorpusProfile, PartitionCount, PartitionSummary,
    Source, Uncertainty,
};
use zka_core::statistics::{Counts, Family};

const OPTIONS: Options = Options {
    encoding: EncodingChoice::Automatic,
    invalid: InvalidPolicy::Reject,
    max_text_bytes: 1 << 24,
};
const LIMITS: Limits = Limits {
    max_grapheme_bytes: 1 << 16,
    max_entries: 1 << 20,
};

fn configuration() -> Configuration {
    Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams, Family::Bigrams],
    }
}

fn source<'a>(text: &'a str) -> Source<impl FnMut() -> io::Result<&'a [u8]>> {
    Source {
        open: move || Ok(text.as_bytes()),
        options: OPTIONS,
    }
}

fn build(texts: &[&str]) -> CorpusProfile {
    let sources = texts.iter().map(|text| source(text));
    CorpusProfile::build(configuration(), sources, &LIMITS).unwrap()
}

/// El corpus de la tabla del encargo.
fn table() -> CorpusProfile {
    build(&["banana", "ab", "ab", "cd"])
}

#[test]
fn a_partition_count_goes_from_one_to_65536() {
    assert_eq!(PartitionCount::default().get(), 256);
    assert_eq!(PartitionCount::new(0), None);
    assert_eq!(PartitionCount::new(65_537), None);
    for count in [1, 65_536] {
        assert_eq!(
            PartitionCount::new(count).map(PartitionCount::get),
            Some(count)
        );
    }
    assert_eq!(table().partition_count(), PartitionCount::default());
}

fn summary(
    documents: u64,
    unique_documents: u64,
    graphemes: u64,
    unigrams: u64,
    bigrams: u64,
) -> PartitionSummary {
    PartitionSummary {
        documents,
        unique_documents,
        graphemes,
        windows: [(Family::Unigrams, unigrams), (Family::Bigrams, bigrams)].into(),
    }
}

#[test]
fn each_document_falls_in_the_partition_of_its_fingerprint() {
    let profile = table();
    for index in 0..256 {
        let expected = match index {
            22 => summary(1, 1, 6, 6, 5),
            158 => summary(2, 1, 4, 4, 2),
            208 => summary(1, 1, 2, 2, 1),
            _ => summary(0, 0, 0, 0, 0),
        };
        assert_eq!(profile.partition(index), Some(expected), "{index}");
    }
    assert_eq!(profile.partition(256), None);
    let empty = build(&[""]);
    assert_eq!(empty.partition(214), Some(summary(1, 1, 0, 0, 0)));
}

fn patterns(counts: &Counts, family: Family) -> Vec<(String, u64)> {
    let patterns = counts.family(family).unwrap().patterns().iter();
    patterns.map(|(p, c)| (p.concat(), *c)).collect()
}

fn pairs(expected: &[(&str, u64)]) -> Vec<(String, u64)> {
    expected.iter().map(|(p, c)| ((*p).into(), *c)).collect()
}

/// T-095.1: la suma entera de los parciales es el agregado.
#[test]
fn the_partial_counts_add_up_to_the_aggregate() {
    let profile = table();
    let part = profile.partition_counts(158).unwrap();
    assert_eq!(part.graphemes(), 4);
    assert_eq!(patterns(&part, Family::Bigrams), pairs(&[("ab", 2)]));
    assert_eq!(profile.partition_counts(256), None);

    let parts: Vec<_> = (0..256)
        .map(|k| profile.partition_counts(k).unwrap())
        .collect();
    let total = profile.counts();
    assert_eq!(
        parts.iter().map(Counts::graphemes).sum::<u64>(),
        total.graphemes()
    );
    for family in [Family::Unigrams, Family::Bigrams] {
        let mut windows = 0;
        let mut summed = std::collections::BTreeMap::new();
        for part in &parts {
            let counted = part.family(family).unwrap();
            windows += counted.windows();
            for (pattern, count) in counted.patterns() {
                *summed.entry(pattern.clone()).or_insert(0) += count;
            }
        }
        let counted = total.family(family).unwrap();
        assert_eq!(windows, counted.windows());
        assert_eq!(&summed, counted.patterns());
    }
}

#[test]
fn folds_group_partitions_by_their_index_modulo_f() {
    let profile = table();
    let folds = profile.folds(10).unwrap();
    assert_eq!(folds.len(), 10);
    for (f, fold) in folds.iter().enumerate() {
        assert_eq!(fold.partitions, if f < 6 { 26 } else { 25 }, "{f}");
        let expected = match f {
            2 => summary(1, 1, 6, 6, 5),
            8 => summary(3, 2, 6, 6, 3),
            _ => summary(0, 0, 0, 0, 0),
        };
        assert_eq!(fold.summary, expected, "{f}");
    }
    assert_eq!(&folds[2].counts, build(&["banana"]).counts());
    let eight = &folds[8].counts;
    assert_eq!(
        patterns(eight, Family::Bigrams),
        pairs(&[("ab", 2), ("cd", 1)])
    );
    assert_eq!(eight.family(Family::Bigrams).unwrap().windows(), 3);
}

#[test]
fn a_single_fold_is_the_aggregate_and_f_is_bounded_by_k() {
    let profile = table();
    let folds = profile.folds(1).unwrap();
    assert_eq!(folds.len(), 1);
    assert_eq!(folds[0].partitions, 256);
    assert_eq!(folds[0].summary, summary(4, 3, 12, 12, 8));
    assert_eq!(&folds[0].counts, profile.counts());
    assert_eq!(profile.folds(0), None);
    assert_eq!(profile.folds(257), None);
    assert_eq!(profile.folds(256).unwrap().len(), 256);
}

#[test]
fn occupied_partitions_say_whether_uncertainty_can_be_estimated() {
    let profile = table();
    assert_eq!(profile.occupied_partitions(), 3);
    assert_eq!(profile.uncertainty(), Uncertainty::Exploratory);

    let five = build(&["ab"; 5]);
    assert_eq!(five.occupied_partitions(), 1);
    assert_eq!(five.uncertainty(), Uncertainty::Unavailable);
    let only = five.folds(1).unwrap().remove(0).summary;
    assert_eq!((only.documents, only.unique_documents), (5, 1));

    // Un documento sin grafemas no ocupa su particion.
    let empty = build(&[""]);
    assert_eq!(empty.occupied_partitions(), 0);
    assert_eq!(empty.uncertainty(), Uncertainty::Unavailable);
}

/// Exploratorio de 2 a 5 particiones ocupadas y disponible desde 6.
#[test]
fn uncertainty_is_available_from_six_occupied_partitions() {
    let texts = ["a", "b", "c", "d", "e", "f", "g", "h"];
    for taken in 0..=texts.len() {
        let profile = build(&texts[..taken]);
        let expected = match profile.occupied_partitions() {
            0 | 1 => Uncertainty::Unavailable,
            2..=5 => Uncertainty::Exploratory,
            _ => Uncertainty::Available,
        };
        assert_eq!(profile.uncertainty(), expected);
    }
    // Indices calculados aparte con SHA-256: ocho particiones distintas.
    assert_eq!(build(&texts).occupied_partitions(), 8);
}

#[test]
fn concentration_uses_the_processed_graphemes_of_each_partition() {
    // Tallas 6, 4 y 2: (12 x 12) / (36 + 16 + 4).
    assert_eq!(table().concentration(), Some(144.0 / 56.0));
    assert_eq!(build(&[""]).concentration(), None);
}

#[test]
fn cross_validation_needs_two_folds_with_graphemes() {
    let profile = table();
    assert!(supports_cross_validation(&profile.folds(10).unwrap()));
    assert!(!supports_cross_validation(&profile.folds(1).unwrap()));
    assert!(!supports_cross_validation(
        &build(&["ab"]).folds(10).unwrap()
    ));
    assert!(!supports_cross_validation(&[]));
}

fn extended_within(
    profile: &CorpusProfile,
    text: &str,
    max_entries: usize,
) -> Result<CorpusProfile, String> {
    let limits = Limits {
        max_entries,
        ..LIMITS
    };
    let extended = profile.extended([source(text)], &limits);
    extended.map_err(|error| format!("{}: {:?}", error.document, error.cause))
}

/// `max_entries`: patrones guardados en todas las particiones, patrones del
/// documento en curso y grafemas de su ventana.
#[test]
fn the_entry_limit_counts_each_partition_apart() {
    let original = build(&["ab"]);
    // Tres guardados; `ba` trae otros tres y dos grafemas, en otra particion.
    let found = extended_within(&original, "ba", 7);
    assert_eq!(found, Err("0: TooManyEntries { max_entries: 7 }".into()));
    let both = extended_within(&original, "ba", 8).unwrap();
    assert_eq!(both.occupied_partitions(), 2);
    // Ahora hay seis guardados, aunque solo cuatro patrones distintos.
    assert!(extended_within(&both, "", 6).is_ok());
    assert!(extended_within(&both, "", 5).is_err());
    // En la misma particion no se repiten.
    let twice = extended_within(&original, "ab", 8).unwrap();
    assert!(extended_within(&twice, "", 3).is_ok());
}

/// T-105.1 a T-105.3: la particion depende del texto base, no del procesamiento.
#[test]
fn the_partition_does_not_depend_on_processing_or_encoding_forms() {
    let occupied = |text: &str, comma: Action| {
        let configuration = Configuration {
            processing: Profile::new([(",", comma)]).unwrap(),
            ..configuration()
        };
        let profile = CorpusProfile::build(configuration, [source(text)], &LIMITS).unwrap();
        let found: Vec<_> = (0..256)
            .filter(|k| profile.partition(*k).unwrap().documents > 0)
            .collect();
        found
    };
    let expected = occupied("\u{e9},\n", Action::Preserve);
    assert_eq!(expected.len(), 1);
    assert_eq!(occupied("\u{e9},\n", Action::Remove), expected);
    assert_eq!(occupied("\u{e9},\r\n", Action::Preserve), expected);
    assert_eq!(occupied("e\u{301},\n", Action::Preserve), expected);
}

/// T-095.4 y T-104.3. Particiones de otra implementación de la huella (Python, hashlib):
/// uno 234, dos 163, tres 227, cuatro 116, cinco 117; con F=10, «tres» y «cinco» comparten el 7.
#[test]
fn five_documents_report_their_real_occupation_and_one_is_not_enough() {
    let five = build(&["uno", "dos", "tres", "cuatro", "cinco"]);
    let occupied: Vec<_> = (0..256)
        .filter(|k| five.partition(*k).unwrap().graphemes > 0)
        .collect();
    assert_eq!(occupied, [116, 117, 163, 227, 234]);
    assert_eq!(five.occupied_partitions(), 5);
    assert_eq!(five.uncertainty(), Uncertainty::Exploratory);
    let folds = five.folds(10).unwrap();
    let sizes: Vec<_> = folds.iter().map(|fold| fold.summary.graphemes).collect();
    assert_eq!(sizes, [0, 0, 0, 3, 3, 0, 6, 9, 0, 0]);
    assert!(supports_cross_validation(&folds));

    let one = build(&["uno"]);
    assert_eq!(one.occupied_partitions(), 1);
    assert_eq!(one.uncertainty(), Uncertainty::Unavailable);
    assert!(!supports_cross_validation(&one.folds(10).unwrap()));
}

/// T-095.1 y T-104.1 en todas las familias: lo que suman las particiones, y lo que suman los
/// pliegues, es el agregado. Las ventanas de «banana» y «abcab» salen de contarlas a mano.
#[test]
fn partitions_and_folds_add_up_to_the_aggregate_in_every_family() {
    let skip = |distance| Family::Skipgrams(NonZeroUsize::new(distance).unwrap());
    let families = [
        (Family::Unigrams, 13),
        (Family::Bigrams, 10),
        (Family::Trigrams, 7),
        (skip(1), 7),
        (skip(2), 5),
        (skip(3), 3),
    ];
    let configuration = Configuration {
        families: families.iter().map(|(family, _)| *family).collect(),
        ..configuration()
    };
    let sources = ["banana", "abcab", "cd"].map(source);
    let profile = CorpusProfile::build(configuration, sources, &LIMITS).unwrap();
    let partitions: Vec<_> = (0..256)
        .map(|k| profile.partition_counts(k).unwrap())
        .collect();
    let folds = |f| -> Vec<Counts> {
        let folds = profile.folds(f).unwrap().into_iter();
        folds.map(|fold| fold.counts).collect()
    };
    for parts in [partitions, folds(1), folds(3), folds(10), folds(256)] {
        for (family, windows) in families {
            let mut summed = std::collections::BTreeMap::new();
            let mut found = 0;
            for part in &parts {
                let counted = part.family(family).unwrap();
                found += counted.windows();
                for (pattern, count) in counted.patterns() {
                    *summed.entry(pattern.clone()).or_insert(0) += count;
                }
            }
            assert_eq!(found, windows, "{family:?}");
            let total = profile.counts().family(family).unwrap();
            assert_eq!((windows, &summed), (total.windows(), total.patterns()));
        }
    }
}
