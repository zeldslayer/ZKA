//! Comportamiento observable de `import::analyze`. La referencia es U1:
//! `corpus::process` seguido de `statistics::count`.

use std::io::{self, Read};
use std::num::NonZeroUsize;

use zka_core::corpus::{process, Action, Document, Profile};
use zka_core::import::{
    analyze, extract, Analysis, AnalysisError, EncodingChoice, InvalidPolicy, Limits, Options,
};
use zka_core::statistics::{count, Counts, Family};

const OPTIONS: Options = Options {
    encoding: EncodingChoice::Automatic,
    invalid: InvalidPolicy::Reject,
    max_text_bytes: 1 << 24,
};
const LIMITS: Limits = Limits {
    max_grapheme_bytes: 1 << 16,
    max_entries: 1 << 20,
};

/// Entrega como mucho `step` bytes por lectura.
struct Dripping<'a>(&'a [u8], usize);

impl Read for Dripping<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let step = self.1.min(buffer.len());
        self.0.read(&mut buffer[..step])
    }
}

fn families() -> Vec<Family> {
    let skip = |d| Family::Skipgrams(NonZeroUsize::new(d).unwrap());
    use Family::*;
    vec![
        Unigrams,
        Bigrams,
        Trigrams,
        skip(1),
        skip(3),
        skip(7),
        skip(usize::MAX),
    ]
}

fn analyzed(
    texts: &[String],
    step: usize,
    profile: &Profile,
    limits: &Limits,
) -> Result<Analysis, AnalysisError> {
    let sources = texts
        .iter()
        .map(|t| (Dripping(t.as_bytes(), step), OPTIONS));
    analyze(sources, profile, &families(), limits)
}

fn reference(texts: &[String], profile: &Profile) -> Counts {
    // Se retira la marca inicial, como hace la importación de archivos.
    let documents: Vec<_> = texts
        .iter()
        .map(|t| Document::from_segments([t.strip_prefix('\u{feff}').unwrap_or(t)]))
        .collect();
    count(&process(&documents, profile), &families()).unwrap()
}

/// METRICS §1 y D-015, sin pasar por U1.
#[test]
fn banana_and_document_boundaries_match_the_specification() {
    let texts = ["banana".to_owned(), "ab".into(), String::new(), "cd".into()];
    let found = analyzed(&texts, 1, &Profile::default(), &LIMITS).unwrap();
    assert_eq!(found.counts.graphemes(), 10);
    assert_eq!(found.documents.len(), 4);
    let bigrams = found.counts.family(Family::Bigrams).unwrap();
    let map: Vec<_> = bigrams
        .patterns()
        .iter()
        .map(|(p, c)| (p.concat(), *c))
        .collect();
    let expected = [("ab", 1), ("an", 2), ("ba", 1), ("cd", 1), ("na", 2)];
    assert_eq!(map, expected.map(|(p, c)| (p.to_owned(), c)));
    assert_eq!(bigrams.windows(), 7);

    let nothing = analyzed(&[], 1, &Profile::default(), &LIMITS).unwrap();
    assert_eq!(nothing.counts.graphemes(), 0);
    assert_eq!(nothing.counts.family(Family::Bigrams).unwrap().windows(), 0);
}

/// Textos hechos de caracteres cuya segmentación depende del contexto.
fn difficult_text(state: &mut u64, length: usize) -> String {
    const POOL: [&str; 34] = [
        "a",
        "e",
        "n",
        " ",
        ",",
        ";",
        "\n",
        "\r",
        "\r\n",
        "\u{e9}",
        "\u{301}",
        "\u{323}",
        "\u{327}",
        "\u{308}",
        "\u{1f1f5}",
        "\u{1f1ea}",
        "\u{1f468}",
        "\u{1f469}",
        "\u{200d}",
        "\u{fe0f}",
        "\u{1f3fd}",
        "\u{1112}",
        "\u{1161}",
        "\u{11ab}",
        "\u{ac00}",
        "\u{915}",
        "\u{94d}",
        "\u{937}",
        "\u{93f}",
        "\u{600}",
        "\u{feff}",
        "\u{1cf5}",
        "\u{212b}",
        "\0",
    ];
    (0..length)
        .map(|_| {
            *state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            POOL[(*state >> 33) as usize % POOL.len()]
        })
        .collect()
}

#[test]
fn streaming_equals_the_reference_on_difficult_texts() {
    use Action::*;
    let filtering = Profile::new([
        (",", Remove),
        ("\n", Remove),
        ("\u{e9}", Remove),
        (";", Boundary),
        ("\u{301}", Remove),
    ])
    .unwrap();
    let mut state = 20_261_225;
    // Los largos superan varias veces el búfer interno; los cortos ensayan los extremos.
    for (rounds, length) in [(3_000, 12), (300, 200), (12, 20_000)] {
        for round in 0..rounds {
            let texts = [
                difficult_text(&mut state, length),
                difficult_text(&mut state, length / 2),
            ];
            let profile = if round % 3 == 0 {
                &Profile::default()
            } else {
                &filtering
            };
            let step = [1, 3, 4096, usize::MAX][round % 4];
            let found = analyzed(&texts, step, profile, &LIMITS).unwrap();
            assert!(found.counts == reference(&texts, profile), "{texts:?}");
        }
    }
}

/// El informe por documento es el mismo que da la extracción.
#[test]
fn each_document_keeps_its_own_report() {
    let repair = Options {
        invalid: InvalidPolicy::Replace,
        ..OPTIONS
    };
    let sources: [&[u8]; 3] = [b"\xEF\xBB\xBFa\xFF", b"\xFF\xFEa\0", "\u{200b}".as_bytes()];
    let found = analyze(
        sources.map(|source| (source, repair)),
        &Profile::default(),
        &families(),
        &LIMITS,
    )
    .unwrap();
    assert_eq!(found.documents.len(), 3);
    for (report, source) in found.documents.iter().zip(sources) {
        let alone = extract(source, &repair).unwrap();
        assert_eq!(report.encoding, alone.encoding);
        assert_eq!(report.had_byte_order_mark, alone.had_byte_order_mark);
        assert_eq!(report.replaced, alone.replaced);
        assert_eq!(report.invisible, alone.invisible);
    }
}

fn failure(texts: &[String], limits: &Limits) -> String {
    let results = [1, 5, usize::MAX].map(|step| {
        let error = analyzed(texts, step, &Profile::default(), limits).unwrap_err();
        format!("{}: {:?}", error.document, error.cause)
    });
    assert!(results.iter().all(|r| *r == results[0]), "{results:?}");
    results[0].clone()
}

/// Q17: un documento fallido impide el análisis y se identifica.
#[test]
fn one_bad_document_fails_the_whole_analysis() {
    let sources: [&[u8]; 3] = [b"bien", b"ma\xFFl", b"bien"];
    let error = analyze(
        sources.map(|source| (source, OPTIONS)),
        &Profile::default(),
        &families(),
        &LIMITS,
    )
    .unwrap_err();
    assert_eq!(error.document, 1);
    assert_eq!(
        format!("{:?}", error.cause),
        "Invalid { encoding: Utf8, offset: 2 }"
    );
}

/// La fuente puede cancelar una lectura interminable devolviendo un error.
#[test]
fn a_source_can_cancel_the_analysis() {
    struct Cancelled(u32);
    impl Read for Cancelled {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.0 += 1;
            if self.0 > 3 {
                return Err(io::Error::other("cancelado"));
            }
            buffer.fill(b'a');
            Ok(buffer.len())
        }
    }
    let error = analyze(
        [(Cancelled(0), OPTIONS)],
        &Profile::default(),
        &families(),
        &LIMITS,
    )
    .unwrap_err();
    assert_eq!(
        error.cause.to_string(),
        "no se pudo leer la fuente: cancelado"
    );
}

#[test]
fn memory_limits_are_errors_and_exact() {
    let tight = Limits {
        max_grapheme_bytes: 9,
        max_entries: 1000,
    };
    for unit in ["\u{301}", "\u{200d}", "\u{1100}"] {
        // `a` + marcas de 2 bytes; `a` + ZWJ de 3; consonantes hangul de 3 sin `a`.
        let long = format!("ok a{}", unit.repeat(5_000));
        assert_eq!(
            failure(&[long], &tight),
            "0: GraphemeTooLong { max_grapheme_bytes: 9 }",
            "{unit:?}"
        );
    }
    // `a` y cuatro acentos son á (2 bytes) más tres marcas: 8 bytes. Con cinco, 10.
    let fits = format!("a{}", "\u{301}".repeat(4));
    assert!(analyzed(&[fits], 1, &Profile::default(), &tight).is_ok());
    let exceeds = format!("a{}", "\u{301}".repeat(5));
    assert_eq!(
        failure(&[exceeds], &tight),
        "0: GraphemeTooLong { max_grapheme_bytes: 9 }"
    );

    // `abc`: 3 unigramas, 2 bigramas, 1 trigrama, 1 skipgram d1 y 3 grafemas en la ventana.
    let entries = |max_entries| Limits {
        max_entries,
        ..LIMITS
    };
    assert!(analyzed(&["abc".into()], 1, &Profile::default(), &entries(10)).is_ok());
    assert_eq!(
        failure(&["abc".into()], &entries(9)),
        "0: TooManyEntries { max_entries: 9 }"
    );
}

/// Los límites detienen la lectura de una fuente que no termina nunca.
#[test]
fn memory_limits_stop_endless_sources() {
    struct Endless(&'static [u8], usize);
    impl Read for Endless {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            for byte in buffer.iter_mut() {
                *byte = self.0[self.1 % self.0.len()];
                self.1 += 1;
            }
            Ok(buffer.len())
        }
    }
    let endless = Options {
        max_text_bytes: usize::MAX,
        ..OPTIONS
    };
    let limits = Limits {
        max_grapheme_bytes: 1000,
        max_entries: 8,
    };
    for (unit, expected) in [
        ("\u{301}", "GraphemeTooLong { max_grapheme_bytes: 1000 }"),
        ("\u{200d}", "GraphemeTooLong { max_grapheme_bytes: 1000 }"),
        ("abcde", "TooManyEntries { max_entries: 8 }"),
    ] {
        let source = Endless(unit.as_bytes(), 0);
        let error = analyze(
            [(source, endless)],
            &Profile::default(),
            &families(),
            &limits,
        )
        .unwrap_err();
        assert_eq!(format!("{:?}", error.cause), expected, "{unit:?}");
    }
}
