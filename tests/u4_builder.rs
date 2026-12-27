//! A4: `ProfileBuilder` (Q63, F01). Valores de `docs/ENCARGO-U4A.md`.

use std::io;

use zka_core::identity::Fingerprint;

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
    assert_eq!(found.manifest().unwrap(), expected.manifest().unwrap());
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

#[test]
fn lines_end_at_lf_crlf_or_cr() {
    for (text, documents, empty_lines) in [
        ("ab\n", 1, 0),
        ("ab", 1, 0),
        ("\n\n", 0, 2),
        ("", 0, 0),
        ("a\rb", 2, 0),
        ("a\n\rb", 2, 1),
        ("a\r\n\r\nb\r", 2, 1),
        (" \n", 1, 0),
        ("\u{feff}", 0, 0),
    ] {
        let profile = lines(text.as_bytes());
        let found = (profile.documents(), profile.origins().empty_lines);
        assert_eq!(found, (documents, empty_lines), "{text:?}");
        assert_eq!(profile.origins().lines, documents, "{text:?}");
    }
}

#[test]
fn no_other_character_separates_lines() {
    let text = "a\u{2028}b\u{85}c\u{b}d\u{c}e";
    let profile = lines(text.as_bytes());
    assert_eq!(profile.documents(), 1);
    assert_same_documents(&profile, &files(&[text]));
}

/// La marca se retira una vez y se cuenta en la primera linea que es documento.
#[test]
fn the_initial_mark_belongs_to_the_first_document_line() {
    let utf16: Vec<u8> = "\u{feff}\u{e9}\ne\u{301}"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let profile = lines(&utf16);
    assert_eq!((profile.documents(), profile.unique_documents()), (2, 1));
    let seen = profile.observations();
    assert_eq!(seen.byte_order_marks, 1);
    assert_eq!(seen.composition_changed, 1);
    assert_eq!(
        seen.encodings,
        [(zka_core::import::Encoding::Utf16Le, 2)].into()
    );

    let profile = lines("\u{feff}\n\u{feff}a\n\u{feff}a".as_bytes());
    assert_eq!(profile.observations().byte_order_marks, 1);
    assert_eq!(profile.origins().empty_lines, 1);
    // En las lineas siguientes U+FEFF es contenido.
    let fingerprint = Fingerprint::of_segments(&["\u{feff}a"]);
    assert_eq!(profile.manifest().unwrap(), &[(fingerprint, 2)].into());
}

/// Entrega un byte por lectura.
struct OneByOne<'a>(&'a [u8]);

impl io::Read for OneByOne<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let length = self.0.len().min(1).min(buffer.len());
        buffer[..length].copy_from_slice(&self.0[..length]);
        self.0 = &self.0[length..];
        Ok(length)
    }
}

/// Las reparaciones y los avisos se cuentan en la linea que los contiene.
#[test]
fn each_line_reports_what_was_seen_in_it() {
    let repair = Options {
        invalid: InvalidPolicy::Replace,
        ..OPTIONS
    };
    let bytes = b"a\xC2\xA0\nb\nc\xFF\xFF\r\nd\xF0";
    let profile = builder().add_lines(&bytes[..], repair).unwrap().finish();
    let seen = profile.observations();
    assert_eq!((seen.repaired_documents, seen.replacements), (2, 3));
    assert_eq!(seen.invisible, [('\u{a0}', 1)].into());
    let slow = builder()
        .add_lines(OneByOne(bytes), repair)
        .unwrap()
        .finish();
    assert_eq!(slow, profile);
}

#[test]
fn a_bad_line_reports_its_document_and_the_position_in_the_file() {
    let found = failure(builder().add_lines(&b"ab\nc\xFFd"[..], OPTIONS));
    assert_eq!(found, "1: Invalid { encoding: Utf8, offset: 4 }");
    let found = failure(builder().add_lines(&b"ab\ncd\n\n\xF0"[..], OPTIONS));
    assert_eq!(found, "2: Truncated { encoding: Utf8, offset: 7 }");
    let after_a_file = builder()
        .add_file(source(b"xy"))
        .and_then(|b| b.add_lines(&b"ab\n\xFF"[..], OPTIONS));
    assert_eq!(
        failure(after_a_file),
        "2: Invalid { encoding: Utf8, offset: 3 }"
    );
}

/// Los limites son de cada linea: una interminable se detiene sin leerla entera.
#[test]
fn the_limits_apply_to_each_line() {
    let endless = || io::Read::chain(&b"ab\n"[..], io::repeat(b'x'));
    let short = Options {
        max_text_bytes: 1000,
        ..OPTIONS
    };
    let found = failure(builder().add_lines(endless(), short));
    assert_eq!(found, "1: TooLarge { max_text_bytes: 1000 }");
    // Muchas lineas cortas caben aunque juntas superen el limite.
    let long = "abcdefgh\n".repeat(500);
    let profile = builder()
        .add_lines(long.as_bytes(), short)
        .unwrap()
        .finish();
    assert_eq!(profile.documents(), 500);

    let limits = Limits {
        max_grapheme_bytes: 9,
        ..LIMITS
    };
    let builder = ProfileBuilder::new(configuration(), PartitionCount::default(), limits);
    let text = "ab\na".to_owned() + &"\u{200d}".repeat(10);
    let found = failure(builder.add_lines(text.as_bytes(), OPTIONS));
    assert_eq!(found, "1: GraphemeTooLong { max_grapheme_bytes: 9 }");
}

#[test]
fn an_empty_source_still_reports_how_it_failed() {
    let found = failure(builder().add_lines(&b"\0\0\xFE\xFF"[..], OPTIONS));
    assert_eq!(found, "0: UnsupportedUtf32");
    let found = failure(builder().add_lines(&b"\xFF"[..], OPTIONS));
    assert_eq!(found, "0: Invalid { encoding: Utf8, offset: 0 }");
}

fn manual(segments: &[&str]) -> CorpusProfile {
    builder().add_text(segments).unwrap().finish()
}

fn fingerprints(profile: &CorpusProfile) -> Vec<String> {
    profile
        .manifest()
        .unwrap()
        .keys()
        .map(|f| f.to_string())
        .collect()
}

#[test]
fn manual_text_is_one_document_and_no_window_crosses_its_segments() {
    let profile = manual(&["uno", "dos"]);
    assert_eq!(profile.documents(), 1);
    assert_eq!(
        fingerprints(&profile),
        ["bb1b1e8f2528493fbaa874842bcc9a1c8e62d7bf03096a066ba5f3a1bd3b7aea"]
    );
    let bigrams = profile.counts().family(Family::Bigrams).unwrap();
    let found: Vec<_> = bigrams.patterns().keys().map(|p| p.concat()).collect();
    assert_eq!(found, ["do", "no", "os", "un"]);
    assert_eq!(bigrams.windows(), 4);
    let origins = Origins {
        texts: 1,
        ..Origins::default()
    };
    assert_eq!(profile.origins(), &origins);
    let encodings = [(zka_core::import::Encoding::Utf8, 1)];
    assert_eq!(profile.observations().encodings, encodings.into());
}

/// Cada segmento es un limite real; las reglas de `import::manual` se aplican.
#[test]
fn manual_segments_keep_their_identity() {
    let two = manual(&["e", "\u{301}"]);
    let expected = Fingerprint::of_segments(&["e", "\u{301}"]);
    assert_eq!(two.manifest().unwrap(), &[(expected, 1)].into());
    assert_ne!(expected, Fingerprint::of_segments(&["\u{e9}"]));
    assert_eq!(two.counts().graphemes(), 2);

    let marked = manual(&["\u{feff}a\r\n", "e\u{301}"]);
    let expected = Fingerprint::of_segments(&["a\n", "\u{e9}"]);
    assert_eq!(marked.manifest().unwrap(), &[(expected, 1)].into());
    let seen = marked.observations();
    assert_eq!(seen.byte_order_marks, 1);
    assert_eq!(seen.line_endings_changed, 1);
    assert_eq!(seen.composition_changed, 1);
}

#[test]
fn manual_text_needs_a_segment_and_respects_the_limits() {
    let after_a_file = builder()
        .add_file(source(b"ab"))
        .and_then(|b| b.add_text(&[]));
    assert_eq!(failure(after_a_file), "1: NoSegments");
    assert_eq!(manual(&[""]).documents(), 1);

    let limits = Limits {
        max_grapheme_bytes: 9,
        ..LIMITS
    };
    let builder = ProfileBuilder::new(configuration(), PartitionCount::default(), limits);
    let text = "a".to_owned() + &"\u{200d}".repeat(10);
    let found = failure(builder.add_text(&[&text]));
    assert_eq!(found, "0: GraphemeTooLong { max_grapheme_bytes: 9 }");
}
