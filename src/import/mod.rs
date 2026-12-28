//! Bytes de una fuente convertidos en texto base, sin adivinar ni perder nada.

use std::collections::BTreeMap;
use std::io::Read;

mod decode;
mod lines;
mod stream;

pub(crate) use lines::read_lines;
pub use stream::is_invisible;

use decode::open;
use stream::{Graphemes, Monitor, Survivors};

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    /// Había algún CR en algún segmento; todos pasan a LF.
    pub line_endings_changed: bool,
    /// NFC cambió el texto, ya con saltos LF.
    pub composition_changed: bool,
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
    /// Había algún CR: CRLF y CR pasan a LF.
    pub line_endings_changed: bool,
    /// NFC cambió el texto, ya con saltos LF.
    pub composition_changed: bool,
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
    /// El texto cambió entre las dos lecturas de un perfil.
    SourceChanged,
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
    /// El perfil que se amplía no conserva las huellas de sus documentos.
    NoFingerprints,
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
            Self::SourceChanged => f.write_str("la fuente cambió mientras se leía"),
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
            Self::NoFingerprints => {
                f.write_str("el corpus no conserva las huellas de sus documentos y no admite más")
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
    // Aquí el único límite es el del texto: demasiadas marcas seguidas es que no cabe.
    let line_endings_changed = monitor.line_endings_changed();
    let composition_changed = monitor.composition_changed();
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
        line_endings_changed,
        composition_changed,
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
    let line_endings_changed = monitor.line_endings_changed();
    let composition_changed = monitor.composition_changed();
    let (_, invisible) = monitor.finish()?;
    Ok(ManualText {
        segments,
        had_byte_order_mark: unmarked.is_some(),
        line_endings_changed,
        composition_changed,
        invisible,
    })
}

/// Memoria que puede usar un análisis. Superarla es un error, nunca un recorte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Bytes de un único grafema.
    pub max_grapheme_bytes: usize,
    /// Patrones distintos, sumando todas las familias, más los grafemas de la
    /// ventana en curso. En un perfil, los guardados en cada partición se suman
    /// a los del documento en curso.
    pub max_entries: usize,
}

/// Lo observado al leer un documento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentReport {
    /// Codificación utilizada.
    pub encoding: Encoding,
    /// Se retiró una marca de orden de bytes inicial.
    pub had_byte_order_mark: bool,
    /// Había algún CR: CRLF y CR pasan a LF.
    pub line_endings_changed: bool,
    /// NFC cambió el texto, ya con saltos LF.
    pub composition_changed: bool,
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
/// salvo [`std::io::ErrorKind::Interrupted`], que se reintenta y no cancela.
pub fn analyze<R: Read>(
    sources: impl IntoIterator<Item = (R, Options)>,
    profile: &Profile,
    families: &[Family],
    limits: &Limits,
) -> Result<Analysis, AnalysisError> {
    let mut accumulator = Accumulator::new(families);
    let mut documents = Vec::new();
    for (document, (source, options)) in sources.into_iter().enumerate() {
        let observe = |_| {};
        let report = analyze_document(source, &options, profile, limits, &mut accumulator, observe)
            .map_err(|cause| AnalysisError { document, cause })?;
        documents.push(report);
    }
    Ok(Analysis {
        counts: accumulator.finish(),
        documents,
    })
}

/// Mide en bytes el texto base de una fuente, sin retenerlo ni contarlo.
pub(crate) fn measure(
    source: impl Read,
    options: &Options,
    limits: &Limits,
) -> Result<u64, ImportError> {
    let monitor = Monitor::new(options.max_text_bytes, limits.max_grapheme_bytes);
    let opened = open(source, options, &monitor)?;
    // Los grafemas solo sirven para aplicar su límite, que detiene la lectura.
    let length = Graphemes::new(monitor.base_text(opened), &monitor)
        .map(|grapheme| grapheme.len() as u64)
        .sum();
    monitor.finish()?;
    Ok(length)
}

/// Cuenta un documento. `observe` recibe en orden cada carácter de su texto base.
pub(crate) fn analyze_document(
    source: impl Read,
    options: &Options,
    profile: &Profile,
    limits: &Limits,
    accumulator: &mut Accumulator,
    observe: impl FnMut(char),
) -> Result<DocumentReport, ImportError> {
    let monitor = Monitor::new(options.max_text_bytes, limits.max_grapheme_bytes);
    let opened = open(source, options, &monitor)?;
    let (encoding, had_byte_order_mark) = (opened.encoding, opened.had_byte_order_mark);
    let mut observe = observe;
    let text = monitor.base_text(opened).inspect(move |&c| observe(c));
    let mut graphemes = Graphemes::new(text, &monitor);
    count_graphemes(&mut graphemes, profile, limits, &monitor, accumulator);
    drop(graphemes);
    let line_endings_changed = monitor.line_endings_changed();
    let composition_changed = monitor.composition_changed();
    let (replaced, invisible) = monitor.finish()?;
    Ok(DocumentReport {
        encoding,
        had_byte_order_mark,
        line_endings_changed,
        composition_changed,
        replaced,
        invisible,
    })
}

/// Cuenta un texto que ya está en normalización base, como un segmento.
pub(crate) fn count_text(
    text: &str,
    profile: &Profile,
    limits: &Limits,
    accumulator: &mut Accumulator,
) -> Result<(), ImportError> {
    let monitor = Monitor::new(usize::MAX, limits.max_grapheme_bytes);
    let mut graphemes = Graphemes::new(text.chars(), &monitor);
    count_graphemes(&mut graphemes, profile, limits, &monitor, accumulator);
    drop(graphemes);
    monitor.finish().map(drop)
}

/// Aplica las reglas a los grafemas de un segmento y cuenta lo que queda.
fn count_graphemes(
    graphemes: &mut impl Iterator<Item = String>,
    profile: &Profile,
    limits: &Limits,
    monitor: &Monitor,
    accumulator: &mut Accumulator,
) {
    if profile.removes() {
        return count_again(graphemes, profile, limits, monitor, accumulator);
    }
    // Sin `Remove` las fronteras ya son definitivas: una subcadena de un texto
    // NFC, cortada entre grafemas, se normaliza y segmenta igual.
    for grapheme in graphemes {
        match profile.action_for(&grapheme) {
            Action::Boundary => accumulator.end_run(),
            _ => push(accumulator, grapheme, limits, monitor),
        }
        if monitor.failed() {
            break;
        }
    }
    accumulator.end_run();
}

/// Cuenta un grafema y aplica los límites del conteo.
fn push(accumulator: &mut Accumulator, grapheme: String, limits: &Limits, monitor: &Monitor) {
    if accumulator.push(&grapheme).is_err() {
        monitor.fail(ImportError::CountOverflow);
    } else if accumulator.exceeds(limits.max_entries) {
        monitor.fail(ImportError::TooManyEntries {
            max_entries: limits.max_entries,
        });
    }
}

/// Con reglas `Remove`, cada tramo superviviente se normaliza y segmenta de nuevo
/// (Q11).
fn count_again(
    graphemes: &mut impl Iterator<Item = String>,
    profile: &Profile,
    limits: &Limits,
    monitor: &Monitor,
    accumulator: &mut Accumulator,
) {
    let mut finished = false;
    while !finished {
        let survivors = Survivors {
            graphemes: &mut *graphemes,
            profile,
            current: Vec::new().into_iter(),
            finished: &mut finished,
            run_ended: false,
        };
        let run = base_chars(monitor.bounded_marks(survivors));
        for grapheme in Graphemes::new(run, monitor) {
            push(accumulator, grapheme, limits, monitor);
            if monitor.failed() {
                break;
            }
        }
        accumulator.end_run();
        finished |= monitor.failed();
    }
}
