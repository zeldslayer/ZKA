//! Comportamiento observable de `corpus::process`.

use zka_core::corpus::{process, Action, Document, Profile, ProfileError};

/// Procesa un documento por elemento, con un único segmento.
fn runs(texts: &[&str]) -> Vec<Vec<Vec<String>>> {
    let documents: Vec<_> = texts
        .iter()
        .map(|t| Document::from_segments([*t]))
        .collect();
    process(&documents, &Profile::default())
        .documents()
        .to_vec()
}

/// D-012, D-085: NFC y grafemas extendidos, sin alterar caso, acentos ni espacios.
#[test]
fn canonical_equivalents_become_the_same_graphemes_and_distinctions_survive() {
    assert_eq!(runs(&["\u{e9}"]), [[["\u{e9}"]]]);
    assert_eq!(runs(&["e\u{301}"]), [[["\u{e9}"]]], "e + acento combinante");
    assert_eq!(
        runs(&["eE\u{e9} \t\u{a0}"]),
        [[["e", "E", "\u{e9}", " ", "\t", "\u{a0}"]]]
    );
    assert_eq!(
        runs(&["\u{1112}\u{1161}\u{11ab}"]),
        [[["\u{d55c}"]]],
        "Hangul conjoining"
    );
    assert_eq!(
        runs(&["\u{1f1f5}\u{1f1ea}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}"]),
        [[[
            "\u{1f1f5}\u{1f1ea}",
            "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}"
        ]]],
        "bandera y secuencia ZWJ"
    );
    assert_eq!(
        runs(&["\u{fb01}"]),
        [[["\u{fb01}"]]],
        "NFC no es NFKC: la ligadura se conserva"
    );
    assert_eq!(
        runs(&["a\u{feff}b"])[0][0].concat(),
        "a\u{feff}b",
        "U+FEFF interior se conserva"
    );
}

/// D-085: CRLF y CR pasan a LF; ningún otro separador cambia.
#[test]
fn line_endings_are_normalized_to_a_single_line_feed() {
    assert_eq!(
        runs(&["a\r\nb\rc\nd"]),
        [[["a", "\n", "b", "\n", "c", "\n", "d"]]]
    );
    assert_eq!(runs(&["\r\r\n\n"]), [[["\n", "\n", "\n"]]], "CR, CRLF, LF");
    assert_eq!(
        runs(&["a\u{2028}b\u{85}"]),
        [[["a", "\u{2028}", "b", "\u{85}"]]]
    );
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
    let processed = process(&documents, &Profile::default());
    let actual = processed.documents();
    assert_eq!(
        actual.len(),
        4,
        "un documento vacío sigue siendo un documento"
    );
    assert_eq!(actual[0], [["a", "b"], ["c", "d"]]);
    assert!(actual[1].is_empty());
    assert_eq!(actual[2], [["e"], ["\u{301}"]]);
    assert_eq!(actual[3], [["x", "\n"], ["\n", "y"]]);
}

/// Procesa un texto con las reglas indicadas y une los grafemas con `·` para leerlos mejor.
fn with_rules(text: &str, rules: &[(&str, Action)]) -> Vec<String> {
    let profile = Profile::new(rules.iter().copied()).unwrap();
    let processed = process(&[Document::from_segments([text])], &profile);
    processed.documents()[0]
        .iter()
        .map(|run| run.join("·"))
        .collect()
}

/// ACCEPTANCE V1 (D-083): `a,b` con cada tratamiento de la coma.
#[test]
fn comma_is_preserved_removed_or_turned_into_a_boundary() {
    use Action::*;
    assert_eq!(with_rules("a,b", &[(",", Preserve)]), ["a·,·b"]);
    assert_eq!(with_rules("a,b", &[(",", Remove)]), ["a·b"]);
    assert_eq!(with_rules("a,b", &[(",", Boundary)]), ["a", "b"]);
    assert_eq!(
        with_rules(",,a,,b,", &[(",", Boundary)]),
        ["a", "b"],
        "sin tramos vacíos"
    );
    assert!(with_rules(",,", &[(",", Remove)]).is_empty());
    assert_eq!(
        with_rules("a,;b", &[(",", Remove), (";", Boundary)]),
        ["a", "b"]
    );
}

/// Q11: tras Remove se reaplica NFC y se segmenta de nuevo; Boundary nunca une.
#[test]
fn removal_recomposes_each_run_and_boundary_does_not() {
    use Action::*;
    assert_eq!(with_rules("e\n\u{301}", &[("\n", Remove)]), ["\u{e9}"]);
    assert_eq!(
        with_rules("e\n\u{301}", &[("\n", Boundary)]),
        ["e", "\u{301}"]
    );
    assert_eq!(
        with_rules("\u{1f1f5},\u{1f1ea}", &[(",", Remove)]),
        ["\u{1f1f5}\u{1f1ea}"]
    );
    assert_eq!(
        with_rules("\u{1f1f5},\u{1f1ea}", &[(",", Boundary)]),
        ["\u{1f1f5}", "\u{1f1ea}"]
    );
}

/// Q11: las reglas se aplican una sola vez, sobre los grafemas originales.
#[test]
fn rules_are_not_applied_to_graphemes_created_by_removal() {
    use Action::*;
    let rules = [("\n", Remove), ("\u{e9}", Remove)];
    assert_eq!(
        with_rules("e\n\u{301}", &rules),
        ["\u{e9}"],
        "la é nace del filtro"
    );
    assert_eq!(
        with_rules("x\u{e9}y", &rules),
        ["x·y"],
        "la é original sí se elimina"
    );
}

/// La clave de una regla se normaliza como el texto y debe ser un único grafema.
#[test]
fn profile_keys_are_normalized_and_validated() {
    use Action::*;
    assert_eq!(with_rules("x\u{e9}y", &[("e\u{301}", Remove)]), ["x·y"]);
    assert_eq!(with_rules("a\r\nb", &[("\r\n", Boundary)]), ["a", "b"]);
    for invalid in ["", "ab"] {
        assert_eq!(
            Profile::new([(invalid, Remove)]),
            Err(ProfileError::NotASingleGrapheme(invalid.into()))
        );
    }
    assert_eq!(
        Profile::new([("\u{e9}", Remove), ("e\u{301}", Boundary)]),
        Err(ProfileError::ConflictingRules("\u{e9}".into()))
    );
    assert!(Profile::new([("\u{e9}", Remove), ("e\u{301}", Remove)]).is_ok());
}

/// D-012: grafemas extendidos, no los antiguos, con la regla GB9c de Unicode 18.
#[test]
fn extended_clusters_follow_unicode_18() {
    assert_eq!(unicode_normalization::UNICODE_VERSION, (18, 0, 0));
    assert_eq!(unicode_segmentation::UNICODE_VERSION, (18, 0, 0));
    assert_eq!(
        runs(&["\u{915}\u{93f}"]),
        [[["\u{915}\u{93f}"]]],
        "marca espaciadora"
    );
    assert_eq!(
        runs(&["\u{94d}\u{915}"]),
        [[["\u{94d}\u{915}"]]],
        "virama inicial: Unicode 17 lo separaba"
    );
}
