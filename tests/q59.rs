//! Correcciones autorizadas por Q59 sobre U1 y U2.

use std::io::{self, Read};

use zka_core::corpus::Profile;
use zka_core::import::{analyze, extract, EncodingChoice, InvalidPolicy, Limits, Options};

const OPTIONS: Options = Options {
    encoding: EncodingChoice::Automatic,
    invalid: InvalidPolicy::Reject,
    max_text_bytes: 1 << 24,
};

/// Hallazgo 1: lo que no cabe es `TooLarge`, sin culpar a un límite que nadie pidió.
#[test]
fn text_that_does_not_fit_is_always_too_large() {
    let options = Options {
        max_text_bytes: 2,
        ..OPTIONS
    };
    for marks in [8, 9, 30] {
        let text = format!("a{}", "\u{301}".repeat(marks));
        let error = extract(text.as_bytes(), &options).unwrap_err();
        assert_eq!(
            format!("{error:?}"),
            "TooLarge { max_text_bytes: 2 }",
            "{marks}"
        );
    }

    /// U+0301 sin fin.
    struct Endless(usize);
    impl Read for Endless {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            for byte in buffer.iter_mut() {
                *byte = "\u{301}".as_bytes()[self.0 % 2];
                self.0 += 1;
            }
            Ok(buffer.len())
        }
    }
    let error = extract(Endless(0), &options).unwrap_err();
    assert_eq!(format!("{error:?}"), "TooLarge { max_text_bytes: 2 }");
}

/// Hallazgo 4: el límite de grafema se mide en bytes del grafema en NFC, y es inclusivo.
#[test]
fn the_grapheme_limit_is_exact() {
    let analyzed = |text: &str, max_grapheme_bytes| {
        let limits = Limits {
            max_grapheme_bytes,
            max_entries: 100,
        };
        analyze(
            [(text.as_bytes(), OPTIONS)],
            &Profile::default(),
            &[],
            &limits,
        )
        .map(|analysis| analysis.counts.graphemes())
        .map_err(|error| format!("{:?}", error.cause))
    };
    assert_eq!(analyzed(&"\u{1100}".repeat(3), 9), Ok(1));
    assert_eq!(
        analyzed(&"\u{1100}".repeat(4), 9),
        Err("GraphemeTooLong { max_grapheme_bytes: 9 }".into())
    );
    // U+03B9 U+0308 U+0301 son 6 bytes de entrada y U+0390, 2 bytes en NFC.
    assert_eq!(analyzed("\u{3b9}\u{308}\u{301}", 2), Ok(1));
}
