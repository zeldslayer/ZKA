//! Marcas, decodificadores y lectura de la fuente.

use std::collections::VecDeque;
use std::io::{ErrorKind, Read};

use super::stream::Monitor;
use super::{Encoding, EncodingChoice, ImportError, InvalidPolicy, Options};

/// Marcas de orden de bytes que identifican una codificación admitida.
const MARKS: [(&[u8], Encoding); 3] = [
    (b"\xEF\xBB\xBF", Encoding::Utf8),
    (b"\xFF\xFE", Encoding::Utf16Le),
    (b"\xFE\xFF", Encoding::Utf16Be),
];
const LONGEST_MARK: usize = 4;
const BLOCK: usize = 64 * 1024;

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
pub(super) struct SourceChars<'a, R> {
    source: R,
    pub(super) encoding: Encoding,
    pub(super) had_byte_order_mark: bool,
    invalid: InvalidPolicy,
    monitor: &'a Monitor,
    block: Vec<u8>,
    /// Posición de `pending[0]` en el archivo.
    offset: u64,
    pending: Vec<u8>,
    text: String,
    /// Bytes de `text` ya entregados.
    delivered: usize,
    /// Sustituciones aún no entregadas: posición en `text` y en el archivo.
    replacements: VecDeque<(usize, u64)>,
    /// Cómo termina la fuente una vez entregado `text`; `None` si queda por leer.
    end: Option<Result<(), ImportError>>,
}

/// Identifica la codificación, retira la marca y prepara la lectura.
pub(super) fn open<'a, R: Read>(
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
        invalid: options.invalid,
        monitor,
        block,
        offset: mark as u64,
        pending: head,
        text: String::new(),
        delivered: 0,
        replacements: VecDeque::new(),
        end: None,
    };
    chars.decode_pending();
    Ok(chars)
}

impl<R: Read> SourceChars<'_, R> {
    /// Decodifica `pending` y conserva la secuencia incompleta del final.
    fn decode_pending(&mut self) {
        let mut consumed = 0;
        loop {
            let bytes = &self.pending[consumed..];
            let (valid, invalid) = match self.encoding {
                Encoding::Utf8 => decode_utf8(bytes, &mut self.text),
                Encoding::Utf16Le => decode_utf16(bytes, &mut self.text, u16::from_le_bytes),
                Encoding::Utf16Be => decode_utf16(bytes, &mut self.text, u16::from_be_bytes),
                Encoding::Windows1252 => decode_windows_1252(bytes, &mut self.text),
            };
            consumed += valid;
            let Some(length) = invalid else { break };
            let offset = self.offset + consumed as u64;
            if !self.replace_invalid(offset) {
                self.end = Some(Err(ImportError::Invalid {
                    encoding: self.encoding,
                    offset,
                }));
                break;
            }
            consumed += length;
        }
        self.pending.drain(..consumed);
        self.offset += consumed as u64;
    }

    /// Sustituye un fragmento inválido, si está autorizado. Se anota al entregar
    /// el U+FFFD, para que cuente en la línea que lo contiene.
    fn replace_invalid(&mut self, offset: u64) -> bool {
        let authorized = self.invalid == InvalidPolicy::Replace;
        if authorized {
            self.replacements.push_back((self.text.len(), offset));
            self.text.push(char::REPLACEMENT_CHARACTER);
        }
        authorized
    }

    fn read_more(&mut self) {
        match read_block(&mut self.source, &mut self.block) {
            Err(error) => self.end = Some(Err(error)),
            Ok(0) => {
                let complete = self.pending.is_empty() || self.replace_invalid(self.offset);
                self.end = Some(if complete {
                    Ok(())
                } else {
                    Err(ImportError::Truncated {
                        encoding: self.encoding,
                        offset: self.offset,
                    })
                });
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
                if let Some(&(at, offset)) = self.replacements.front() {
                    if at == self.delivered {
                        self.replacements.pop_front();
                        self.monitor.note_replacement(offset);
                    }
                }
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

/// Bytes decodificados y, si lo que sigue es inválido, cuántos bytes forman ese
/// fragmento. Con `None`, lo que sigue está incompleto o no hay nada.
type Progress = (usize, Option<usize>);

fn decode_utf8(bytes: &[u8], text: &mut String) -> Progress {
    let (valid, invalid) = match std::str::from_utf8(bytes) {
        Ok(_) => (bytes.len(), None),
        Err(error) => (error.valid_up_to(), error.error_len()),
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
                Some(_) => return (consumed, Some(2)),
                None => return (consumed, None),
            },
            0xDC00..=0xDFFF => return (consumed, Some(2)),
            _ => (u32::from(first), 2),
        };
        text.push(char::from_u32(scalar).expect("sustitutos ya resueltos"));
        consumed += length;
    }
    (consumed, None)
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
            None => return (at, Some(1)),
        }
    }
    (bytes.len(), None)
}
