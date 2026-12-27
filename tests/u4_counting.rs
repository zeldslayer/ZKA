//! A2: conteo con identificadores (D-064, Q64). El oraculo es la referencia de
//! U1: `corpus::process` y `statistics::count`.

use std::num::NonZeroUsize;

use zka_core::corpus::{process, Action, Document, Profile};
use zka_core::import::{analyze, EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::statistics::{count, Family};

/// Piezas que dependen de lo anterior o posterior al segmentar o normalizar.
const PIECES: [&str; 16] = [
    "a",
    ",",
    " ",
    "\r",
    "\n",
    "\u{301}",
    "\u{200d}",
    "\u{1f1ea}",
    "\u{1f469}",
    "\u{600}",
    "\u{1100}",
    "\u{1161}",
    "\u{915}",
    "\u{94d}",
    "\u{903}",
    "\u{f73}",
];

const BOUNDARIES: [&[&str]; 5] = [
    &[],
    &[",", " ", "\n"],
    &["a", "\u{301}", "\u{200d}"],
    &["\u{1f1ea}", "\u{1f469}", "\u{1100}", "\u{915}"],
    &["\u{1f1ea}\u{1f1ea}", "\u{e1}", "\u{600}a", "\u{903}"],
];

fn families() -> [Family; 4] {
    let two = NonZeroUsize::new(2).unwrap();
    [
        Family::Unigrams,
        Family::Bigrams,
        Family::Trigrams,
        Family::Skipgrams(two),
    ]
}

fn compare(texts: &[String], boundaries: &[&str]) {
    let profile = Profile::new(boundaries.iter().map(|key| (*key, Action::Boundary))).unwrap();
    let documents: Vec<_> = texts
        .iter()
        .map(|text| Document::from_segments([text.as_str()]))
        .collect();
    let expected = count(&process(&documents, &profile), &families()).unwrap();
    let options = Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Reject,
        max_text_bytes: usize::MAX,
    };
    let limits = Limits {
        max_grapheme_bytes: 1 << 16,
        max_entries: 1 << 24,
    };
    let sources = texts.iter().map(|text| (text.as_bytes(), options));
    let analysis = analyze(sources, &profile, &families(), &limits).unwrap();
    assert_eq!(analysis.counts, expected, "{boundaries:?} {texts:?}");
}

/// Todas las ternas de piezas, cada una como documento.
#[test]
fn boundary_rules_count_like_the_reference() {
    let mut texts = Vec::new();
    for a in PIECES {
        for b in PIECES {
            for c in PIECES {
                texts.push([a, b, c].concat());
            }
        }
    }
    for boundaries in BOUNDARIES {
        compare(&texts, boundaries);
    }
}

/// Documentos mayores que el bufer de segmentacion.
#[test]
fn long_texts_with_boundaries_count_like_the_reference() {
    let mut state = 0x9e37_79b9_u32;
    let mut text = String::new();
    for _ in 0..6000 {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        text.push_str(PIECES[state as usize % PIECES.len()]);
    }
    for boundaries in BOUNDARIES {
        compare(std::slice::from_ref(&text), boundaries);
    }
}
