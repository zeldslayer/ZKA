//! Bytes de una fuente convertidos en texto base, sin adivinar ni perder nada.

use std::cell::RefCell;
use std::io::{ErrorKind, Read};

use unicode_normalization::char::canonical_combining_class;

use crate::corpus::base_chars;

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
    /// Un grafema supera el límite: ninguna escritura real se acerca.
    GraphemeTooLong {
        /// Límite aplicado.
        max_grapheme_bytes: usize,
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
            Self::GraphemeTooLong { max_grapheme_bytes } => {
                write!(
                    f,
                    "un grafema supera el límite de {max_grapheme_bytes} bytes"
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
/// El resultado y el error no dependen de cómo se repartan los bytes entre lecturas.
pub fn extract(source: impl Read, options: &Options) -> Result<Extraction, ImportError> {
    let monitor = Monitor::new(options.max_text_bytes, options.max_text_bytes);
    let opened = open(source, options, &monitor)?;
    let (encoding, had_byte_order_mark) = (opened.encoding, opened.had_byte_order_mark);
    let text = monitor.base_text(opened).collect();
    monitor.into_result()?;
    Ok(Extraction {
        segments: vec![text],
        encoding,
        had_byte_order_mark,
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
/// como mucho cuatro.
const MAX_SHRINKAGE: usize = 8;

/// Estado compartido por las etapas de una importación. Las etapas son iteradores
/// que terminan antes de tiempo si hay un fallo; el primero queda registrado aquí.
struct Monitor {
    max_text_bytes: usize,
    max_grapheme_bytes: usize,
    failure: RefCell<Option<ImportError>>,
}

impl Monitor {
    fn new(max_text_bytes: usize, max_grapheme_bytes: usize) -> Self {
        Self {
            max_text_bytes,
            max_grapheme_bytes,
            failure: RefCell::new(None),
        }
    }

    fn fail(&self, error: ImportError) {
        self.failure.borrow_mut().get_or_insert(error);
    }

    fn into_result(self) -> Result<(), ImportError> {
        self.failure.into_inner().map_or(Ok(()), Err)
    }

    /// Texto en normalización base, limitado a `max_text_bytes`.
    fn base_text<'a>(
        &'a self,
        chars: impl Iterator<Item = char> + 'a,
    ) -> impl Iterator<Item = char> + 'a {
        let mut length = 0;
        base_chars(self.bounded_marks(chars)).map_while(move |c| {
            length += c.len_utf8();
            if length > self.max_text_bytes {
                self.fail(ImportError::TooLarge {
                    max_text_bytes: self.max_text_bytes,
                });
                return None;
            }
            Some(c)
        })
    }

    /// Limita las marcas combinantes seguidas, que NFC debe retener para ordenarlas.
    fn bounded_marks<'a>(
        &'a self,
        chars: impl Iterator<Item = char> + 'a,
    ) -> impl Iterator<Item = char> + 'a {
        let mut marks = 0;
        chars.map_while(move |c| {
            marks = match canonical_combining_class(c) {
                0 => 0,
                _ => marks + c.len_utf8(),
            };
            if marks > self.max_grapheme_bytes.saturating_mul(MAX_SHRINKAGE) {
                self.fail(ImportError::GraphemeTooLong {
                    max_grapheme_bytes: self.max_grapheme_bytes,
                });
                return None;
            }
            Some(c)
        })
    }
}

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

/// Fuente abierta: caracteres decodificados, leídos por bloques.
struct SourceChars<'a, R> {
    source: R,
    encoding: Encoding,
    had_byte_order_mark: bool,
    monitor: &'a Monitor,
    block: Vec<u8>,
    /// Posición de `pending[0]` en el archivo.
    offset: u64,
    pending: Vec<u8>,
    text: String,
    /// Bytes de `text` ya entregados.
    delivered: usize,
    /// Cómo termina la fuente una vez entregado `text`; `None` si queda por leer.
    end: Option<Result<(), ImportError>>,
}

/// Identifica la codificación, retira la marca y prepara la lectura.
fn open<'a, R: Read>(
    mut source: R,
    options: &Options,
    monitor: &'a Monitor,
) -> Result<SourceChars<'a, R>, ImportError> {
    let mut block = vec![0; BLOCK];
    let mut head = Vec::new();
    while head.len() < LONGEST_MARK {
        match read_block(&mut source, &mut block)? {
            0 => break,
            length => head.extend_from_slice(&block[..length]),
        }
    }
    let (encoding, mark) = identify(&head, options.encoding)?;
    head.drain(..mark);
    let mut chars = SourceChars {
        source,
        encoding,
        had_byte_order_mark: mark > 0,
        monitor,
        block,
        offset: mark as u64,
        pending: head,
        text: String::new(),
        delivered: 0,
        end: None,
    };
    chars.decode_pending();
    Ok(chars)
}

impl<R: Read> SourceChars<'_, R> {
    /// Decodifica `pending` y conserva la secuencia incompleta del final.
    fn decode_pending(&mut self) {
        let (consumed, invalid) = match self.encoding {
            Encoding::Utf8 => decode_utf8(&self.pending, &mut self.text),
            Encoding::Utf16Le => decode_utf16(&self.pending, &mut self.text, u16::from_le_bytes),
            Encoding::Utf16Be => decode_utf16(&self.pending, &mut self.text, u16::from_be_bytes),
            Encoding::Windows1252 => decode_windows_1252(&self.pending, &mut self.text),
        };
        self.pending.drain(..consumed);
        self.offset += consumed as u64;
        if invalid {
            self.end = Some(Err(ImportError::Invalid {
                encoding: self.encoding,
                offset: self.offset,
            }));
        }
    }

    fn read_more(&mut self) {
        match read_block(&mut self.source, &mut self.block) {
            Err(error) => self.end = Some(Err(error)),
            Ok(0) if self.pending.is_empty() => self.end = Some(Ok(())),
            Ok(0) => {
                self.end = Some(Err(ImportError::Truncated {
                    encoding: self.encoding,
                    offset: self.offset,
                }))
            }
            Ok(length) => {
                self.pending.extend_from_slice(&self.block[..length]);
                self.decode_pending();
            }
        }
    }
}

impl<R: Read> Iterator for SourceChars<'_, R> {
    type Item = char;

    /// Entrega todo lo válido antes de señalar un fallo: así el orden de los
    /// errores no depende del tamaño de las lecturas.
    fn next(&mut self) -> Option<char> {
        loop {
            if let Some(c) = self.text[self.delivered..].chars().next() {
                self.delivered += c.len_utf8();
                return Some(c);
            }
            match self.end.replace(Ok(())) {
                Some(Err(error)) => {
                    self.monitor.fail(error);
                    return None;
                }
                Some(Ok(())) => return None,
                None => self.end = None,
            }
            self.text.clear();
            self.delivered = 0;
            self.read_more();
        }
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
