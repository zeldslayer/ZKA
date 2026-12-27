//! Una fuente leída como un documento por línea (Q63).

use std::io::Read;

use super::decode::open;
use super::stream::{Graphemes, Monitor};
use super::{DocumentReport, ImportError, Limits, Options};

/// Entrega a `keep` cada línea en orden: su texto base y lo observado en ella, o
/// `None` si no tiene caracteres. Lee la fuente una vez y retiene una línea.
///
/// Terminan en LF, CRLF o CR; un terminador final no crea otra línea.
pub(crate) fn read_lines(
    source: impl Read,
    options: &Options,
    limits: &Limits,
    mut keep: impl FnMut(Option<(String, DocumentReport)>) -> Result<(), ImportError>,
) -> Result<(), ImportError> {
    let monitor = Monitor::new(options.max_text_bytes, limits.max_grapheme_bytes);
    let mut source = open(source, options, &monitor)?;
    let encoding = source.encoding;
    // La marca es del archivo: se cuenta en la primera línea que sea documento.
    let mut marked = source.had_byte_order_mark;
    let mut after_carriage_return = false;
    loop {
        let mut first = source.next();
        if after_carriage_return && first == Some('\n') {
            first = source.next();
        }
        after_carriage_return = first == Some('\r');
        match first {
            None => break,
            Some('\r' | '\n') => keep(None)?,
            Some(first) => {
                let rest = std::iter::from_fn(|| match source.next() {
                    Some(end @ ('\r' | '\n')) => {
                        after_carriage_return = end == '\r';
                        None
                    }
                    other => other,
                });
                // `fuse`: tras el terminador no se puede pedir más a la fuente.
                let line = std::iter::once(first).chain(rest.fuse());
                // Los grafemas solo sirven para aplicar su límite.
                let text: String = {
                    let base = monitor.base_text(line);
                    Graphemes::new(base, &monitor).collect()
                };
                let report = monitor.take_report()?;
                let document = DocumentReport {
                    encoding,
                    had_byte_order_mark: std::mem::take(&mut marked),
                    line_endings_changed: false,
                    composition_changed: report.composition_changed,
                    replaced: report.replaced,
                    invisible: report.invisible,
                };
                keep(Some((text, document)))?;
            }
        }
    }
    // Sin caracteres que entregar puede haber un fallo de lectura pendiente.
    monitor.take_report().map(drop)
}
