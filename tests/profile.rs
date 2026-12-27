//! B3: perfil estadístico de un corpus. Valores de `docs/ENCARGO-U3.md`.

use std::io;

use zka_core::corpus::Profile;
use zka_core::identity::Fingerprint;
use zka_core::import::{EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::profile::{Configuration, CorpusProfile, Source};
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

/// Familias n1 y n2, procesamiento por defecto.
fn configuration() -> Configuration {
    Configuration {
        processing: Profile::default(),
        families: vec![Family::Unigrams, Family::Bigrams],
    }
}

/// Fuente que entrega los mismos bytes cada vez que se abre.
fn source<'a>(bytes: &'a [u8]) -> Source<impl FnMut() -> io::Result<&'a [u8]>> {
    Source {
        open: move || Ok(bytes),
        options: OPTIONS,
    }
}

fn build(texts: &[&str]) -> CorpusProfile {
    let sources = texts.iter().map(|text| source(text.as_bytes()));
    CorpusProfile::build(configuration(), sources, &LIMITS).unwrap()
}

fn fingerprint(text: &str) -> Fingerprint {
    Fingerprint::of_segments(&[text])
}

fn bigrams(profile: &CorpusProfile) -> Vec<(String, u64)> {
    let family = profile.counts().family(Family::Bigrams).unwrap();
    let patterns = family.patterns().iter();
    patterns.map(|(p, c)| (p.concat(), *c)).collect()
}

fn pairs(expected: &[(&str, u64)]) -> Vec<(String, u64)> {
    expected.iter().map(|(p, c)| ((*p).into(), *c)).collect()
}

#[test]
fn a_profile_holds_counts_and_document_identities() {
    let profile = build(&["banana", "ab", "ab"]);
    assert_eq!(profile.documents(), 3);
    assert_eq!(profile.unique_documents(), 2);
    assert_eq!(profile.counts().graphemes(), 10);
    let family = profile.counts().family(Family::Bigrams).unwrap();
    assert_eq!(family.windows(), 7);
    assert_eq!(
        bigrams(&profile),
        pairs(&[("ab", 2), ("an", 2), ("ba", 1), ("na", 2)])
    );
    let manifest = [(fingerprint("banana"), 1), (fingerprint("ab"), 2)];
    assert_eq!(profile.manifest(), &manifest.into());
    assert_eq!(profile.configuration(), &configuration());
}

fn extend(profile: &CorpusProfile, texts: &[&str]) -> CorpusProfile {
    let sources = texts.iter().map(|text| source(text.as_bytes()));
    profile.extended(sources, &LIMITS).unwrap()
}

/// Q16: ampliar da un perfil nuevo, igual al construido de una vez.
#[test]
fn extending_equals_building_and_leaves_the_original_intact() {
    let original = build(&["banana"]);
    let extended = extend(&original, &["ab", "ab"]);
    assert_eq!(extended, build(&["banana", "ab", "ab"]));
    assert_eq!(original.counts().graphemes(), 6);
    assert_eq!(original, build(&["banana"]));
}

#[test]
fn document_order_does_not_change_the_profile() {
    assert_eq!(
        build(&["ab", "banana", "ab"]),
        build(&["banana", "ab", "ab"])
    );
}

/// Q15: ocurrencias que faltan o sobran respecto a la referencia.
#[test]
fn documents_are_compared_with_multiplicity() {
    use zka_core::profile::DocumentComparison::{Different, Same};
    let compare =
        |texts: &[&str], reference: &[&str]| build(texts).compare_documents(&build(reference));
    let different = |missing, added| Different { missing, added };
    assert_eq!(compare(&["ab", "banana"], &["banana", "ab"]), Same);
    assert_eq!(compare(&[], &[]), Same);
    assert_eq!(compare(&["ab", "ab"], &["ab"]), different(0, 1));
    assert_eq!(
        compare(&["ab", "cd"], &["ab", "banana", "banana"]),
        different(2, 1)
    );
}
