//! El dibujo del teclado: un SVG autónomo, sin guiones ni recursos externos.

use super::{Key, Keyboard, Legend};

/// Unidades del dibujo por `u`, y el margen de un cuarto de `u`.
const UNIT: f64 = 54.0;
const MARGIN: f64 = UNIT / 4.0;
/// Lo que se encoge cada lado, para que las teclas no se toquen.
const GAP: f64 = 2.0;

/// Un color claro por dedo, en el orden de `Finger::ALL`.
const COLOURS: [&str; 10] = [
    "#f4b6b6", "#f9cf9c", "#f6eb9a", "#c6e8a4", "#a8e6d9", "#a9dcf2", "#b6c6f5", "#d3bdf2",
    "#efbbe4", "#d9d0c3",
];

/// A tres decimales y sin cero con signo.
fn n(value: f64) -> String {
    ((value * 1000.0).round() / 1000.0 + 0.0).to_string()
}

/// Un texto ajeno como contenido de XML.
fn escaped(text: &str) -> String {
    let one = |c: char| match c {
        '&' => "&amp;".to_owned(),
        '<' => "&lt;".to_owned(),
        '>' => "&gt;".to_owned(),
        '"' => "&quot;".to_owned(),
        '\'' => "&apos;".to_owned(),
        // XML no admite estos.
        '\u{fffe}' | '\u{ffff}' => '\u{fffd}'.to_string(),
        c => c.to_string(),
    };
    text.chars().map(one).collect()
}

/// Los rectángulos de una tecla, `[x, y, ancho, alto]`, sin girar.
fn rectangles(key: &Key) -> Vec<[f64; 4]> {
    let (left, top) = (key.x - key.w / 2.0, key.y - key.h / 2.0);
    let first = [left, top, key.w, key.h];
    let second = key.extra.map(|[x, y, w, h]| [left + x, top + y, w, h]);
    let all = std::iter::once(first).chain(second);
    all.map(|rectangle| rectangle.map(|side| side * UNIT))
        .collect()
}

/// `[x mínima, y mínima, x máxima, y máxima]` de todas las teclas giradas.
fn bounds(keys: &[Key]) -> [f64; 4] {
    let mut found = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for key in keys {
        let (cx, cy) = (key.x * UNIT, key.y * UNIT);
        let (sin, cos) = key.angle.to_radians().sin_cos();
        for [x, y, w, h] in rectangles(key) {
            for (x, y) in [(x, y), (x + w, y), (x, y + h), (x + w, y + h)] {
                let (dx, dy) = (x - cx, y - cy);
                let (x, y) = (cx + cos * dx - sin * dy, cy + sin * dx + cos * dy);
                found = [
                    found[0].min(x),
                    found[1].min(y),
                    found[2].max(x),
                    found[3].max(y),
                ];
            }
        }
    }
    found
}

fn text(x: f64, y: f64, size: f64, more: &str, content: &str) -> String {
    format!(
        "<text x=\"{}\" y=\"{}\" font-size=\"{}\"{more}>{}</text>\n",
        n(x),
        n(y),
        n(size),
        escaped(content)
    )
}

fn group(keyboard: &Keyboard, key: &Key, with_fingers: bool) -> String {
    let (cx, cy) = (key.x * UNIT, key.y * UNIT);
    let turn = if key.angle == 0.0 {
        String::new()
    } else {
        let angle = n(key.angle);
        format!(" transform=\"rotate({angle} {} {})\"", n(cx), n(cy))
    };
    let finger = keyboard.finger(&key.id).filter(|_| with_fingers);
    let colour = finger.map_or("#ffffff", |finger| COLOURS[finger as usize]);
    let mut drawn = format!("<g id=\"{}\"{turn}>\n", key.id);
    // Primero los bordes y encima los rellenos: el segundo rectángulo se une.
    let shapes = rectangles(key);
    for paint in [
        format!("fill=\"{colour}\" stroke=\"#555555\" stroke-width=\"2\""),
        format!("fill=\"{colour}\""),
    ] {
        for &[x, y, w, h] in &shapes {
            drawn += &format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"5\" {paint}/>\n",
                n(x + GAP),
                n(y + GAP),
                n((w - 2.0 * GAP).max(0.0)),
                n((h - 2.0 * GAP).max(0.0)),
            );
        }
    }
    if let Some(Legend::Text(legend) | Legend::Label(legend)) = keyboard.legend(&key.id) {
        let length = legend.chars().count().max(1) as f64;
        let largest = if length == 1.0 { 22.0 } else { 14.0 };
        let fits = (key.w * UNIT - 4.0 * GAP) / (0.6 * length);
        let size = fits.min(largest).max(5.0);
        drawn += &text(cx, cy, size, " dominant-baseline=\"central\"", legend);
    }
    if let Some(own) = finger {
        let resting = keyboard.resting(&key.id);
        // El código del dedo y, detrás, los demás que reposan aquí.
        let mut codes = own.code().to_owned();
        for other in resting.iter().filter(|other| **other != own) {
            codes += &format!("+{}", other.code());
        }
        let top = cy - key.h * UNIT / 2.0;
        drawn += &text(cx, top + 12.0, 9.0, "", &codes);
        if !resting.is_empty() {
            let bottom = cy + key.h * UNIT / 2.0;
            drawn += &format!(
                "<circle class=\"rest\" cx=\"{}\" cy=\"{}\" r=\"3.5\" fill=\"#222222\"/>\n",
                n(cx),
                n(bottom - 10.0)
            );
        }
    }
    drawn + "</g>\n"
}

/// El teclado dibujado; del mismo teclado salen los mismos bytes. Con
/// `with_fingers`, cada dedo tiene su color y su código, y sus reposos una
/// marca.
pub fn draw(keyboard: &Keyboard, with_fingers: bool) -> String {
    let [left, top, right, bottom] = bounds(keyboard.keys());
    let (width, height) = (right - left + 2.0 * MARGIN, bottom - top + 2.0 * MARGIN);
    let view = [left - MARGIN, top - MARGIN, width, height]
        .map(n)
        .join(" ");
    let mut drawn = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{view}\" width=\"{}\" \
         height=\"{}\" font-family=\"sans-serif\" text-anchor=\"middle\">\n\
         <title>{}</title>\n",
        n(width),
        n(height),
        escaped(keyboard.name())
    );
    for key in keyboard.keys() {
        drawn += &group(keyboard, key, with_fingers);
    }
    drawn + "</svg>\n"
}
