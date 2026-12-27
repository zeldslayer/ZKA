//! B2: transformaciones registradas al importar (D-085).

use zka_core::corpus::Profile;
use zka_core::import::{analyze, extract, manual, EncodingChoice, InvalidPolicy, Limits, Options};

const OPTIONS: Options = Options {
    encoding: EncodingChoice::Automatic,
    invalid: InvalidPolicy::Reject,
    max_text_bytes: 1 << 24,
};
const LIMITS: Limits = Limits {
    max_grapheme_bytes: 1 << 16,
    max_entries: 1 << 20,
};

/// Texto, saltos cambiados, composición cambiada.
const TABLE: [(&str, bool, bool); 8] = [
    ("aé\n", false, false),
    ("a\r\n", true, false),
    ("a\r", true, false),
    ("e\u{301}", false, true),
    ("\u{212b}", false, true),
    ("a\u{301}\u{323}", false, true),
    ("x\u{323}\u{301}", false, false),
    ("\u{1100}\u{1161}\r", true, true),
];

#[test]
fn line_ending_changes_are_recorded() {
    for (text, expected, _) in TABLE {
        let extracted = extract(text.as_bytes(), &OPTIONS).unwrap();
        assert_eq!(extracted.line_endings_changed, expected, "{text:?}");
        let typed = manual(&[text]).unwrap();
        assert_eq!(typed.line_endings_changed, expected, "{text:?}");
        let analysis = analyze(
            [(text.as_bytes(), OPTIONS)],
            &Profile::default(),
            &[],
            &LIMITS,
        )
        .unwrap();
        let report = &analysis.documents[0];
        assert_eq!(report.line_endings_changed, expected, "{text:?}");
    }
    // En texto manual se combinan todos los segmentos.
    assert!(manual(&["a", "\r", "b"]).unwrap().line_endings_changed);
}
