//! Las dos formas de una tabla: alineada para leer y tabulada.

use std::io::{self, Write};

pub use zka_core::presentation::foreign::{cited, readable, visible};
pub use zka_core::presentation::table::plain;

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
