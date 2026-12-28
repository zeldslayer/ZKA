//! Las dos formas de una tabla: alineada para leer y tabulada.

use std::io::{self, Write};

use zka_core::import::is_invisible;
use zka_core::statistics::{Family, Pattern};

/// No se ve o rompería la tabla.
fn hidden(c: char) -> bool {
    c.is_control() || is_invisible(c)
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

/// Un carácter como se lee: lo que no se ve, como `[U+00A0]`, y también el `␠`
/// de verdad, que así no se confunde con un espacio.
fn shown(c: char) -> String {
    match c {
        c if hidden(c) || c == '␠' => format!("[U+{:04X}]", u32::from(c)),
        c => c.to_string(),
    }
}

/// Un texto ajeno (nombre, ruta, argumento o detalle del almacén), en una sola
/// línea y sin nada oculto. Aplicarlo dos veces no cambia nada.
pub fn visible(text: &str) -> String {
    text.chars().map(shown).collect()
}

/// Un valor ajeno citado en un error, que puede ser de cualquier tamaño: como
/// en [`visible`], y como mucho 80 caracteres.
pub fn cited(text: &str) -> String {
    const MOST: usize = 80;
    match text.char_indices().nth(MOST) {
        None => visible(text),
        Some((end, _)) => format!("{}…", visible(&text[..end])),
    }
}

/// En la de leer: `␠`, `[U+00A0]` y, en los skipgrams, `a … b`.
pub fn readable(pattern: &Pattern, family: Family) -> String {
    let show = |c: char| match c {
        ' ' => "␠".to_owned(),
        c => shown(c),
    };
    let grapheme = |grapheme: &String| grapheme.chars().map(show).collect();
    let graphemes: Vec<String> = pattern.iter().map(grapheme).collect();
    let between = match family {
        Family::Skipgrams(_) => " … ",
        _ => "",
    };
    graphemes.join(between)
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
