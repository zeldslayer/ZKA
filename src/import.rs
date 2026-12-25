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

impl std::fmt::Display for Encoding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Utf8 => "UTF-8",
            Self::Utf16Le => "UTF-16 LE",
            Self::Utf16Be => "UTF-16 BE",
            Self::Windows1252 => "Windows-1252",
        })
    }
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
    /// El archivo es UTF-32, que no se admite.
    UnsupportedUtf32,
    /// La marca `FF FE 00 00` puede ser UTF-32 o UTF-16 seguido de NUL.
    AmbiguousMark,
    /// La marca inicial identifica una codificación distinta de la elegida.
    ContradictoryMark {
        /// Codificación elegida.
        chosen: Encoding,
        /// Codificación que indica la marca.
        marked: Encoding,
    },
    /// El texto supera el límite solicitado.
    TooLarge {
        /// Límite solicitado.
        max_text_bytes: usize,
    },
    /// El archivo termina en medio de un carácter.
    Truncated {
        /// Codificación utilizada.
        encoding: Encoding,
        /// Posición del primer byte incompleto, desde el inicio del archivo.
        offset: u64,
    },
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read(error) => write!(f, "no se pudo leer la fuente: {error}"),
            Self::Invalid { encoding, offset } => {
                write!(f, "secuencia no válida en {encoding} (byte {offset})")
            }
            Self::Truncated { encoding, offset } => {
                write!(
                    f,
                    "carácter incompleto al final en {encoding} (byte {offset})"
                )
            }
            Self::UnsupportedUtf32 => f.write_str("UTF-32 no se admite"),
            Self::AmbiguousMark => {
                f.write_str("la marca inicial puede ser UTF-32 o UTF-16 LE; indica la codificación")
            }
            Self::ContradictoryMark { chosen, marked } => {
                write!(
                    f,
                    "se eligió {chosen}, pero la marca inicial indica {marked}"
                )
            }
            Self::TooLarge { max_text_bytes } => {
                write!(f, "el texto supera el límite de {max_text_bytes} bytes")
            }
        }
    }
}

impl std::error::Error for ImportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read(error) => Some(error),
            _ => None,
        }
    }
}

/// Extrae un archivo literal (TXT, Markdown o código) sin interpretar su sintaxis.
///
/// El resultado no depende de cómo se repartan los bytes entre lecturas.
pub fn extract(mut source: impl Read, options: &Options) -> Result<Extraction, ImportError> {
    let mut block = vec![0; BLOCK];
    let mut head = Vec::new();
    while head.len() < LONGEST_MARK {
        match read_block(&mut source, &mut block)? {
            0 => break,
            length => head.extend_from_slice(&block[..length]),
        }
    }
    let (encoding, mark) = identify(&head, options.encoding)?;
    let mut decoder = Decoder::new(encoding, mark as u64, options.max_text_bytes);
    decoder.push(&head[mark..])?;
    loop {
        match read_block(&mut source, &mut block)? {
            0 => break,
            length => decoder.push(&block[..length])?,
        }
    }
    let text = base(&decoder.finish()?);
    if text.len() > options.max_text_bytes {
        return Err(ImportError::TooLarge {
            max_text_bytes: options.max_text_bytes,
        });
    }
    Ok(Extraction {
        segments: vec![text],
        encoding,
        had_byte_order_mark: mark > 0,
    })
}

/// Marcas de orden de bytes que identifican una codificación admitida.
const MARKS: [(&[u8], Encoding); 3] = [
    (b"\xEF\xBB\xBF", Encoding::Utf8),
    (b"\xFF\xFE", Encoding::Utf16Le),
    (b"\xFE\xFF", Encoding::Utf16Be),
];
const LONGEST_MARK: usize = 4;
const BLOCK: usize = 64 * 1024;

/// Un texto nunca ocupa más de ocho veces lo que ocupa normalizado: cada carácter
/// canónico viene como mucho de 4 bytes, y uno compuesto (2 bytes o más) reúne
/// como mucho cuatro. Permite rechazar pronto sin rechazar textos que caben.
const MAX_SHRINKAGE: usize = 8;

/// Codificación que se usará y longitud de la marca inicial que hay que retirar.
fn identify(head: &[u8], choice: EncodingChoice) -> Result<(Encoding, usize), ImportError> {
    let marked = MARKS.iter().find(|(mark, _)| head.starts_with(mark));
    match (choice, marked) {
        (EncodingChoice::Automatic, _) if head.starts_with(b"\0\0\xFE\xFF") => {
            Err(ImportError::UnsupportedUtf32)
        }
        (EncodingChoice::Automatic, _) if head.starts_with(b"\xFF\xFE\0\0") => {
            Err(ImportError::AmbiguousMark)
        }
        (EncodingChoice::Automatic, None) => Ok((Encoding::Utf8, 0)),
        (EncodingChoice::Automatic, Some((mark, encoding))) => Ok((*encoding, mark.len())),
        (EncodingChoice::Explicit(chosen), None) => Ok((chosen, 0)),
        (EncodingChoice::Explicit(chosen), Some((mark, marked))) if chosen == *marked => {
            Ok((chosen, mark.len()))
        }
        (EncodingChoice::Explicit(chosen), Some((_, marked))) => {
            Err(ImportError::ContradictoryMark {
                chosen,
                marked: *marked,
            })
        }
    }
}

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
    max_text_bytes: usize,
}

impl Decoder {
    fn new(encoding: Encoding, offset: u64, max_text_bytes: usize) -> Self {
        Self {
            encoding,
            offset,
            pending: Vec::new(),
            text: String::new(),
            max_text_bytes,
        }
    }

    fn push(&mut self, bytes: &[u8]) -> Result<(), ImportError> {
        self.pending.extend_from_slice(bytes);
        let (consumed, invalid) = match self.encoding {
            Encoding::Utf8 => decode_utf8(&self.pending, &mut self.text),
            Encoding::Utf16Le => decode_utf16(&self.pending, &mut self.text, u16::from_le_bytes),
            Encoding::Utf16Be => decode_utf16(&self.pending, &mut self.text, u16::from_be_bytes),
            Encoding::Windows1252 => decode_windows_1252(&self.pending, &mut self.text),
        };
        self.pending.drain(..consumed);
        self.offset += consumed as u64;
        // Antes que `invalid`, para que el error no dependa del tamaño de los bloques.
        if self.text.len() > self.max_text_bytes.saturating_mul(MAX_SHRINKAGE) {
            return Err(ImportError::TooLarge {
                max_text_bytes: self.max_text_bytes,
            });
        }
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

fn decode_utf16(bytes: &[u8], text: &mut String, unit: fn([u8; 2]) -> u16) -> Progress {
    let mut consumed = 0;
    let unit_at = |at: usize| Some(unit([*bytes.get(at)?, *bytes.get(at + 1)?]));
    while let Some(first) = unit_at(consumed) {
        let (scalar, length) = match first {
            0xD800..=0xDBFF => match unit_at(consumed + 2) {
                Some(second @ 0xDC00..=0xDFFF) => {
                    let high = u32::from(first) - 0xD800;
                    let low = u32::from(second) - 0xDC00;
                    (0x10000 + (high << 10) + low, 4)
                }
                Some(_) => return (consumed, true),
                None => return (consumed, false),
            },
            0xDC00..=0xDFFF => return (consumed, true),
            _ => (u32::from(first), 2),
        };
        text.push(char::from_u32(scalar).expect("sustitutos ya resueltos"));
        consumed += length;
    }
    (consumed, false)
}

/// Bytes 0x80–0x9F de Windows-1252. Los cinco sin asignar valen `None`.
#[rustfmt::skip]
const WINDOWS_1252_HIGH: [Option<char>; 32] = [
    Some('€'), None, Some('‚'), Some('ƒ'), Some('„'), Some('…'), Some('†'), Some('‡'),
    Some('ˆ'), Some('‰'), Some('Š'), Some('‹'), Some('Œ'), None, Some('Ž'), None,
    None, Some('‘'), Some('’'), Some('“'), Some('”'), Some('•'), Some('–'), Some('—'),
    Some('˜'), Some('™'), Some('š'), Some('›'), Some('œ'), None, Some('ž'), Some('Ÿ'),
];

fn decode_windows_1252(bytes: &[u8], text: &mut String) -> Progress {
    for (at, byte) in bytes.iter().enumerate() {
        let decoded = match byte {
            0x80..=0x9F => WINDOWS_1252_HIGH[usize::from(byte - 0x80)],
            _ => Some(char::from(*byte)),
        };
        match decoded {
            Some(c) => text.push(c),
            None => return (at, true),
        }
    }
    (bytes.len(), false)
}

/// Normalización base: CRLF y CR a LF, y NFC. Debe coincidir con la de `corpus`.
fn base(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .nfc()
        .collect()
}
