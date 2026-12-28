//! Las dos formas de una tabla: alineada para leer y tabulada.

use std::io::{self, Write};

use zka_core::presentation::foreign::hidden;
pub use zka_core::presentation::foreign::{cited, readable, visible};
use zka_core::statistics::Pattern;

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

/// Columnas separadas por dos espacios; la primera a la izquierda y las demás,
/// que son números, a la derecha. Las filas se recorren dos veces, para medir y
/// para escribir, y no se guardan.
pub fn aligned(
    out: &mut impl Write,
    rows: impl Iterator<Item = Vec<String>> + Clone,
) -> io::Result<()> {
    let mut widths: Vec<usize> = Vec::new();
    for row in rows.clone() {
        widths.resize(row.len().max(widths.len()), 0);
        for (width, cell) in widths.iter_mut().zip(&row) {
            *width = cell.chars().count().max(*width);
        }
    }
    for row in rows {
        let mut cells = row.iter().zip(&widths);
        if let Some((cell, width)) = cells.next() {
            write!(out, "{cell:<width$}")?;
        }
        for (cell, width) in cells {
            write!(out, "  {cell:>width$}")?;
        }
        writeln!(out)?;
    }
    out.flush()
}

pub fn tabbed(out: &mut impl Write, mut rows: impl Iterator<Item = Vec<String>>) -> io::Result<()> {
    rows.try_for_each(|row| writeln!(out, "{}", row.join("\t")))?;
    out.flush()
}
