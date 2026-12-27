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
    assert_eq!(profile.manifest().unwrap(), &manifest.into());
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

/// Las transformaciones se suman por documento; la identidad es la del texto base.
#[test]
fn observations_add_up_what_was_seen_in_each_document() {
    use zka_core::import::Encoding;
    let marked_utf16 = b"\xFF\xFE\xE9\0";
    let utf16 = EncodingChoice::Automatic;
    let texts: [&[u8]; 4] = [
        "\u{e9}".as_bytes(),
        "\u{feff}\u{e9}".as_bytes(),
        marked_utf16,
        "e\u{301}".as_bytes(),
    ];
    assert_eq!(OPTIONS.encoding, utf16);
    let sources = texts.map(source);
    let profile = CorpusProfile::build(configuration(), sources, &LIMITS).unwrap();
    assert_eq!((profile.documents(), profile.unique_documents()), (4, 1));
    let seen = profile.observations();
    let encodings = [(Encoding::Utf8, 3), (Encoding::Utf16Le, 1)];
    assert_eq!(seen.encodings, encodings.into());
    assert_eq!(seen.byte_order_marks, 2);
    assert_eq!(seen.composition_changed, 1);
    assert_eq!(seen.line_endings_changed, 0);
    assert_eq!((seen.repaired_documents, seen.replacements), (0, 0));
    assert!(seen.invisible.is_empty());

    let repair = Options {
        invalid: InvalidPolicy::Replace,
        ..OPTIONS
    };
    let sources = [&b"a\xFF\xFF\r\n\xC2\xA0"[..], b"\xFF\r\xC2\xA0\xC2\xA0"].map(|bytes| Source {
        options: repair,
        ..source(bytes)
    });
    let profile = profile.extended(sources, &LIMITS).unwrap();
    let seen = profile.observations();
    assert_eq!(seen.line_endings_changed, 2);
    assert_eq!((seen.repaired_documents, seen.replacements), (2, 3));
    assert_eq!(seen.invisible, [('\u{a0}', 3)].into());
}

fn build_under(configuration: Configuration, text: &str) -> CorpusProfile {
    CorpusProfile::build(configuration, [source(text.as_bytes())], &LIMITS).unwrap()
}

/// La huella es del texto base; las reglas solo cambian los conteos.
#[test]
fn fingerprints_do_not_depend_on_the_configuration() {
    use zka_core::corpus::Action;
    for (action, expected) in [
        (Action::Preserve, pairs(&[(",b", 1), ("a,", 1)])),
        (Action::Remove, pairs(&[("ab", 1)])),
        (Action::Boundary, pairs(&[])),
    ] {
        let processing = Profile::new([(",", action)]).unwrap();
        let profile = build_under(
            Configuration {
                processing,
                ..configuration()
            },
            "a,b",
        );
        assert_eq!(bigrams(&profile), expected, "{action:?}");
        let manifest = [(fingerprint("a,b"), 1)];
        assert_eq!(profile.manifest().unwrap(), &manifest.into(), "{action:?}");
    }
}

/// Entrega de 1 a 5 bytes por lectura.
struct Dripping(std::io::Cursor<Vec<u8>>, usize);

impl io::Read for Dripping {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.1 = self.1 % 5 + 1;
        let step = self.1.min(buffer.len());
        self.0.read(&mut buffer[..step])
    }
}

/// Solo se retira una marca, y la huella no depende de cómo se lea.
#[test]
fn fingerprints_are_of_the_text_as_imported() {
    let marked = build(&["\u{feff}\u{feff}a"]);
    let manifest = [(fingerprint("\u{feff}a"), 1)];
    assert_eq!(marked.manifest().unwrap(), &manifest.into());

    let long = Source {
        open: || {
            let bytes = std::io::Cursor::new(vec![b'x'; 200_000]);
            Ok(Dripping(bytes, 0))
        },
        options: OPTIONS,
    };
    let profile = CorpusProfile::build(configuration(), [long], &LIMITS).unwrap();
    let found: Vec<_> = profile
        .manifest()
        .unwrap()
        .keys()
        .map(|f| f.to_string())
        .collect();
    assert_eq!(
        found,
        ["3d608856d3bdce887a16736bec8124512abe6da2a23b54f24a8a98ebff86f891"]
    );
}

/// Los conteos son los de `analyze` con las mismas fuentes.
#[test]
fn counts_match_analyze() {
    use zka_core::corpus::Action;
    let configuration = Configuration {
        processing: Profile::new([(",", Action::Remove), (";", Action::Boundary)]).unwrap(),
        families: vec![
            Family::Unigrams,
            Family::Trigrams,
            Family::Skipgrams(std::num::NonZeroUsize::new(2).unwrap()),
        ],
    };
    let texts = ["ab,c;de\r\ne\u{301}", "", "\u{1100},\u{1161};x"];
    let analysis = zka_core::import::analyze(
        texts.map(|text| (text.as_bytes(), OPTIONS)),
        &configuration.processing,
        &configuration.families,
        &LIMITS,
    )
    .unwrap();
    let sources = texts.map(|text| source(text.as_bytes()));
    let profile = CorpusProfile::build(configuration, sources, &LIMITS).unwrap();
    assert_eq!(profile.counts(), &analysis.counts);
}

#[test]
fn families_are_stored_sorted_and_without_repeats() {
    use Family::{Bigrams, Unigrams};
    let shuffled = Configuration {
        families: vec![Bigrams, Unigrams, Bigrams],
        ..configuration()
    };
    let profile = build_under(shuffled, "ab");
    assert_eq!(profile.configuration().families, [Unigrams, Bigrams]);
    assert_eq!(profile, build(&["ab"]));
}

#[test]
fn a_corpus_without_documents_is_valid() {
    let profile = build(&[]);
    assert_eq!((profile.documents(), profile.unique_documents()), (0, 0));
    assert_eq!(profile.counts().graphemes(), 0);
    assert_eq!(bigrams(&profile), pairs(&[]));
    assert!(profile.manifest().unwrap().is_empty());
    assert_eq!(profile.observations(), &Default::default());
}

/// Fuente que cambia entre aperturas: entrega cada contenido una vez, en orden.
/// Un contenido ausente es un fallo de `open`.
fn changing(
    contents: &'static [Option<&'static str>],
) -> Source<Box<dyn FnMut() -> io::Result<&'static [u8]>>> {
    let mut contents = contents.iter();
    Source {
        open: Box::new(move || match contents.next() {
            Some(Some(text)) => Ok(text.as_bytes()),
            _ => Err(io::Error::other("no se puede abrir")),
        }),
        options: OPTIONS,
    }
}

fn failure(result: Result<CorpusProfile, zka_core::import::AnalysisError>) -> String {
    let error = result.unwrap_err();
    format!("{}: {:?}", error.document, error.cause)
}

fn failure_of(contents: &'static [Option<&'static str>]) -> String {
    let sources = [changing(contents)];
    failure(CorpusProfile::build(configuration(), sources, &LIMITS))
}

/// La huella y los conteos serían incoherentes si el texto cambia entre lecturas.
#[test]
fn a_source_that_changes_length_between_reads_is_rejected() {
    assert_eq!(failure_of(&[Some("ab"), Some("abc")]), "0: SourceChanged");
    assert_eq!(failure_of(&[Some("abc"), Some("ab")]), "0: SourceChanged");
    for contents in [&[None][..], &[Some("ab"), None]] {
        let found = failure_of(contents);
        assert!(found.starts_with("0: Read("), "{found}");
    }
}

/// Q17: un fallo impide el conjunto e identifica el documento.
#[test]
fn one_bad_document_fails_the_whole_profile() {
    let sources = [source(b"bien"), source(b"ma\xFFl")];
    let found = failure(CorpusProfile::build(configuration(), sources, &LIMITS));
    assert_eq!(found, "1: Invalid { encoding: Utf8, offset: 2 }");

    // En `extended` la posición se cuenta dentro de lo añadido.
    let original = build(&["banana", "ab"]);
    let sources = [source(b"cd"), source(b"\xFF")];
    let found = failure(original.extended(sources, &LIMITS));
    assert_eq!(found, "1: Invalid { encoding: Utf8, offset: 0 }");
    assert_eq!(original, build(&["banana", "ab"]));
}

/// `max_entries` limita el total del perfil, no solo lo añadido.
#[test]
fn the_entry_limit_applies_to_the_whole_profile() {
    // `ab` son dos unigramas, un bigrama y dos grafemas en la ventana.
    let original = build(&["ab"]);
    let limits = |max_entries| Limits {
        max_entries,
        ..LIMITS
    };
    // `cd` sube a cuatro unigramas y dos bigramas, más la ventana.
    assert!(original.extended([source(b"cd")], &limits(8)).is_ok());
    let found = failure(original.extended([source(b"cd")], &limits(7)));
    assert_eq!(found, "0: TooManyEntries { max_entries: 7 }");
    // Un documento vacío no suma: el total de tres cabe justo, y con dos no.
    assert!(original.extended([source(b"")], &limits(3)).is_ok());
    let found = failure(original.extended([source(b"")], &limits(2)));
    assert_eq!(found, "0: TooManyEntries { max_entries: 2 }");
}

/// Con varios motivos de fallo manda la primera lectura, que no cuenta patrones.
#[test]
fn the_first_read_decides_between_several_failures() {
    let limits = Limits {
        max_grapheme_bytes: 9,
        max_entries: 2,
    };
    let zwj = "a".to_owned() + &"\u{200d}".repeat(10);
    let many_then_invalid = [&[b'x'; 100_000][..], b"\xFF"].concat();
    for (bytes, expected) in [
        (
            &many_then_invalid[..],
            "Invalid { encoding: Utf8, offset: 100000 }",
        ),
        (zwj.as_bytes(), "GraphemeTooLong { max_grapheme_bytes: 9 }"),
        (b"abc\xF0", "Truncated { encoding: Utf8, offset: 3 }"),
        (b"abc", "TooManyEntries { max_entries: 2 }"),
    ] {
        let found = failure(CorpusProfile::build(
            configuration(),
            [source(bytes)],
            &limits,
        ));
        assert_eq!(found, format!("0: {expected}"));
    }
}

/// Un fallo de lectura puede ser una cancelación: la fuente no se vuelve a abrir.
#[test]
fn a_read_failure_is_not_retried() {
    let mut opened = 0;
    let cancelled = Source {
        open: || {
            opened += 1;
            Err::<&[u8], _>(io::Error::other("cancelado"))
        },
        options: OPTIONS,
    };
    let found = CorpusProfile::build(configuration(), [cancelled], &LIMITS).unwrap_err();
    assert_eq!(
        found.to_string(),
        "documento n.º 1: no se pudo leer la fuente: cancelado"
    );
    assert_eq!(opened, 1);
}

/// `max_text_bytes` detiene la primera lectura de una fuente interminable.
#[test]
fn the_text_limit_stops_an_endless_source() {
    let endless = Source {
        open: || Ok(io::repeat(b'a')),
        options: OPTIONS,
    };
    let found = failure(CorpusProfile::build(configuration(), [endless], &LIMITS));
    assert_eq!(found, "0: TooLarge { max_text_bytes: 16777216 }");
}

/// Ampliar cuenta bien las familias de ventana larga, sin unir documentos.
#[test]
fn extending_keeps_long_windows_exact() {
    let skip = Family::Skipgrams(std::num::NonZeroUsize::new(3).unwrap());
    let configuration = || Configuration {
        processing: Profile::default(),
        families: vec![Family::Trigrams, skip],
    };
    let first = CorpusProfile::build(configuration(), [source(b"xyz")], &LIMITS).unwrap();
    let extended = first.extended([source(b"banana")], &LIMITS).unwrap();
    let map = |family| {
        let counted = extended.counts().family(family).unwrap();
        let patterns = counted.patterns().iter();
        patterns.map(|(p, c)| (p.concat(), *c)).collect::<Vec<_>>()
    };
    // METRICS §1, `banana`, más el trigrama de `xyz`.
    assert_eq!(
        map(Family::Trigrams),
        pairs(&[("ana", 2), ("ban", 1), ("nan", 1), ("xyz", 1)])
    );
    assert_eq!(map(skip), pairs(&[("aa", 1), ("bn", 1)]));
}

/// El límite de grafema también detiene la primera lectura.
#[test]
fn the_grapheme_limit_stops_an_endless_source() {
    struct Endless(usize);
    impl io::Read for Endless {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            for byte in buffer.iter_mut() {
                *byte = "\u{200d}".as_bytes()[self.0 % 3];
                self.0 += 1;
            }
            Ok(buffer.len())
        }
    }
    let endless = Source {
        open: || Ok(Endless(0)),
        options: Options {
            max_text_bytes: usize::MAX,
            ..OPTIONS
        },
    };
    let limits = Limits {
        max_grapheme_bytes: 1000,
        ..LIMITS
    };
    let found = failure(CorpusProfile::build(configuration(), [endless], &limits));
    assert_eq!(found, "0: GraphemeTooLong { max_grapheme_bytes: 1000 }");
}
