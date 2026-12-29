//! El dibujo del teclado: un SVG autónomo, sin guiones ni recursos externos.

use unicode_segmentation::UnicodeSegmentation;

use super::{Key, Keyboard, Legend, Level, Slot};

/// Unidades del dibujo por `u`, y el margen de un cuarto de `u`.
const UNIT: f64 = 54.0;
const MARGIN: f64 = UNIT / 4.0;
/// Lo que se encoge cada lado, para que las teclas no se toquen.
const GAP: f64 = 2.0;
/// La letra más pequeña que se dibuja.
const SMALLEST: f64 = 7.0;

/// Un color claro por dedo, en el orden de `Finger::ALL`: «Pastel», el tema claro
/// de la ventana (`ventana/ui/src/colores.ts`).
const COLOURS: [&str; 10] = [
    "#f8a49d", "#f1c781", "#c7f0ac", "#79daf7", "#bdbdc5", "#bdbdc5", "#caf1fe", "#c7f0ac",
    "#f1c781", "#f8a49d",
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

fn text(x: f64, y: f64, size: f64, more: &str, content: &str) -> String {
    format!(
        "<text x=\"{}\" y=\"{}\" font-size=\"{}\"{more}>{}</text>\n",
        n(x),
        n(y),
        n(size),
        escaped(content)
    )
}

/// Ocupa un em entero: CJK, kana, formas de ancho completo y emoji.
fn wide(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{115f}' | '\u{2600}'..='\u{27bf}' | '\u{2b00}'..='\u{2bff}'
        | '\u{2e80}'..='\u{a4cf}' | '\u{ac00}'..='\u{d7a3}' | '\u{f900}'..='\u{faff}'
        | '\u{fe30}'..='\u{fe4f}' | '\u{ff00}'..='\u{ff60}' | '\u{ffe0}'..='\u{ffe6}'
        | '\u{1f000}'..='\u{1faff}' | '\u{20000}'..='\u{3fffd}')
}

/// Lo que ocupa un grafema, en em, contado por lo alto.
fn ems(grapheme: &str) -> f64 {
    if grapheme.chars().any(wide) {
        1.0
    } else {
        0.7
    }
}

/// El tamaño y lo que se escribe de un texto para que no se salga de su tecla:
/// se reduce hasta `SMALLEST` y, si aún no cabe, se recorta con `…`. `None` si
/// no cabe nada.
fn fitted(content: &str, key: &Key, largest: f64) -> Option<(f64, String)> {
    let [width, height] = [key.w, key.h].map(|side| side * UNIT - 4.0 * GAP);
    fitted_in(content, width, height, largest)
}

/// El tamaño y lo que se escribe de un texto en un hueco de ese ancho y ese
/// alto, contando cada letra por 0,7 em: se reduce desde `largest` y, si aún no
/// cabe, se recorta con `…`. `None` si no cabe nada.
pub fn fitted_in(content: &str, width: f64, height: f64, largest: f64) -> Option<(f64, String)> {
    if height < SMALLEST {
        return None;
    }
    let total: f64 = content.graphemes(true).map(ems).sum();
    let size = (width / total).min(largest).min(height);
    if size >= SMALLEST {
        return Some((size, content.to_owned()));
    }
    let mut room = width / SMALLEST - ems("…");
    if room < 0.0 {
        return None;
    }
    let kept = content.graphemes(true).take_while(|grapheme| {
        room -= ems(grapheme);
        room >= 0.0
    });
    Some((SMALLEST, kept.chain(["…"]).collect()))
}

/// Lo puesto en los otros niveles, cada uno en su esquina y más pequeño.
fn corners(
    keyboard: &Keyboard,
    key: &Key,
    with_fingers: bool,
    layer: Option<&str>,
    cut: &mut Vec<String>,
) -> String {
    let (cx, cy) = (key.x * UNIT, key.y * UNIT);
    let (half, high) = (key.w * UNIT / 2.0, key.h * UNIT / 2.0);
    let (left, right) = (cx - half + GAP + 3.0, cx + half - GAP - 3.0);
    // Con dedos, arriba va su código.
    let top = cy - high + if with_fingers { 23.0 } else { 14.0 };
    let bottom = cy + high - GAP - 4.0;
    let places = [
        (Level::Shift, left, top, "start"),
        (Level::ShiftAltGr, right, top, "end"),
        (Level::AltGr, right, bottom, "end"),
    ];
    let mut drawn = String::new();
    for (level, x, y, anchor) in places {
        let slot = Slot { layer, level };
        let Some(content) = keyboard.explicit(&key.id, slot).map(Legend::face) else {
            continue;
        };
        let found = fitted_in(&content, half - 3.0 * GAP, half * 2.0 - 4.0 * GAP, 11.0);
        if found.as_ref().is_none_or(|(_, shown)| *shown != content) {
            cut.push(content);
        }
        if let Some((size, shown)) = found {
            let anchor = format!(" text-anchor=\"{anchor}\"");
            drawn += &text(x, y, size, &anchor, &shown);
        }
    }
    drawn
}

fn group(keyboard: &Keyboard, key: &Key, with_fingers: bool, layer: Option<&str>) -> String {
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
    let shapes = key.rectangles(UNIT);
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
    // Lo que no se ve entero en la tecla.
    let mut cut: Vec<String> = Vec::new();
    let mut labels = String::new();
    let plain = Slot {
        layer,
        level: Level::Plain,
    };
    if let Some(legend) = keyboard.explicit(&key.id, plain).map(Legend::face) {
        let largest = if legend.graphemes(true).count() == 1 {
            22.0
        } else {
            14.0
        };
        let found = fitted(&legend, key, largest);
        if found.as_ref().is_none_or(|(_, shown)| *shown != legend) {
            cut.push(legend.clone());
        }
        if let Some((size, shown)) = found {
            labels += &text(cx, cy, size, " dy=\"0.35em\"", &shown);
        }
    }
    labels += &corners(keyboard, key, with_fingers, layer, &mut cut);
    if let Some(own) = finger {
        let resting = keyboard.resting(&key.id);
        // El código del dedo y, detrás, los demás que reposan aquí.
        let mut codes = own.code().to_owned();
        for other in resting.iter().filter(|other| **other != own) {
            codes += &format!("+{}", other.code());
        }
        // La línea de los códigos va a 12 unidades del borde de arriba.
        let top = cy - key.h * UNIT / 2.0;
        let found = fitted(&codes, key, 9.0).filter(|_| key.h * UNIT >= 14.0);
        if found.as_ref().is_none_or(|(_, shown)| *shown != codes) {
            cut.push(codes.clone());
        }
        if let Some((size, shown)) = found {
            labels += &text(cx, top + 12.0, size, "", &shown);
        }
        if !resting.is_empty() {
            let bottom = cy + key.h * UNIT / 2.0;
            drawn += &format!(
                "<circle class=\"rest\" cx=\"{}\" cy=\"{}\" r=\"3.5\" fill=\"#222222\"/>\n",
                n(cx),
                n(bottom - 10.0)
            );
        }
    }
    if !cut.is_empty() {
        drawn += &format!("<title>{}</title>\n", escaped(&cut.join(" ")));
    }
    drawn + &labels + "</g>\n"
}

/// El teclado dibujado; del mismo teclado salen los mismos bytes. Con
/// `with_fingers`, cada dedo tiene su color y su código, y sus reposos una
/// marca.
pub fn draw(keyboard: &Keyboard, with_fingers: bool) -> String {
    draw_layer(keyboard, with_fingers, None)
}

/// Como [`draw`], con lo de una capa en vez de la base (`None`).
pub fn draw_layer(keyboard: &Keyboard, with_fingers: bool, layer: Option<&str>) -> String {
    let [left, top, right, bottom] = keyboard.bounds(UNIT);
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
        drawn += &group(keyboard, key, with_fingers, layer);
    }
    drawn + "</svg>\n"
}
