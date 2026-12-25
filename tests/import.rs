//! Comportamiento observable de `import::extract`.

use std::io::{self, Read};

use zka_core::import::{
    extract, manual, Encoding, EncodingChoice, Extraction, InvalidPolicy, Options, Replaced,
};

/// Fuente que entrega como mucho `step` bytes por lectura y se interrumpe en medio.
struct Dripping<'a> {
    bytes: &'a [u8],
    step: usize,
    interrupted: bool,
}

impl Read for Dripping<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.interrupted = !self.interrupted;
        if self.interrupted {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let step = self.step.min(buffer.len());
        self.bytes.read(&mut buffer[..step])
    }
}

/// Extrae con todas las particiones de lectura y exige el mismo resultado.
fn extract_with(bytes: &[u8], encoding: EncodingChoice) -> Result<Extraction, String> {
    extract_under(InvalidPolicy::Reject, bytes, encoding)
}

fn extract_under(
    invalid: InvalidPolicy,
    bytes: &[u8],
    encoding: EncodingChoice,
) -> Result<Extraction, String> {
    let options = Options {
        encoding,
        invalid,
        max_text_bytes: 1 << 24,
    };
    let whole = extract(bytes, &options).map_err(|error| format!("{error:?}"));
    for step in 1..=5 {
        let source = Dripping {
            bytes,
            step,
            interrupted: false,
        };
        let dripped = extract(source, &options).map_err(|error| format!("{error:?}"));
        assert_eq!(dripped, whole, "lecturas de {step} bytes");
    }
    whole
}

fn automatic(bytes: &[u8]) -> Extraction {
    extract_with(bytes, EncodingChoice::Automatic).unwrap()
}

/// Un carácter de cada valor Unicode, separados para que NFC no los combine entre sí.
fn every_scalar() -> String {
    ('\0'..=char::MAX).flat_map(|c| [c, 'x']).collect()
}

/// Normalización base escrita aparte, para comparar.
fn base(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .nfc()
        .collect()
}

/// Q10 y Q12: UTF-8 por defecto y contenido literal en un solo segmento.
#[test]
fn utf8_is_read_literally_regardless_of_read_sizes() {
    let found = automatic("**Hola** ñ\r\n\te\u{301}\r😀".as_bytes());
    assert_eq!(found.segments, ["**Hola** ñ\n\t\u{e9}\n😀"]);
    assert_eq!(found.encoding, Encoding::Utf8);
    assert!(!found.had_byte_order_mark);
    assert_eq!(
        automatic(b"").segments,
        [""],
        "un archivo vacío es un documento"
    );
    let text = every_scalar();
    assert_eq!(automatic(text.as_bytes()).segments, [base(&text)]);
}

/// D-085: se retira una única marca inicial; U+FEFF interior es contenido.
#[test]
fn only_one_leading_utf8_mark_is_removed() {
    let found = automatic("\u{feff}\u{feff}a\u{feff}b".as_bytes());
    assert_eq!(found.segments, ["\u{feff}a\u{feff}b"]);
    assert!(found.had_byte_order_mark);
    assert_eq!(automatic("\u{feff}".as_bytes()).segments, [""]);
}

/// Mensaje de error con la codificación automática.
fn failure(bytes: &[u8], encoding: EncodingChoice) -> String {
    extract_with(bytes, encoding).unwrap_err()
}

/// Q12: lo inválido y lo truncado se rechazan, distinguidos y con su posición en el archivo.
#[test]
fn invalid_and_truncated_utf8_are_rejected_with_their_offset() {
    use EncodingChoice::Automatic;
    for (bytes, expected) in [
        (&b"ab\xFFcd"[..], "Invalid { encoding: Utf8, offset: 2 }"),
        (
            b"\xEF\xBB\xBFa\xC0\x80",
            "Invalid { encoding: Utf8, offset: 4 }",
        ),
        (b"a\xED\xA0\x80", "Invalid { encoding: Utf8, offset: 1 }"),
        (b"ab\xF0\x9F\x98", "Truncated { encoding: Utf8, offset: 2 }"),
        (b"\xEF\xBB", "Truncated { encoding: Utf8, offset: 0 }"),
    ] {
        assert_eq!(failure(bytes, Automatic), expected, "{bytes:x?}");
    }
    let mut late = "ñ".repeat(100_000).into_bytes();
    late.push(0x80);
    assert_eq!(
        failure(&late, Automatic),
        "Invalid { encoding: Utf8, offset: 200000 }"
    );
}

fn utf16(text: &str, to_bytes: fn(u16) -> [u8; 2]) -> Vec<u8> {
    text.encode_utf16().flat_map(to_bytes).collect()
}

/// Q12: UTF-16 por marca inicial o por elección explícita, en ambos órdenes.
#[test]
fn utf16_matches_utf8_for_every_scalar() {
    use Encoding::*;
    // La `x` evita que marca y NUL inicial formen el prefijo ambiguo `FF FE 00 00`.
    let text = format!("x{}", every_scalar());
    for (encoding, to_bytes) in [
        (Utf16Le, u16::to_le_bytes as fn(u16) -> [u8; 2]),
        (Utf16Be, u16::to_be_bytes),
    ] {
        let marked = automatic(&utf16(&format!("\u{feff}{text}"), to_bytes));
        assert_eq!(marked.segments, [base(&text)]);
        assert_eq!(
            (marked.encoding, marked.had_byte_order_mark),
            (encoding, true)
        );

        let choice = EncodingChoice::Explicit(encoding);
        let plain = extract_with(&utf16("a\u{f1}\r\n\u{feff}😀", to_bytes), choice).unwrap();
        assert_eq!(plain.segments, ["a\u{f1}\n\u{feff}😀"]);
        assert_eq!(
            (plain.encoding, plain.had_byte_order_mark),
            (encoding, false)
        );

        let redundant = extract_with(&utf16("\u{feff}\u{feff}a", to_bytes), choice).unwrap();
        assert_eq!(
            redundant.segments,
            ["\u{feff}a"],
            "solo se retira una marca"
        );
        assert!(redundant.had_byte_order_mark);
    }
}

#[test]
fn unpaired_surrogates_and_odd_lengths_are_rejected() {
    use Encoding::*;
    let little = EncodingChoice::Explicit(Utf16Le);
    let big = EncodingChoice::Explicit(Utf16Be);
    for (bytes, choice, expected) in [
        (
            &b"a\0\x00\xDCb\0"[..],
            little,
            "Invalid { encoding: Utf16Le, offset: 2 }",
        ),
        (
            b"a\0\x3D\xD8b\0",
            little,
            "Invalid { encoding: Utf16Le, offset: 2 }",
        ),
        (
            b"\0a\xD8\x3D\xD8\x3D",
            big,
            "Invalid { encoding: Utf16Be, offset: 2 }",
        ),
        (
            b"a\0\x3D\xD8",
            little,
            "Truncated { encoding: Utf16Le, offset: 2 }",
        ),
        (
            b"a\0\x3D\xD8\x00",
            little,
            "Truncated { encoding: Utf16Le, offset: 2 }",
        ),
        (
            b"\xFF\xFEa\0b",
            EncodingChoice::Automatic,
            "Truncated { encoding: Utf16Le, offset: 4 }",
        ),
    ] {
        assert_eq!(failure(bytes, choice), expected, "{bytes:x?}");
    }
}

/// Q12: Windows-1252 solo por elección explícita. Tabla obtenida del códec cp1252 de Python.
#[test]
fn windows_1252_matches_its_table_and_is_never_guessed() {
    let choice = EncodingChoice::Explicit(Encoding::Windows1252);
    let assigned = |b: &u8| ![0x81, 0x8D, 0x8F, 0x90, 0x9D].contains(b);
    let high: Vec<u8> = (0x80..=0xFF).filter(assigned).collect();
    let found = extract_with(&high, choice).unwrap();
    assert_eq!(found.segments, ["€‚ƒ„…†‡ˆ‰Š‹ŒŽ‘’“”•–—˜™š›œžŸ\u{a0}¡¢£¤¥¦§¨©ª«¬\u{ad}®¯°±²³´µ¶·¸¹º»¼½¾¿ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖ×ØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõö÷øùúûüýþÿ"]);
    assert_eq!(
        (found.encoding, found.had_byte_order_mark),
        (Encoding::Windows1252, false)
    );
    let ascii: Vec<u8> = (0..0x80).collect();
    let text = std::str::from_utf8(&ascii).unwrap();
    assert_eq!(extract_with(&ascii, choice).unwrap().segments, [base(text)]);
    assert_eq!(
        failure(b"a\xF1o", EncodingChoice::Automatic),
        "Invalid { encoding: Utf8, offset: 1 }",
        "no se cambia de codificación por fallar UTF-8"
    );
}

/// UTF-32 no se admite. `FF FE 00 00` también puede ser UTF-16 seguido de NUL: no se adivina.
#[test]
fn utf32_and_ambiguous_marks_are_not_guessed() {
    use EncodingChoice::*;
    assert_eq!(
        failure(b"\0\0\xFE\xFF\0\0\0a", Automatic),
        "UnsupportedUtf32"
    );
    assert_eq!(failure(b"\xFF\xFE\0\0a\0\0\0", Automatic), "AmbiguousMark");
    let little = extract_with(b"\xFF\xFE\0\0a\0", Explicit(Encoding::Utf16Le)).unwrap();
    assert_eq!(
        little.segments,
        ["\0a"],
        "la elección explícita resuelve la ambigüedad"
    );
}

/// Una marca que contradice la elección es un error, no una preferencia silenciosa.
#[test]
fn a_mark_contradicting_the_explicit_choice_is_rejected() {
    use Encoding::*;
    for (bytes, chosen, marked) in [
        (&b"\xFE\xFF\0a"[..], Utf16Le, Utf16Be),
        (b"\xFF\xFEa\0", Utf16Be, Utf16Le),
        (b"\xEF\xBB\xBFa", Windows1252, Utf8),
        (b"\xFF\xFEa\0", Utf8, Utf16Le),
    ] {
        assert_eq!(
            failure(bytes, EncodingChoice::Explicit(chosen)),
            format!("ContradictoryMark {{ chosen: {chosen:?}, marked: {marked:?} }}")
        );
    }
}

/// Ni un fallo de lectura ni el límite producen un resultado parcial o recortado.
#[test]
fn read_failures_and_the_size_limit_are_errors() {
    struct Failing;
    impl Read for Failing {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::PermissionDenied.into())
        }
    }
    let options = |max_text_bytes| Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Reject,
        max_text_bytes,
    };
    let source = b"abcdefgh".chain(Failing);
    assert_eq!(
        format!("{:?}", extract(source, &options(100)).unwrap_err()),
        "Read(Kind(PermissionDenied))"
    );
    assert_eq!(
        extract(&b"\xEF\xBB\xBFabcd"[..], &options(4))
            .unwrap()
            .segments,
        ["abcd"]
    );
    assert_eq!(
        format!("{:?}", extract(&b"abcde"[..], &options(4)).unwrap_err()),
        "TooLarge { max_text_bytes: 4 }"
    );
    // U+0958 ocupa 3 bytes y NFC lo convierte en dos caracteres de 3: el límite es del resultado.
    assert_eq!(
        format!(
            "{:?}",
            extract("\u{958}".as_bytes(), &options(5)).unwrap_err()
        ),
        "TooLarge { max_text_bytes: 5 }"
    );
    let shrinking = "\r\ne\u{301}";
    let fits = extract(shrinking.as_bytes(), &options(3)).unwrap();
    assert_eq!(
        fits.segments,
        ["\n\u{e9}"],
        "cinco bytes que normalizados son tres"
    );
    // El límite actúa sin leer una fuente interminable hasta el final.
    assert!(extract(io::repeat(b'a'), &options(1 << 20)).is_err());
}

/// Si hay varios motivos de rechazo, el error tampoco depende del tamaño de las lecturas.
#[test]
fn the_reported_error_does_not_depend_on_read_sizes() {
    let mut bytes = vec![b'a'; 1000];
    bytes.push(0xFF);
    let options = Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Reject,
        max_text_bytes: 10,
    };
    for step in [1, 7, 2000] {
        let source = Dripping {
            bytes: &bytes,
            step,
            interrupted: false,
        };
        assert_eq!(
            format!("{:?}", extract(source, &options).unwrap_err()),
            "TooLarge { max_text_bytes: 10 }"
        );
    }
}

fn repaired(bytes: &[u8], encoding: EncodingChoice) -> (String, Option<Replaced>) {
    let mut found = extract_under(InvalidPolicy::Replace, bytes, encoding).unwrap();
    (found.segments.remove(0), found.replaced)
}

/// Q55.5: con autorización, un U+FFFD por fragmento inválido, contado y localizado.
#[test]
fn authorized_repair_replaces_each_invalid_fragment_once() {
    use EncodingChoice::*;
    let some = |count, first_offset| {
        Some(Replaced {
            count,
            first_offset,
        })
    };
    for (bytes, choice, text, replaced) in [
        (&b"sano"[..], Automatic, "sano", None),
        ("ya \u{fffd}".as_bytes(), Automatic, "ya \u{fffd}", None),
        (
            b"a\xFFb\xC0\x80",
            Automatic,
            "a\u{fffd}b\u{fffd}\u{fffd}",
            some(3, 1),
        ),
        (b"a\xF0\x9F\x98b", Automatic, "a\u{fffd}b", some(1, 1)),
        (
            b"\xEF\xBB\xBFab\xF0\x9F",
            Automatic,
            "ab\u{fffd}",
            some(1, 5),
        ),
        (
            b"a\0\x3D\xD8b\0",
            Explicit(Encoding::Utf16Le),
            "a\u{fffd}b",
            some(1, 2),
        ),
        (
            b"\0a\xDC\x00\xD8\x3D",
            Explicit(Encoding::Utf16Be),
            "a\u{fffd}\u{fffd}",
            some(2, 2),
        ),
        (
            b"a\0b",
            Explicit(Encoding::Utf16Le),
            "a\u{fffd}",
            some(1, 2),
        ),
        (
            b"\x80\x81\x9D",
            Explicit(Encoding::Windows1252),
            "€\u{fffd}\u{fffd}",
            some(2, 1),
        ),
    ] {
        assert_eq!(
            repaired(bytes, choice),
            (text.into(), replaced),
            "{bytes:x?}"
        );
    }
    let contradictory = extract_under(
        InvalidPolicy::Replace,
        b"\xFF\xFEa\0",
        Explicit(Encoding::Utf16Be),
    );
    assert!(
        contradictory.is_err(),
        "reparar no autoriza a cambiar de codificación"
    );
}

/// La sustitución coincide con la de la biblioteca estándar para cualquier entrada.
#[test]
fn repair_matches_the_standard_library_on_arbitrary_bytes() {
    let interesting = [
        0x00, b'a', 0x80, 0x9F, 0xBF, 0xC2, 0xD8, 0xDC, 0xE0, 0xED, 0xF0, 0xF4, 0xFF,
    ];
    let mut state = 20_261_225_u64;
    for _ in 0..5_000 {
        let bytes: Vec<u8> = (0..12)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                interesting[(state >> 33) as usize % interesting.len()]
            })
            .collect();
        let with_x = [b"x".as_slice(), &bytes].concat();
        let expected = String::from_utf8_lossy(&with_x).into_owned();
        assert_eq!(
            repaired(&with_x, EncodingChoice::Automatic).0,
            base(&expected),
            "{bytes:x?}"
        );
        let units = [0x78]
            .into_iter()
            .chain(bytes.chunks(2).map(|b| u16::from_be_bytes([b[0], b[1]])));
        let expected: String = char::decode_utf16(units)
            .map(|r| r.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect();
        let with_x = [b"\0x".as_slice(), &bytes].concat();
        let choice = EncodingChoice::Explicit(Encoding::Utf16Be);
        assert_eq!(repaired(&with_x, choice).0, base(&expected), "{bytes:x?}");
    }
}

/// Q55.6: los invisibles se cuentan y se conservan.
#[test]
fn invisible_characters_are_reported_and_kept() {
    let text = "a\tb\r\n c\u{a0}\u{200b}\u{200b}\u{feff}\u{ad}\u{202e}\0\u{3000}";
    let found = automatic(text.as_bytes());
    assert_eq!(found.segments, [base(text)]);
    let expected = [
        ('\0', 1),
        ('\u{a0}', 1),
        ('\u{ad}', 1),
        ('\u{200b}', 2),
        ('\u{202e}', 1),
        ('\u{3000}', 1),
        ('\u{feff}', 1),
    ];
    assert_eq!(
        found.invisible,
        expected.into(),
        "ni espacio, ni tabulación, ni LF"
    );
    assert!(automatic("**Hola** ñ 한 \u{601}".as_bytes())
        .invisible
        .is_empty());
}

/// Q55.1: el mismo texto escrito a mano o leído de un archivo da los mismos segmentos.
#[test]
fn manual_text_matches_the_same_text_read_from_a_file() {
    let text = "\u{feff}\u{feff}e\u{301}\r\n\u{200b}";
    let typed = manual(&[text]).unwrap();
    let read = automatic(text.as_bytes());
    assert_eq!(typed.segments, read.segments);
    assert_eq!(typed.segments, ["\u{feff}\u{e9}\n\u{200b}"]);
    assert!(typed.had_byte_order_mark && read.had_byte_order_mark);
    assert_eq!(typed.invisible, read.invisible);
    assert_eq!(typed.invisible, [('\u{200b}', 1), ('\u{feff}', 1)].into());

    let several = manual(&["e", "\u{301}", "", "\u{feff}x\r", "\n"]).unwrap();
    assert_eq!(
        several.segments,
        ["e", "\u{301}", "", "\u{feff}x\n", "\n"],
        "límites reales"
    );
    assert!(!several.had_byte_order_mark);
    assert_eq!(manual(&[""]).unwrap().segments, [""]);
    assert_eq!(format!("{:?}", manual(&[]).unwrap_err()), "NoSegments");
}

/// Un carácter de cada grupo del catálogo de invisibles, y vecinos visibles.
#[test]
fn the_invisible_catalogue_covers_each_group() {
    let invisible = "\u{1}\u{7f}\u{85}\u{34f}\u{61c}\u{115f}\u{1160}\u{1680}\u{17b4}\u{180b}\u{180e}\
        \u{2002}\u{200e}\u{2028}\u{2029}\u{202f}\u{205f}\u{2060}\u{2066}\u{206f}\u{3164}\u{fe00}\u{fe0f}\
        \u{ffa0}\u{fff9}\u{1bca0}\u{1d173}\u{e0001}\u{e007f}\u{e01ef}";
    let expected = invisible.chars().map(|c| (c, 1)).collect();
    assert_eq!(manual(&[invisible]).unwrap().invisible, expected);
    let visible =
        "~\u{a1}\u{ac}\u{ae}\u{1100}\u{2010}\u{2030}\u{3001}\u{fe10}\u{fffc}\u{fffd}\u{600}";
    assert!(manual(&[visible]).unwrap().invisible.is_empty());
}
