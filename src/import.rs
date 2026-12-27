//! Bytes de una fuente convertidos en texto base, sin adivinar ni perder nada.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io::{ErrorKind, Read};

use unicode_normalization::char::canonical_combining_class;
use unicode_segmentation::UnicodeSegmentation;

use crate::corpus::{base_chars, Action, Profile};
use crate::statistics::{Accumulator, CountOverflow, Counts, Family};

/// Codificación que el usuario indica al importar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EncodingChoice {
    /// UTF-8, salvo que una marca inicial identifique otra codificación admitida.
    #[default]
    Automatic,
    /// La codificación indicada, sin detección; una marca inicial que indique otra es un error.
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

/// Qué hacer con las secuencias que la codificación no admite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InvalidPolicy {
    /// Rechazar el documento.
    #[default]
    Reject,
    /// Sustituir cada fragmento inválido por un U+FFFD y registrarlo.
    Replace,
}

/// Fragmentos inválidos sustituidos por U+FFFD con autorización explícita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Replaced {
    /// Fragmentos sustituidos.
    pub count: u64,
    /// Posición del primero, desde el inicio del archivo.
    pub first_offset: u64,
}

/// Apariciones de cada carácter invisible en el texto base. Es un aviso: nada se elimina.
pub type Invisible = BTreeMap<char, u64>;

/// Texto introducido a mano, en normalización base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualText {
    /// Segmentos indicados por el usuario, en orden.
    pub segments: Vec<String>,
    /// Se retiró un U+FEFF al inicio del texto.
    pub had_byte_order_mark: bool,
    /// Caracteres invisibles presentes.
    pub invisible: Invisible,
}

/// Opciones de extracción.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Codificación solicitada.
    pub encoding: EncodingChoice,
    /// Tratamiento de las secuencias inválidas.
    pub invalid: InvalidPolicy,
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
    /// Sustituciones realizadas, si las hubo.
    pub replaced: Option<Replaced>,
    /// Caracteres invisibles presentes.
    pub invisible: Invisible,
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
    /// El texto manual no tiene ningún segmento. Un texto vacío es un segmento vacío.
    NoSegments,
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
    /// Hay más patrones distintos de los permitidos.
    TooManyEntries {
        /// Límite aplicado.
        max_entries: usize,
    },
    /// Un conteo superaría 64 bits.
    CountOverflow,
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
            Self::NoSegments => f.write_str("falta el texto"),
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
            Self::TooManyEntries { max_entries } => {
                write!(f, "hay más de {max_entries} patrones distintos")
            }
            Self::CountOverflow => CountOverflow.fmt(f),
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
    // Aquí el único límite es el del texto: demasiadas marcas seguidas es que no cabe.
    let (replaced, invisible) = monitor.finish().map_err(|error| match error {
        ImportError::GraphemeTooLong { .. } => ImportError::TooLarge {
            max_text_bytes: options.max_text_bytes,
        },
        other => other,
    })?;
    Ok(Extraction {
        segments: vec![text],
        encoding,
        had_byte_order_mark,
        replaced,
        invisible,
    })
}

/// Normaliza texto introducido a mano. Cada elemento es un segmento: un límite real.
///
/// Retira un único U+FEFF al inicio del texto, como al leer un archivo (Q55).
pub fn manual(segments: &[&str]) -> Result<ManualText, ImportError> {
    let (first, rest) = segments.split_first().ok_or(ImportError::NoSegments)?;
    let unmarked = first.strip_prefix('\u{feff}');
    let monitor = Monitor::new(usize::MAX, usize::MAX);
    let segments = [unmarked.unwrap_or(first)]
        .iter()
        .chain(rest)
        .map(|segment| monitor.base_text(segment.chars()).collect())
        .collect();
    let (_, invisible) = monitor.finish()?;
    Ok(ManualText {
        segments,
        had_byte_order_mark: unmarked.is_some(),
        invisible,
    })
}

/// Memoria que puede usar un análisis. Superarla es un error, nunca un recorte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Bytes de un único grafema.
    pub max_grapheme_bytes: usize,
    /// Patrones distintos, sumando todas las familias, más los grafemas de la
    /// ventana en curso.
    pub max_entries: usize,
}

/// Lo observado al leer un documento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentReport {
    /// Codificación utilizada.
    pub encoding: Encoding,
    /// Se retiró una marca de orden de bytes inicial.
    pub had_byte_order_mark: bool,
    /// Sustituciones realizadas, si las hubo.
    pub replaced: Option<Replaced>,
    /// Caracteres invisibles presentes en el texto base, antes de aplicar reglas.
    pub invisible: Invisible,
}

/// Resultado del análisis de todos los documentos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analysis {
    /// Conteos sumados, iguales a los de `corpus::process` y `statistics::count`.
    pub counts: Counts,
    /// Un informe por documento, en orden.
    pub documents: Vec<DocumentReport>,
}

/// Un documento impidió el análisis. No hay resultado parcial.
#[derive(Debug)]
pub struct AnalysisError {
    /// Posición del documento, desde cero.
    pub document: usize,
    /// Motivo.
    pub cause: ImportError,
}

impl std::fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let number = self.document.saturating_add(1);
        write!(f, "documento n.º {number}: {}", self.cause)
    }
}

impl std::error::Error for AnalysisError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.cause)
    }
}

/// Analiza archivos literales sin retener su texto ni usar archivos temporales.
///
/// Para cancelar, la fuente puede devolver un error de lectura de cualquier tipo
/// salvo [`ErrorKind::Interrupted`], que se reintenta y no cancela.
pub fn analyze<R: Read>(
    sources: impl IntoIterator<Item = (R, Options)>,
    profile: &Profile,
    families: &[Family],
    limits: &Limits,
) -> Result<Analysis, AnalysisError> {
    let mut accumulator = Accumulator::new(families);
    let mut documents = Vec::new();
    for (document, (source, options)) in sources.into_iter().enumerate() {
        let report = analyze_document(source, &options, profile, limits, &mut accumulator)
            .map_err(|cause| AnalysisError { document, cause })?;
        documents.push(report);
    }
    Ok(Analysis {
        counts: accumulator.finish(),
        documents,
    })
}

fn analyze_document(
    source: impl Read,
    options: &Options,
    profile: &Profile,
    limits: &Limits,
    accumulator: &mut Accumulator,
) -> Result<DocumentReport, ImportError> {
    let monitor = Monitor::new(options.max_text_bytes, limits.max_grapheme_bytes);
    let opened = open(source, options, &monitor)?;
    let (encoding, had_byte_order_mark) = (opened.encoding, opened.had_byte_order_mark);
    let mut graphemes = Graphemes::new(monitor.base_text(opened), &monitor);
    let mut finished = false;
    while !finished {
        // Cada tramo superviviente se normaliza y segmenta de nuevo (Q11).
        let survivors = Survivors {
            graphemes: &mut graphemes,
            profile,
            current: Vec::new().into_iter(),
            finished: &mut finished,
            run_ended: false,
        };
        let run = base_chars(monitor.bounded_marks(survivors));
        for grapheme in Graphemes::new(run, &monitor) {
            if accumulator.push(grapheme).is_err() {
                monitor.fail(ImportError::CountOverflow);
            } else if accumulator.entries() > limits.max_entries {
                monitor.fail(ImportError::TooManyEntries {
                    max_entries: limits.max_entries,
                });
            }
            if monitor.failed() {
                break;
            }
        }
        accumulator.end_run();
        finished |= monitor.failed();
    }
    drop(graphemes);
    let (replaced, invisible) = monitor.finish()?;
    Ok(DocumentReport {
        encoding,
        had_byte_order_mark,
        replaced,
        invisible,
    })
}

/// Caracteres de un tramo tras una única pasada de reglas.
struct Survivors<'a, G> {
    graphemes: &'a mut G,
    profile: &'a Profile,
    current: std::vec::IntoIter<char>,
    /// Se agotó el documento, no solo el tramo.
    finished: &'a mut bool,
    run_ended: bool,
}

impl<G: Iterator<Item = String>> Iterator for Survivors<'_, G> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        loop {
            if let Some(c) = self.current.next() {
                return Some(c);
            }
            if self.run_ended {
                return None;
            }
            match self.graphemes.next() {
                None => {
                    *self.finished = true;
                    self.run_ended = true;
                }
                Some(grapheme) => match self.profile.action_for(&grapheme) {
                    Action::Preserve => {
                        self.current = grapheme.chars().collect::<Vec<_>>().into_iter();
                    }
                    Action::Remove => {}
                    Action::Boundary => self.run_ended = true,
                },
            }
        }
    }
}

/// Grafemas extendidos de un flujo de caracteres.
///
/// Una frontera ya encontrada es definitiva: las reglas de UAX #29 solo miran el
/// carácter siguiente, y hacia atrás nunca más allá del inicio del grafema. Por
/// eso basta con retener el último grafema del búfer, que aún puede crecer.
struct Graphemes<'a, I> {
    chars: I,
    monitor: &'a Monitor,
    buffer: String,
    ready: std::vec::IntoIter<String>,
    ended: bool,
}

impl<'a, I: Iterator<Item = char>> Graphemes<'a, I> {
    const BUFFER: usize = 4096;

    fn new(chars: I, monitor: &'a Monitor) -> Self {
        Self {
            chars,
            monitor,
            buffer: String::new(),
            ready: Vec::new().into_iter(),
            ended: false,
        }
    }

    fn refill(&mut self) {
        // Duplicar evita volver a recorrer muchas veces un grafema muy largo.
        let target = Self::BUFFER.max(self.buffer.len() * 2);
        while self.buffer.len() < target {
            match self.chars.next() {
                Some(c) => self.buffer.push(c),
                None => {
                    self.ended = true;
                    break;
                }
            }
        }
        let mut clusters: Vec<String> = self.buffer.graphemes(true).map(str::to_owned).collect();
        self.buffer.clear();
        if !self.ended {
            self.buffer = clusters.pop().unwrap_or_default();
            if self.buffer.len() > self.monitor.max_grapheme_bytes {
                clusters.push(std::mem::take(&mut self.buffer));
                self.ended = true;
            }
        }
        self.ready = clusters.into_iter();
    }
}

impl<I: Iterator<Item = char>> Iterator for Graphemes<'_, I> {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        loop {
            if let Some(grapheme) = self.ready.next() {
                if grapheme.len() > self.monitor.max_grapheme_bytes {
                    self.monitor.fail(ImportError::GraphemeTooLong {
                        max_grapheme_bytes: self.monitor.max_grapheme_bytes,
                    });
                    self.ended = true;
                    self.ready = Vec::new().into_iter();
                    return None;
                }
                return Some(grapheme);
            }
            if self.ended {
                return None;
            }
            self.refill();
        }
    }
}

/// Controles (salvo tabulación y LF), formatos sin trazo, selectores de variación
/// y espacios distintos de U+0020.
fn is_invisible(c: char) -> bool {
    match c {
        '\t' | '\n' => false,
        '\u{a0}' | '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}' => true,
        '\u{1680}' | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}' => true,
        '\u{2000}'..='\u{200f}' | '\u{2028}'..='\u{202f}' | '\u{205f}'..='\u{206f}' => true,
        '\u{3000}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' => true,
        '\u{fff0}'..='\u{fffb}' | '\u{1bca0}'..='\u{1bca3}' => true,
        '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}' => true,
        '\u{2800}' | '\u{13430}'..='\u{1343f}' => true,
        _ => c.is_control(),
    }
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
    replaced: Cell<Option<Replaced>>,
    invisible: RefCell<Invisible>,
}

impl Monitor {
    fn new(max_text_bytes: usize, max_grapheme_bytes: usize) -> Self {
        Self {
            max_text_bytes,
            max_grapheme_bytes,
            failure: RefCell::new(None),
            replaced: Cell::new(None),
            invisible: RefCell::default(),
        }
    }

    fn fail(&self, error: ImportError) {
        self.failure.borrow_mut().get_or_insert(error);
    }

    fn failed(&self) -> bool {
        self.failure.borrow().is_some()
    }

    fn note_replacement(&self, offset: u64) {
        let (previous, first_offset) = match self.replaced.get() {
            Some(replaced) => (replaced.count, replaced.first_offset),
            None => (0, offset),
        };
        let Some(count) = previous.checked_add(1) else {
            return self.fail(ImportError::CountOverflow);
        };
        self.replaced.set(Some(Replaced {
            count,
            first_offset,
        }));
    }

    /// Termina la importación: el primer fallo, o los avisos si no lo hubo.
    fn finish(self) -> Result<(Option<Replaced>, Invisible), ImportError> {
        match self.failure.into_inner() {
            Some(error) => Err(error),
            None => Ok((self.replaced.get(), self.invisible.into_inner())),
        }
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
            if is_invisible(c) {
                let mut invisible = self.invisible.borrow_mut();
                let count = invisible.entry(c).or_default();
                let Some(next) = count.checked_add(1) else {
                    self.fail(ImportError::CountOverflow);
                    return None;
                };
                *count = next;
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
    invalid: InvalidPolicy,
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
        invalid: options.invalid,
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

    /// Sustituye un fragmento inválido, si está autorizado.
    fn replace_invalid(&mut self, offset: u64) -> bool {
        let authorized = self.invalid == InvalidPolicy::Replace;
        if authorized {
            self.text.push(char::REPLACEMENT_CHARACTER);
            self.monitor.note_replacement(offset);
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

#[cfg(test)]
mod tests {
    //! Extremos aritméticos que ningún archivo real puede alcanzar.
    use super::*;

    #[test]
    fn warning_counters_fail_without_wrapping() {
        let replacements = Monitor::new(usize::MAX, usize::MAX);
        replacements.replaced.set(Some(Replaced {
            count: u64::MAX,
            first_offset: 0,
        }));
        replacements.note_replacement(1);
        let outcome = replacements.finish();
        assert!(matches!(outcome, Err(ImportError::CountOverflow)));

        let invisible = Monitor::new(usize::MAX, usize::MAX);
        invisible.invisible.borrow_mut().insert('\0', u64::MAX);
        invisible.base_text(std::iter::once('\0')).for_each(drop);
        let outcome = invisible.finish();
        assert!(matches!(outcome, Err(ImportError::CountOverflow)));
    }
}
