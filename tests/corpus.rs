//! Comportamiento observable de `corpus::process`.

use zka_core::corpus::{process, Document};

/// Procesa un documento por elemento, con un único segmento.
fn runs(texts: &[&str]) -> Vec<Vec<Vec<String>>> {
    let documents: Vec<_> = texts.iter().map(|t| Document::from_segments([*t])).collect();
    process(&documents).documents().to_vec()
}

/// D-012, D-085: NFC y grafemas extendidos, sin alterar caso, acentos ni espacios.
#[test]
fn canonical_equivalents_become_the_same_graphemes_and_distinctions_survive() {
    assert_eq!(runs(&["\u{e9}"]), [[["\u{e9}"]]]);
    assert_eq!(runs(&["e\u{301}"]), [[["\u{e9}"]]], "e + acento combinante");
    assert_eq!(runs(&["eE\u{e9} \t\u{a0}"]), [[["e", "E", "\u{e9}", " ", "\t", "\u{a0}"]]]);
    assert_eq!(runs(&["\u{1112}\u{1161}\u{11ab}"]), [[["\u{d55c}"]]], "Hangul conjoining");
    assert_eq!(
        runs(&["\u{1f1f5}\u{1f1ea}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}"]),
        [[["\u{1f1f5}\u{1f1ea}", "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}"]]],
        "bandera y secuencia ZWJ"
    );
    assert_eq!(runs(&["\u{fb01}"]), [[["\u{fb01}"]]], "NFC no es NFKC: la ligadura se conserva");
    assert_eq!(runs(&["a\u{feff}b"])[0][0].concat(), "a\u{feff}b", "U+FEFF interior se conserva");
}

/// D-085: CRLF y CR pasan a LF; ningún otro separador cambia.
#[test]
fn line_endings_are_normalized_to_a_single_line_feed() {
    assert_eq!(runs(&["a\r\nb\rc\nd"]), [[["a", "\n", "b", "\n", "c", "\n", "d"]]]);
    assert_eq!(runs(&["\r\r\n\n"]), [[["\n", "\n", "\n"]]], "CR, CRLF, LF");
    assert_eq!(runs(&["a\u{2028}b\u{85}"]), [[["a", "\u{2028}", "b", "\u{85}"]]]);
}

/// D-015, D-083: documentos y segmentos son límites, incluso ante marcas combinantes o CRLF partido.
#[test]
fn documents_and_segments_never_merge() {
    let documents = [
        Document::from_segments(["ab", "", "cd"]),
        Document::from_segments(Vec::<String>::new()),
        Document::from_segments(["e", "\u{301}"]),
        Document::from_segments(["x\r", "\ny"]),
    ];
    let processed = process(&documents);
    let actual = processed.documents();
    assert_eq!(actual.len(), 4, "un documento vacío sigue siendo un documento");
    assert_eq!(actual[0], [["a", "b"], ["c", "d"]]);
    assert!(actual[1].is_empty());
    assert_eq!(actual[2], [["e"], ["\u{301}"]]);
    assert_eq!(actual[3], [["x", "\n"], ["\n", "y"]]);
}
