//! Correcciones autorizadas por Q59 sobre U1 y U2.

use std::io::{self, Read};

use zka_core::import::{extract, EncodingChoice, InvalidPolicy, Options};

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
