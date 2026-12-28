//! Las dos formas de una tabla: alineada para leer y tabulada.

use std::io::{self, Write};

/// Columnas separadas por dos espacios; la primera a la izquierda y las demás,
/// que son números, a la derecha.
pub fn aligned(out: &mut impl Write, rows: &[Vec<String>]) -> io::Result<()> {
    let mut widths: Vec<usize> = Vec::new();
    for row in rows {
        widths.resize(row.len().max(widths.len()), 0);
        for (width, cell) in widths.iter_mut().zip(row) {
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
    Ok(())
}

pub fn tabbed(out: &mut impl Write, rows: &[Vec<String>]) -> io::Result<()> {
    rows.iter()
        .try_for_each(|row| writeln!(out, "{}", row.join("\t")))
}
