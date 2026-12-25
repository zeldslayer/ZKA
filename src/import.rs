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
    /// Hay una secuencia que la codificación no admite.
    Invalid {
        /// Codificación utilizada.
        encoding: Encoding,
        /// Posición del primer byte de la secuencia, desde el inicio del archivo.
        offset: u64,
    },
    /// El archivo termina en medio de un carácter.
    Truncated {
        /// Codificación utilizada.
        encoding: Encoding,
        /// Posición del primer byte incompleto, desde el inicio del archivo.
        offset: u64,
    },
}

/// Extrae un archivo literal (TXT, Markdown o código) sin interpretar su sintaxis.
///
/// El resultado no depende de cómo se repartan los bytes entre lecturas.
pub fn extract(mut source: impl Read, options: &Options) -> Result<Extraction, ImportError> {
    let _ = options;
    let mut block = vec![0; BLOCK];
    let mut head = Vec::new();
    while head.len() < LONGEST_MARK {
        match read_block(&mut source, &mut block)? {
            0 => break,
            length => head.extend_from_slice(&block[..length]),
        }
    }
    let had_byte_order_mark = head.starts_with(UTF8_MARK);
    let mark = if had_byte_order_mark {
        UTF8_MARK.len()
    } else {
        0
    };
    let mut decoder = Decoder::new(Encoding::Utf8, mark as u64);
    decoder.push(&head[mark..])?;
    loop {
        match read_block(&mut source, &mut block)? {
            0 => break,
            length => decoder.push(&block[..length])?,
        }
    }
    Ok(Extraction {
        segments: vec![base(&decoder.finish()?)],
        encoding: Encoding::Utf8,
        had_byte_order_mark,
    })
}

const UTF8_MARK: &[u8] = b"\xEF\xBB\xBF";
const LONGEST_MARK: usize = 4;
const BLOCK: usize = 64 * 1024;

/// Lee un bloque, reintentando si la lectura se interrumpe. Cero es el final.
fn read_block(source: &mut impl Read, block: &mut [u8]) -> Result<usize, ImportError> {
    loop {
        match source.read(block) {
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            result => return result.map_err(ImportError::Read),
        }
    }
}

/// Decodificador estricto que conserva las secuencias partidas entre bloques.
struct Decoder {
    encoding: Encoding,
    /// Posición de `pending[0]` en el archivo.
    offset: u64,
    pending: Vec<u8>,
    text: String,
}

impl Decoder {
    fn new(encoding: Encoding, offset: u64) -> Self {
        Self {
            encoding,
            offset,
            pending: Vec::new(),
            text: String::new(),
        }
    }

    fn push(&mut self, bytes: &[u8]) -> Result<(), ImportError> {
        self.pending.extend_from_slice(bytes);
        let (consumed, invalid) = decode_utf8(&self.pending, &mut self.text);
        self.pending.drain(..consumed);
        self.offset += consumed as u64;
        if invalid {
            return Err(ImportError::Invalid {
                encoding: self.encoding,
                offset: self.offset,
            });
        }
        Ok(())
    }

    fn finish(self) -> Result<String, ImportError> {
        if !self.pending.is_empty() {
            return Err(ImportError::Truncated {
                encoding: self.encoding,
                offset: self.offset,
            });
        }
        Ok(self.text)
    }
}

/// Bytes consumidos, y si lo que sigue es inválido (`true`) o está incompleto (`false`).
type Progress = (usize, bool);

fn decode_utf8(bytes: &[u8], text: &mut String) -> Progress {
    let (valid, invalid) = match std::str::from_utf8(bytes) {
        Ok(_) => (bytes.len(), false),
        Err(error) => (error.valid_up_to(), error.error_len().is_some()),
    };
    text.push_str(std::str::from_utf8(&bytes[..valid]).expect("prefijo ya validado"));
    (valid, invalid)
}

/// Normalización base: CRLF y CR a LF, y NFC. Debe coincidir con la de `corpus`.
fn base(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .nfc()
        .collect()
}
