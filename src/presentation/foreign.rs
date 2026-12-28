//! Textos ajenos (nombres, rutas y grafemas), escritos de modo que se vean.

use crate::composite::Reference;
use crate::import::is_invisible;
use crate::statistics::{Family, Pattern};

/// No se ve o rompería la tabla.
pub fn hidden(c: char) -> bool {
    c.is_control() || is_invisible(c)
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

/// `nombre@versión`, como se escribe en las órdenes.
pub fn reference(reference: &Reference) -> String {
    format!("{}@{}", cited(&reference.corpus), reference.version)
}
