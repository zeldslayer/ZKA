//! El informe HTML de `keyboard analyze`: lo mismo que la consola, cada medida
//! explicada, los límites y un mapa de calor. Sin código ni nada de fuera, con
//! la política de contenido de los informes de U7.

use std::io::Write;

use zka_core::evaluation::{Analysis, Fraction};
use zka_core::keyboard::{svg, Key, Keyboard, Legend};

use super::{Section, Writer};
use crate::cmd::report::{escape, HEAD, STYLE};
use crate::table;

/// Unidades del dibujo por `u`, y lo que se encoge cada lado de una tecla.
const UNIT: f64 = 54.0;
const GAP: f64 = 2.0;

/// Además de los estilos de los informes: las tablas de texto y el mapa. El
/// color va por parte de las pulsaciones; el número siempre está escrito.
const MAP_STYLE: &str = "<style>
tbody th { font-family: inherit; }
.text td { white-space: normal; }
.map svg { width: 100%; min-width: 36rem; height: auto; }
.map text { fill: var(--fg); text-anchor: middle; }
.map rect { stroke: var(--muted); stroke-width: 1; }
.map rect.in { stroke: none; }
.h0 rect { fill: var(--bg); }
.h1 rect { fill: #fff0c2; }
.h2 rect { fill: #ffdc8c; }
.h3 rect { fill: #ffc36b; }
.h4 rect { fill: #ff9f5e; }
.h5 rect { fill: #f77a5f; }
@media (prefers-color-scheme: dark) {
  .h1 rect { fill: #38301c; }
  .h2 rect { fill: #55411a; }
  .h3 rect { fill: #704716; }
  .h4 rect { fill: #86391b; }
  .h5 rect { fill: #9c2b23; }
}
@media print {
  :root { --bg: #fff; --fg: #000; }
  .map svg { min-width: 0; }
  .h1 rect { fill: #fff0c2; }
  .h2 rect { fill: #ffdc8c; }
  .h3 rect { fill: #ffc36b; }
  .h4 rect { fill: #ff9f5e; }
  .h5 rect { fill: #f77a5f; }
  .map { -webkit-print-color-adjust: exact; print-color-adjust: exact; }
}
</style>
";

pub(super) fn write(
    out: &mut impl Write,
    writer: Writer,
    board: &Keyboard,
    found: &Analysis,
    sections: &[Section],
) -> std::io::Result<()> {
    let title = writer.pick("Análisis de teclado", "Keyboard analysis");
    let name = escape(&table::visible(board.name()));
    let language = writer.pick("es", "en");
    write!(
        out,
        "<!DOCTYPE html>\n<html lang=\"{language}\">\n<head>\n{HEAD}<title>{title}: {name}</title>\n\
         {STYLE}{MAP_STYLE}</head>\n<body>\n<main>\n<h1>{title}: {name}</h1>\n"
    )?;
    let privacy = writer.pick(
        "Privacidad: este informe no contiene los textos, pero los grafemas y sus \
         frecuencias pueden revelar partes de ellos. Piénsalo antes de compartirlo.",
        "Privacy: this report does not contain the texts, but graphemes and their \
         frequencies can reveal parts of them. Think before sharing it.",
    );
    writeln!(out, "<p class=\"note\">{privacy}</p>")?;
    // Primero de qué es y los avisos, que van los últimos en la consola; luego
    // la cobertura con el mapa y las cargas, y después lo demás.
    let [subject, coverage, missing, loads, rest @ .., warnings] = sections else {
        unreachable!("el análisis tiene siempre esas partes")
    };
    let ordered = [subject, warnings, coverage, loads, missing];
    for (at, section) in ordered.into_iter().chain(rest).enumerate() {
        // El título de la primera ya es el del informe.
        if at > 0 {
            writeln!(out, "<h2>{}</h2>", escape(&section.title))?;
        }
        table(out, section)?;
        // Tras la cobertura, el mapa.
        if section.map {
            map(out, writer, board, found)?;
        }
    }
    let heading = writer.pick("Límites", "Limits");
    let limits = writer.pick(
        [
            "Los modificadores se pulsan en este orden: Shift, AltGr, capa y tecla; el orden \
             de los modificadores es una convención.",
            "La digitación fija: cada tecla se pulsa siempre con el dedo que tiene asignado.",
            "Se pulsa Shift en cada letra que lo necesita, sin mantenerlo de una a otra.",
            "No se mide la distancia, el esfuerzo ni la comodidad. Este informe no dice que \
             un teclado sea mejor que otro.",
        ],
        [
            "Modifiers are pressed in this order: Shift, AltGr, layer and key; the order of \
             modifiers is a convention.",
            "Fingering is fixed: each key is always pressed with its assigned finger.",
            "Shift is pressed for each letter that needs it, never held from one to the next.",
            "Distance, effort and comfort are not measured. This report does not say that \
             any keyboard is better than another.",
        ],
    );
    writeln!(out, "<h2>{heading}</h2>\n<ul>")?;
    for limit in limits {
        writeln!(out, "<li>{limit}</li>")?;
    }
    let version = env!("CARGO_PKG_VERSION");
    let made = writer.pick("Hecho con", "Made with");
    write!(
        out,
        "</ul>\n<p class=\"note\">{made} zka {version}</p>\n</main>\n</body>\n</html>\n"
    )
}

/// Las frases, la tabla y lo que significa cada medida.
fn table(out: &mut impl Write, section: &Section) -> std::io::Result<()> {
    for note in &section.notes {
        writeln!(out, "<p>{}</p>", escape(note))?;
    }
    if let Some((header, rows)) = section.rows.split_first() {
        let class = if section.headed { "" } else { " text" };
        write!(out, "<div class=\"scroll{class}\"><table>\n<thead><tr>")?;
        // La tabla de lo analizado no tiene cabecera.
        let body = if section.headed {
            for cell in header {
                write!(out, "<th scope=\"col\">{}</th>", escape(cell))?;
            }
            rows
        } else {
            &section.rows[..]
        };
        writeln!(out, "</tr></thead>\n<tbody>")?;
        for row in body {
            write!(out, "<tr>")?;
            for (at, cell) in row.iter().enumerate() {
                if at == 0 {
                    write!(out, "<th scope=\"row\">{}</th>", escape(cell))?;
                } else {
                    write!(out, "<td>{}</td>", escape(cell))?;
                }
            }
            writeln!(out, "</tr>")?;
        }
        writeln!(out, "</tbody>\n</table></div>")?;
    }
    if !section.explained.is_empty() {
        writeln!(out, "<dl class=\"note\">")?;
        for (name, sentence) in &section.explained {
            writeln!(
                out,
                "<dt>{}</dt><dd>{}</dd>",
                escape(name),
                escape(sentence)
            )?;
        }
        writeln!(out, "</dl>")?;
    }
    Ok(())
}

/// Las esquinas de los rectángulos de una tecla, ya giradas.
fn corners(key: &Key) -> impl Iterator<Item = (f64, f64)> + '_ {
    let (cx, cy) = (key.x * UNIT, key.y * UNIT);
    let (sin, cos) = key.angle.to_radians().sin_cos();
    rectangles(key).into_iter().flat_map(move |[x, y, w, h]| {
        [(x, y), (x + w, y), (x, y + h), (x + w, y + h)].map(|(x, y)| {
            let (dx, dy) = (x - cx, y - cy);
            (cx + cos * dx - sin * dy, cy + sin * dx + cos * dy)
        })
    })
}

/// `[x, y, ancho, alto]` de cada rectángulo de una tecla, sin girar.
fn rectangles(key: &Key) -> Vec<[f64; 4]> {
    let (left, top) = (key.x - key.w / 2.0, key.y - key.h / 2.0);
    let second = key.extra.map(|[x, y, w, h]| [left + x, top + y, w, h]);
    let all = std::iter::once([left, top, key.w, key.h]).chain(second);
    all.map(|r| r.map(|side| side * UNIT)).collect()
}

/// Las letras anchas, como la `W`, ocupan más de los 0,7 em que se cuentan.
const WIDE_LETTERS: f64 = 0.74;

/// Lo que se rotula en la tecla, lo de `base`/`plain`, y su tamaño: el que cabe
/// sin tocar el borde, recortado si hace falta.
fn face(writer: Writer, board: &Keyboard, key: &Key) -> (f64, String) {
    let face = match board.legend(&key.id) {
        None => String::new(),
        Some(Legend::Text(text)) if text == " " => writer.pick("espacio", "space").to_owned(),
        Some(Legend::Text(text) | Legend::Label(text)) => table::visible(text),
        Some(Legend::Dead(mark)) => mark.to_string(),
        Some(Legend::Function(function)) => table::visible(function.name()),
    };
    let [width, height] = [key.w, key.h].map(|side| side * UNIT - 4.0 * GAP);
    let found = svg::fitted_in(&face, width * WIDE_LETTERS, height, 14.0);
    found.unwrap_or((14.0, String::new()))
}

/// El teclado con cada tecla coloreada por su parte de las pulsaciones.
fn map(
    out: &mut impl Write,
    writer: Writer,
    board: &Keyboard,
    found: &Analysis,
) -> std::io::Result<()> {
    let heading = writer.pick("Mapa de pulsaciones", "Key press map");
    writeln!(out, "<h2>{heading}</h2>")?;
    let Some(total) = found.activations() else {
        return writeln!(out, "<p>{}</p>", writer.unavailable());
    };
    let what = writer.pick(
        "Cada tecla lleva escrita su parte de todas las pulsaciones; cuanto más intenso el \
         color, mayor es.",
        "Each key shows its share of all key presses; the stronger the colour, the larger \
         it is.",
    );
    writeln!(out, "<p class=\"note\">{what}</p>")?;
    let presses = |key: &Key| found.key(&key.id).map_or(0.0, |p| p.value());
    let most = board.keys().iter().map(presses).fold(0.0, f64::max);
    let mut bounds = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for (x, y) in board.keys().iter().flat_map(corners) {
        bounds = [
            bounds[0].min(x),
            bounds[1].min(y),
            bounds[2].max(x),
            bounds[3].max(y),
        ];
    }
    let [left, top, right, bottom] = bounds;
    writeln!(
        out,
        "<div class=\"scroll map\"><svg viewBox=\"{left:.2} {top:.2} {:.2} {:.2}\" \
         role=\"img\" aria-label=\"{heading}\">",
        right - left,
        bottom - top
    )?;
    for key in board.keys() {
        let own = presses(key);
        let level = if own == 0.0 {
            0
        } else {
            (5.0 * own / most).ceil().clamp(1.0, 5.0) as u8
        };
        let (cx, cy) = (key.x * UNIT, key.y * UNIT);
        write!(out, "<g id=\"k-{}\" class=\"h{level}\"", escape(&key.id))?;
        if key.angle != 0.0 {
            write!(
                out,
                " transform=\"rotate({:.3} {cx:.2} {cy:.2})\"",
                key.angle
            )?;
        }
        writeln!(out, ">")?;
        // En una tecla de dos rectángulos, los rellenos se repiten sin borde
        // para que parezcan uno.
        let shapes = rectangles(key);
        let joined = if shapes.len() > 1 { &shapes[..] } else { &[] };
        let outlined = shapes.iter().map(|shape| (shape, ""));
        let filled = joined.iter().map(|shape| (shape, " class=\"in\""));
        for (&[x, y, w, h], class) in outlined.chain(filled) {
            writeln!(
                out,
                "<rect{class} x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" \
                 rx=\"5\"/>",
                x + GAP,
                y + GAP,
                (w - 2.0 * GAP).max(0.0),
                (h - 2.0 * GAP).max(0.0),
            )?;
        }
        let part = found
            .key(&key.id)
            .map(|part| Fraction { part, whole: total });
        let (size, label) = face(writer, board, key);
        writeln!(
            out,
            "<text x=\"{cx:.2}\" y=\"{:.2}\" font-size=\"{size:.1}\">{}</text>\n\
             <text x=\"{cx:.2}\" y=\"{:.2}\" font-size=\"10\">{}</text>\n</g>",
            cy - 2.0,
            escape(&label),
            cy + 15.0,
            escape(&writer.percent(part))
        )?;
    }
    writeln!(out, "</svg></div>")
}
