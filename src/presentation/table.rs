//! La estadística como tabla para otro programa: CSV o TSV.

use std::io::{self, Write};

use super::foreign::hidden;
use super::notes::family_code;
use super::number::{Format, Value};
use crate::explore::{Distribution, NotCounted, Query, Raw, Shares, Source};
use crate::statistics::{Family, Pattern};

/// Con qué se separan los campos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// Separado por ese carácter, `,` o `;`.
    Csv(char),
    /// Separado por tabuladores.
    Tsv,
}

/// Por qué no se escribió una tabla o un informe.
#[derive(Debug)]
pub enum ExportError {
    /// No se pudo escribir en la salida.
    Io(io::Error),
    /// Falta una de las familias pedidas.
    NotCounted(NotCounted),
}

impl From<io::Error> for ExportError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<NotCounted> for ExportError {
    fn from(missing: NotCounted) -> Self {
        Self::NotCounted(missing)
    }
}

/// El archivo entero de `stats export`: marca de orden de bytes, encabezado y,
/// de cada familia, las filas que pida la consulta.
pub fn write(
    out: &mut impl Write,
    source: &Source,
    families: &[Family],
    query: &Query,
    format: Format,
    layout: Layout,
    literal: bool,
) -> Result<(), ExportError> {
    let mut query = query.clone();
    write!(out, "\u{feff}")?;
    let written: &[&str] = if literal {
        &["grapheme_1", "grapheme_2", "grapheme_3"]
    } else {
        &["pattern"]
    };
    let figured = ["count", "windows", "share_percent", "per_100_graphemes"];
    record(out, layout, &[&["family"], written, &figured[..]].concat())?;
    for family in families {
        query.family = *family;
        let distribution = source.distribution(*family)?;
        let name = family_code(*family);
        let rows = query.rows(&distribution);
        for &(pattern, raw) in query.page(&rows) {
            let cells = figures(&distribution, raw, format);
            let written = columns(pattern, layout, literal);
            let row: Vec<&str> = std::iter::once(&name)
                .chain(&written)
                .chain(&cells)
                .map(String::as_str)
                .collect();
            record(out, layout, &row)?;
        }
    }
    Ok(())
}

/// En la tabulada: grafemas separados por espacio, y `\u{…}` para la barra
/// invertida, el espacio y lo que no se ve.
pub fn plain(pattern: &Pattern) -> String {
    let escape = |c: char| match c {
        '\\' | ' ' => format!("\\u{{{:x}}}", u32::from(c)),
        c if hidden(c) => format!("\\u{{{:x}}}", u32::from(c)),
        c => c.to_string(),
    };
    let grapheme = |grapheme: &String| grapheme.chars().map(escape).collect();
    let graphemes: Vec<String> = pattern.iter().map(grapheme).collect();
    graphemes.join(" ")
}

/// Las cuatro cifras de una fila para otro programa: conteo, ventanas, % de la
/// familia y por 100 grafemas. Lo que no hay va vacío.
pub fn figures(distribution: &Distribution, raw: Raw, format: Format) -> [String; 4] {
    let stat = distribution.stat(raw);
    [
        number(stat.count, ""),
        number(distribution.windows, ""),
        percent(stat.share, format, ""),
        percent(stat.per_grapheme, format, ""),
    ]
}

/// El porcentaje, o `unknown` si no está disponible.
fn percent(value: Option<Value>, format: Format, unknown: &str) -> String {
    value.map_or_else(|| unknown.to_owned(), |value| format.percent(value))
}

fn number(value: Option<u64>, unknown: &str) -> String {
    value.map_or_else(|| unknown.to_owned(), |value| value.to_string())
}

/// Las columnas del patrón. Protegido va entre `«` y `»`, con la notación de
/// `--plain`: nada lo toma por fórmula, número o fecha y se puede deshacer.
/// Literal va un grafema por columna.
fn columns(pattern: &Pattern, layout: Layout, literal: bool) -> Vec<String> {
    if !literal {
        return vec![format!("«{}»", plain(pattern))];
    }
    (0..3)
        .map(|at| {
            let grapheme = pattern.get(at).map_or("", String::as_str);
            match layout {
                // Sin comillas, lo que rompería la línea se escribe aparte.
                Layout::Tsv => grapheme
                    .replace('\\', "\\\\")
                    .replace('\t', "\\t")
                    .replace('\n', "\\n")
                    .replace('\r', "\\r"),
                Layout::Csv(_) => grapheme.to_owned(),
            }
        })
        .collect()
}

/// Una línea; en CSV, con comillas donde las pide RFC 4180. TSV no tiene.
fn record(out: &mut impl Write, layout: Layout, fields: &[&str]) -> io::Result<()> {
    let delimiter = match layout {
        Layout::Csv(delimiter) => delimiter,
        Layout::Tsv => '\t',
    };
    for (at, field) in fields.iter().enumerate() {
        if at > 0 {
            write!(out, "{delimiter}")?;
        }
        let quoted =
            matches!(layout, Layout::Csv(_)) && field.contains([delimiter, '"', '\r', '\n']);
        if quoted {
            write!(out, "\"{}\"", field.replace('"', "\"\""))?;
        } else {
            out.write_all(field.as_bytes())?;
        }
    }
    out.write_all(b"\r\n")
}

/// Las tres columnas de una comparación: % en A, % en B y B−A con su signo.
pub fn compared(Shares { a, b, difference }: Shares, format: Format, unknown: &str) -> [String; 3] {
    let percent = |value: Option<Value>| match value {
        Some(value) => format.percent(value),
        None => unknown.to_owned(),
    };
    let difference = match difference {
        None => unknown.to_owned(),
        Some(difference) => {
            let size = format.percent(difference.size);
            let sign = match difference.negative {
                _ if size == "0" => "",
                true => "-",
                false => "+",
            };
            format!("{sign}{size}")
        }
    };
    [percent(a), percent(b), difference]
}
