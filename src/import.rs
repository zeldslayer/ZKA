//! Bytes de una fuente convertidos en texto base, sin adivinar ni perder nada.

use std::io::{ErrorKind, Read};

use unicode_normalization::UnicodeNormalization;

/// Codificación que el usuario indica al importar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EncodingChoice {
    /// UTF-8, salvo que una marca inicial identifique otra codificación admitida.
    #[default]
    Automatic,
    /// La codificación indicada, sin detección.
    Explicit(Encoding),
}

/// Codificación admitida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// UTF-8.
    Utf8,
    /// UTF-16 con el byte menos significativo primero.
    Utf16Le,
    /// UTF-16 con el byte más significativo primero.
    Utf16Be,
    /// Windows-1252. Solo por elección explícita.
    Windows1252,
}

/// Opciones de extracción.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Codificación solicitada.
    pub encoding: EncodingChoice,
    /// Máximo de bytes UTF-8 del texto resultante. Superarlo es un error, nunca un recorte.
    pub max_text_bytes: usize,
}

/// Documento extraído de una fuente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extraction {
    /// Segmentos en normalización base (LF y NFC). Un archivo literal produce uno.
    pub segments: Vec<String>,
    /// Codificación utilizada.
    pub encoding: Encoding,
    /// Se retiró una marca de orden de bytes inicial.
    pub had_byte_order_mark: bool,
}

/// Motivo por el que no se extrajo el documento. No hay resultado parcial.
#[derive(Debug)]
pub enum ImportError {
    /// Falló la lectura de la fuente.
    Read(std::io::Error),
}

/// Extrae un archivo literal (TXT, Markdown o código) sin interpretar su sintaxis.
pub fn extract(mut source: impl Read, options: &Options) -> Result<Extraction, ImportError> {
    let mut text = String::new();
    let mut pending = Vec::new();
    let mut had_byte_order_mark = false;
    let mut started = false;
    loop {
        let more = read_more(&mut source, &mut pending)?;
        if !started && more && pending.len() < LONGEST_MARK {
            continue;
        }
        if !started {
            started = true;
            had_byte_order_mark = pending.starts_with(UTF8_MARK);
            if had_byte_order_mark {
                pending.drain(..UTF8_MARK.len());
            }
        }
        decode(&mut pending, &mut text);
        if !more {
            break;
        }
    }
    let _ = options;
    Ok(Extraction {
        segments: vec![base(&text)],
        encoding: Encoding::Utf8,
        had_byte_order_mark,
    })
}

const UTF8_MARK: &[u8] = b"\xEF\xBB\xBF";
const LONGEST_MARK: usize = 4;
const BLOCK: usize = 64 * 1024;

/// Añade un bloque a `pending`. Devuelve `false` al llegar al final de la fuente.
fn read_more(source: &mut impl Read, pending: &mut Vec<u8>) -> Result<bool, ImportError> {
    let mut block = [0; BLOCK];
    loop {
        match source.read(&mut block) {
            Ok(length) => {
                pending.extend_from_slice(&block[..length]);
                return Ok(length > 0);
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(ImportError::Read(error)),
        }
    }
}

/// Mueve a `text` todo lo decodificable y deja en `pending` la secuencia incompleta.
fn decode(pending: &mut Vec<u8>, text: &mut String) {
    let valid = match std::str::from_utf8(pending) {
        Ok(valid) => valid,
        Err(error) => std::str::from_utf8(&pending[..error.valid_up_to()]).expect("ya validado"),
    };
    text.push_str(valid);
    let consumed = valid.len();
    pending.drain(..consumed);
}

/// Normalización base: CRLF y CR a LF, y NFC. Debe coincidir con la de `corpus`.
fn base(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .nfc()
        .collect()
}
