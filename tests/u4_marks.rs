//! A1: limite de marcas (Q62). Valores de `docs/ENCARGO-U4A.md`.

use std::io::{self, Read};

use zka_core::import::{extract, EncodingChoice, ImportError, InvalidPolicy, Options};

/// U+0F73 repetido. Falla la lectura tras 1 MiB para que un limite que no se
/// activa sea un fallo de la prueba y no un proceso sin memoria.
struct Tibetan(usize);

impl Read for Tibetan {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.0 > 1 << 20 {
            return Err(io::Error::other("el limite no se activo"));
        }
        for byte in buffer.iter_mut() {
            *byte = "\u{f73}".as_bytes()[self.0 % 3];
            self.0 += 1;
        }
        Ok(buffer.len())
    }
}

fn options(max_text_bytes: usize) -> Options {
    Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Reject,
        max_text_bytes,
    }
}

#[test]
fn the_text_limit_stops_endless_marks_of_class_zero() {
    let found = extract(Tibetan(0), &options(2)).unwrap_err();
    assert!(
        matches!(found, ImportError::TooLarge { max_text_bytes: 2 }),
        "{found:?}"
    );
}
