//! A4: `ProfileBuilder` (Q63, F01). Valores de `docs/ENCARGO-U4A.md`.

use std::io;

use zka_core::import::{EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::profile::{
    Configuration, CorpusProfile, Origins, PartitionCount, ProfileBuilder, Source,
};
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

fn builder() -> ProfileBuilder {
    ProfileBuilder::new(configuration(), PartitionCount::default(), LIMITS)
}

fn source<'a>(bytes: &'a [u8]) -> Source<impl FnMut() -> io::Result<&'a [u8]>> {
    Source {
        open: move || Ok(bytes),
        options: OPTIONS,
    }
}

fn files(texts: &[&str]) -> CorpusProfile {
    let sources = texts.iter().map(|text| source(text.as_bytes()));
    CorpusProfile::build(configuration(), sources, &LIMITS).unwrap()
}

fn failure<T>(result: Result<T, zka_core::import::AnalysisError>) -> String {
    match result {
        Ok(_) => "sin error".into(),
        Err(error) => format!("{}: {:?}", error.document, error.cause),
    }
}

#[test]
fn a_builder_adds_files_one_by_one() {
    let profile = builder()
        .add_file(source(b"ab"))
        .and_then(|b| b.add_file(source(b"banana")))
        .unwrap()
        .finish();
    assert_eq!(profile, files(&["ab", "banana"]));
    let origins = Origins {
        files: 2,
        ..Origins::default()
    };
    assert_eq!(profile.origins(), &origins);

    let extended = ProfileBuilder::extending(&profile, LIMITS)
        .add_file(source(b"cd"))
        .unwrap()
        .finish();
    assert_eq!(extended, files(&["ab", "banana", "cd"]));

    let failed = ProfileBuilder::extending(&profile, LIMITS)
        .add_file(source(b"cd"))
        .and_then(|b| b.add_file(source(b"\xFF")));
    assert_eq!(failure(failed), "1: Invalid { encoding: Utf8, offset: 0 }");
}

#[test]
fn a_builder_keeps_its_number_of_partitions() {
    let one = PartitionCount::new(1).unwrap();
    let profile = ProfileBuilder::new(configuration(), one, LIMITS)
        .add_file(source(b"ab"))
        .unwrap()
        .finish();
    assert_eq!(profile.partition_count(), one);
    assert_eq!(profile.partition(0).unwrap().documents, 1);
    let extended = profile.extended([source(b"cd")], &LIMITS).unwrap();
    assert_eq!(extended.partition_count(), one);
    assert_eq!(extended.partition(0).unwrap().documents, 2);
}

fn lines(bytes: &[u8]) -> CorpusProfile {
    builder().add_lines(bytes, OPTIONS).unwrap().finish()
}

/// Cada linea es el mismo documento que un archivo con ese contenido.
fn assert_same_documents(found: &CorpusProfile, expected: &CorpusProfile) {
    assert_eq!(found.counts(), expected.counts());
    assert_eq!(found.manifest(), expected.manifest());
    assert_eq!(found.documents(), expected.documents());
    for k in 0..found.partition_count().get() {
        assert_eq!(found.partition(k), expected.partition(k), "{k}");
        assert_eq!(
            found.partition_counts(k),
            expected.partition_counts(k),
            "{k}"
        );
    }
}

#[test]
fn each_line_is_a_document() {
    let profile = lines(b"ab\r\ncd\n\nab");
    assert_eq!((profile.documents(), profile.unique_documents()), (3, 2));
    assert_same_documents(&profile, &files(&["ab", "cd", "ab"]));
    let origins = Origins {
        lines: 3,
        empty_lines: 1,
        ..Origins::default()
    };
    assert_eq!(profile.origins(), &origins);
    assert_eq!(profile.observations().line_endings_changed, 0);
}
