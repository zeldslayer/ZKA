//! A3: particiones y pliegues (D-095, D-104, Q22). Valores de `docs/ENCARGO-U4A.md`.

use std::io;

use zka_core::import::{EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, Source};
use zka_core::statistics::Family;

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
