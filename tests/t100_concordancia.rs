//! T-100.1: los conteos coinciden con los de Oxeylyzer 0.1.2.
//! Procedencia y perfil: `tests/data/concordancia/LEEME.md`.

use std::collections::BTreeMap;
use std::num::NonZeroUsize;

use zka_core::corpus::{process, Action, Document, Profile};
use zka_core::statistics::{count, Family};

const TEXT: &str = include_str!("data/concordancia/orgullo.txt");
const REFERENCE: &str = include_str!("data/concordancia/oxeylyzer.tsv");

#[test]
fn every_count_matches_oxeylyzer() {
    let skipgrams = |between| Family::Skipgrams(NonZeroUsize::new(between).unwrap());
    let families = [
        ("n1", Family::Unigrams, 668_220),
        ("n2", Family::Bigrams, 656_467),
        ("n3", Family::Trigrams, 644_715),
        ("s1", skipgrams(1), 644_715),
        ("s2", skipgrams(2), 632_972),
        ("s3", skipgrams(3), 621_257),
    ];
    let mut expected: BTreeMap<&str, BTreeMap<String, u64>> = BTreeMap::new();
    for line in REFERENCE.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [family, pattern, count] = fields[..] else {
            panic!("{line}")
        };
        let count = count.parse().unwrap();
        let patterns = expected.entry(family).or_default();
        assert_eq!(patterns.insert(pattern.to_owned(), count), None);
    }
    let boundaries = ["\n", "“", "”"].map(|grapheme| (grapheme, Action::Boundary));
    let profile = Profile::new(boundaries).unwrap();
    let processed = process(&[Document::from_segments([TEXT])], &profile);
    let counts = count(&processed, &families.map(|(_, family, _)| family)).unwrap();
    for (name, family, windows) in families {
        let patterns = counts.family(family).unwrap();
        let found: BTreeMap<String, u64> = patterns
            .patterns()
            .iter()
            .map(|(pattern, count)| (pattern.concat(), *count))
            .collect();
        assert_eq!(found, expected[name], "{name}");
        assert_eq!(found.values().sum::<u64>(), windows, "{name}");
    }
}
