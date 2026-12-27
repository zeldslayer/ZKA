//! U5-A: perfiles sin huellas (Q66). Contrato de `docs/ENCARGO-U5.md`.

#[allow(dead_code)]
mod common;

use zka_core::import::Limits;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;

const LIMITS: Limits = Limits {
    max_grapheme_bytes: 1 << 16,
    max_entries: 1 << 20,
};

fn builder() -> ProfileBuilder {
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams, Family::Bigrams],
    };
    ProfileBuilder::new(configuration, PartitionCount::default(), LIMITS)
}

fn corpus(texts: &[&str]) -> CorpusProfile {
    let add = |builder: ProfileBuilder, text: &&str| builder.add_text(&[text]).unwrap();
    texts.iter().fold(builder(), add).finish()
}

#[test]
fn without_fingerprints_everything_else_is_kept() {
    let original = corpus(&["banana", "ab", "ab"]);
    let bare = original.without_fingerprints();
    assert_eq!(bare.manifest(), None);
    assert!(original.manifest().is_some());
    assert_ne!(bare, original);
    assert_eq!((bare.documents(), bare.unique_documents()), (3, 2));
    assert_eq!(bare.counts(), original.counts());
    for index in 0..256 {
        assert_eq!(bare.partition(index), original.partition(index));
        assert_eq!(
            bare.partition_counts(index),
            original.partition_counts(index)
        );
    }
    assert_eq!(bare.without_fingerprints(), bare);
}

#[test]
fn a_corpus_without_documents_has_nothing_to_withdraw() {
    let empty = corpus(&[]);
    assert_eq!(empty.without_fingerprints(), empty);
    assert!(empty.without_fingerprints().manifest().is_some());
}

#[test]
fn documents_cannot_be_compared_without_both_fingerprints() {
    use zka_core::profile::DocumentComparison::Unverifiable;
    let full = corpus(&["banana", "ab"]);
    let bare = full.without_fingerprints();
    assert_eq!(full.compare_documents(&bare), Unverifiable);
    assert_eq!(bare.compare_documents(&full), Unverifiable);
    assert_eq!(bare.compare_documents(&bare), Unverifiable);
}

#[test]
fn a_profile_without_fingerprints_takes_no_more_documents() {
    use zka_core::import::{AnalysisError, EncodingChoice, ImportError, InvalidPolicy, Options};
    use zka_core::profile::Source;
    let options = Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Reject,
        max_text_bytes: 100,
    };
    let bare = corpus(&["banana"]).without_fingerprints();
    let extending = || ProfileBuilder::extending(&bare, LIMITS);
    let refused = |found: Result<ProfileBuilder, AnalysisError>| {
        assert!(matches!(
            found,
            Err(AnalysisError {
                document: 0,
                cause: ImportError::NoFingerprints
            })
        ));
    };
    refused(extending().add_text(&["ab"]));
    refused(extending().add_lines(&b"ab\n"[..], options));
    refused(extending().add_file(Source {
        open: || Ok(&b"ab"[..]),
        options,
    }));
    assert_eq!(extending().finish(), bare);
}

#[test]
fn the_store_keeps_a_profile_without_fingerprints() {
    let folder = common::Folder::new();
    let path = folder.file("a.zka");
    let bare = corpus(&["banana", "ab", "ab"]).without_fingerprints();
    let mut store = Store::create(&path).unwrap();
    store.publish("a", &bare).unwrap();
    assert_eq!(store.load("a", 1).unwrap(), bare);
    store.verify().unwrap();
}
