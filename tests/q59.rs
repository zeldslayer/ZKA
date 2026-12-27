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

/// Q55.5 en UTF-16, escrito aparte: la biblioteca estándar decodifica las unidades
/// completas; el byte suelto final es otro fragmento, salvo tras un sustituto alto,
/// que ya es inválido y forma con él uno solo. Devuelve el texto y los fragmentos.
fn utf16_oracle(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> (String, u64) {
    let (pairs, remainder) = bytes.as_chunks::<2>();
    let loose = !remainder.is_empty();
    let units: Vec<u16> = pairs.iter().map(|pair| unit(*pair)).collect();
    let (mut text, mut fragments) = (String::new(), 0);
    for decoded in char::decode_utf16(units.iter().copied()) {
        fragments += u64::from(decoded.is_err());
        text.push(decoded.unwrap_or('\u{fffd}'));
    }
    if loose && !matches!(units.last(), Some(0xD800..=0xDBFF)) {
        fragments += 1;
        text.push('\u{fffd}');
    }
    (text, fragments)
}

/// Q55.5 en Windows-1252: solo cinco bytes son inválidos. La tabla de los demás
/// se comprueba en `windows_1252_matches_its_table_and_is_never_guessed`.
fn windows_1252_oracle(bytes: &[u8]) -> (String, u64) {
    let (mut text, mut fragments) = (String::new(), 0);
    for &byte in bytes {
        text.push(match byte {
            0x81 | 0x8D | 0x8F | 0x90 | 0x9D => {
                fragments += 1;
                '\u{fffd}'
            }
            0x80 => '€',
            0x91 => '\u{2018}',
            0x9F => 'Ÿ',
            other => char::from(other),
        });
    }
    (text, fragments)
}

/// Hallazgo 5: la reparación en UTF-16 LE y BE, longitudes pares e impares, y en
/// Windows-1252.
#[test]
fn repair_follows_the_rule_on_arbitrary_bytes() {
    use unicode_normalization::UnicodeNormalization;
    use zka_core::import::Encoding;

    // Sin CR ni caracteres que NFC pueda cambiar salvo los que normaliza el oráculo.
    let interesting = [
        0x00, b'a', 0x80, 0x81, 0x8D, 0x8F, 0x90, 0x91, 0x9D, 0x9F, 0xD8, 0xDB, 0xDC, 0xDF, 0xFF,
    ];
    let mut state = 20_261_227_u64;
    let mut random = move |below: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as usize % below
    };
    for _ in 0..5_000 {
        let length = random(12);
        let bytes: Vec<u8> = (0..length)
            .map(|_| interesting[random(interesting.len())])
            .collect();
        for (encoding, prefix) in [
            (Encoding::Utf16Le, &b"x\\0"[..]),
            (Encoding::Utf16Be, b"\\0x"),
            (Encoding::Windows1252, b"x"),
        ] {
            // La `x` evita que la entrada empiece por una marca.
            let source = [prefix, &bytes].concat();
            let (text, fragments) = match encoding {
                Encoding::Utf16Le => utf16_oracle(&source, u16::from_le_bytes),
                Encoding::Utf16Be => utf16_oracle(&source, u16::from_be_bytes),
                _ => windows_1252_oracle(&source),
            };
            let options = Options {
                encoding: EncodingChoice::Explicit(encoding),
                invalid: InvalidPolicy::Replace,
                ..OPTIONS
            };
            let found = extract(source.as_slice(), &options).unwrap();
            assert_eq!(
                found.segments,
                [text.nfc().collect::<String>()],
                "{encoding} {bytes:x?}"
            );
            assert_eq!(
                found.replaced.map_or(0, |replaced| replaced.count),
                fragments,
                "{encoding} {bytes:x?}"
            );
        }
    }
}

/// Hallazgo 6: el fallo de un análisis se muestra como los demás errores.
#[test]
fn an_analysis_error_names_the_document_and_keeps_its_source() {
    let sources: [&[u8]; 2] = [b"bien", b"ma\xFFl"];
    let limits = Limits {
        max_grapheme_bytes: 9,
        max_entries: 100,
    };
    let error = analyze(
        sources.map(|source| (source, OPTIONS)),
        &Profile::default(),
        &[],
        &limits,
    )
    .unwrap_err();
    let error: &dyn std::error::Error = &error;
    assert_eq!(
        error.to_string(),
        "documento n.º 2: secuencia no válida en UTF-8 (byte 2)"
    );
    let source = error.source().expect("conserva la causa");
    assert_eq!(source.to_string(), "secuencia no válida en UTF-8 (byte 2)");
}

/// Hallazgo 7: el blanco braille y los controles de formato egipcios no tienen trazo.
#[test]
fn braille_blank_and_egyptian_format_controls_are_invisible() {
    use zka_core::import::manual;
    let egyptian: String = ('\u{13430}'..='\u{1343f}').collect();
    let invisible = format!("\u{2800}{egyptian}");
    let expected = invisible.chars().map(|c| (c, 1)).collect();
    assert_eq!(manual(&[&invisible]).unwrap().invisible, expected);
    let neighbours = "\u{27ff}\u{2801}\u{1342f}\u{13440}";
    assert!(manual(&[neighbours]).unwrap().invisible.is_empty());
}
