//! Corpus pequeños para las pruebas de U5.

use std::num::NonZeroUsize;

use zka_core::composite::{Component, Reference};
use zka_core::import::Limits;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;

pub const LIMITS: Limits = Limits {
    max_grapheme_bytes: 1 << 16,
    max_entries: 1 << 22,
};

pub const N1: Family = Family::Unigrams;
pub const N2: Family = Family::Bigrams;

pub fn skip1() -> Family {
    Family::Skipgrams(NonZeroUsize::MIN)
}

pub fn configuration(families: &[Family]) -> Configuration {
    Configuration {
        processing: Default::default(),
        families: families.to_vec(),
    }
}

/// Un corpus con un documento por texto.
pub fn build(configuration: Configuration, partitions: u32, texts: &[&str]) -> CorpusProfile {
    let partitions = PartitionCount::new(partitions).unwrap();
    let start = ProfileBuilder::new(configuration, partitions, LIMITS);
    let add = |builder: ProfileBuilder, text: &&str| builder.add_text(&[text]).unwrap();
    texts.iter().fold(start, add).finish()
}

pub fn corpus(texts: &[&str]) -> CorpusProfile {
    build(configuration(&[N1, N2, skip1()]), 256, texts)
}

pub fn reference(name: &str) -> Reference {
    Reference {
        corpus: name.into(),
        version: 1,
    }
}

pub fn component(name: &str, profile: CorpusProfile) -> Component {
    Component {
        reference: reference(name),
        profile,
    }
}

pub fn es() -> Component {
    component("es", corpus(&["banana"]))
}

pub fn en() -> Component {
    component("en", corpus(&["abc"]))
}

/// Igualdad con error relativo 1e-14.
#[track_caller]
pub fn close(found: f64, expected: f64) {
    assert!(
        (found - expected).abs() <= 1e-14 * expected.abs(),
        "{found} no es {expected}"
    );
}
