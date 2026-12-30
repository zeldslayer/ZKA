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
pub const COLOURS: [&str; 10] = [
    "#f8a49d", "#f1c781", "#c7f0ac", "#79daf7", "#bdbdc5", "#bdbdc5", "#caf1fe", "#c7f0ac",
    "#f1c781", "#f8a49d",
];

/// Los de las teclas en que no reposa nadie.
pub const OTHER_COLOURS: [&str; 10] = [
    "#ec9993", "#e5bc76", "#bce4a1", "#6dcfeb", "#b2b2ba", "#b2b2ba", "#bfe6f2", "#bce4a1",
    "#e5bc76", "#ec9993",
];

/// Los nueve pasos de la carga, de 0 al máximo: «Azul», el tema claro de la
/// ventana.
pub const LOAD_COLOURS: [&str; 9] = [
    "#f2f7fd", "#d9ebfe", "#bfdefe", "#a6d0fd", "#8cc3fc", "#6ba8eb", "#4b8dda", "#2c71c9",
    "#0555b7",
];
/// La tecla sin carga que decir.
pub const NO_LOAD: &str = "#f1f2f4";
/// La letra sobre las teclas sin carga y bajo la escala.
pub const LETTER: &str = "#16181d";

/// La parte que hace una tecla.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyShare {
    /// Dónde cae en la escala, de 0 a 1.
    pub heat: f64,
    /// Como se escribe en la tecla.
    pub text: String,
}

/// Cómo se pinta una tecla por carga.
struct Tint<'a> {
    fill: String,
    letter: &'static str,
    share: Option<&'a str>,
}

/// El color a `heat` de los pasos, repartidos por igual.
fn along(heat: f64) -> String {
    let at = heat.clamp(0.0, 1.0) * (LOAD_COLOURS.len() - 1) as f64;
    let low = at.floor() as usize;
    let high = (low + 1).min(LOAD_COLOURS.len() - 1);
    let channel = |step: usize, at: usize| {
        let written = &LOAD_COLOURS[step][1 + 2 * at..3 + 2 * at];
        f64::from(u8::from_str_radix(written, 16).unwrap_or_default())
    };
    let mixed = (0..3).map(|c| {
        let (from, to) = (channel(low, c), channel(high, c));
        format!(
            "{:02x}",
            (from + (to - from) * (at - low as f64)).round() as u8
        )
    });
    format!("#{}", mixed.collect::<String>())
}

/// La letra, negra o blanca, que más contrasta con ese color (WCAG 2).
fn letter_on(fill: &str) -> &'static str {
    let part = |at: usize| {
        let written = &fill[1 + 2 * at..3 + 2 * at];
        let part = f64::from(u8::from_str_radix(written, 16).unwrap_or_default()) / 255.0;
        match part <= 0.04045 {
            true => part / 12.92,
            false => ((part + 0.055) / 1.055).powf(2.4),
        }
    };
    let light = 0.2126 * part(0) + 0.7152 * part(1) + 0.0722 * part(2);
    match (light + 0.05) / 0.05 >= 1.05 / (light + 0.05) {
        true => "#000000",
        false => "#ffffff",
    }
}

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

/// Dos palabras en dos líneas, con la letra de la que menos sitio tiene; `None`
/// si no son dos o alguna no cabe entera.
fn two_lines<'a>(content: &'a str, key: &Key, largest: f64) -> Option<(f64, [&'a str; 2])> {
    let (first, second) = content.split_once(' ')?;
    if second.contains(' ') {
        return None;
    }
    let mut size = largest.min((key.h * UNIT - 4.0 * GAP) / 2.0);
    for word in [first, second] {
        let (fits, shown) = fitted(word, key, size)?;
        if shown != word {
            return None;
        }
        size = fits;
    }
    Some((size, [first, second]))
}

/// Lo que ocupa una parte escrita, en em, con los avances de DejaVu Sans, que
/// es de las anchas.
fn share_ems(grapheme: &str) -> f64 {
    match grapheme {
        "," | "." | " " | "\u{a0}" => 0.32,
        "%" => 0.96,
        "<" => 0.84,
        digit if digit.bytes().all(|it| it.is_ascii_digit()) => 0.64,
        other => ems(other),
    }
}

/// La parte de la tecla, bajo lo que escribe y siempre entera: se encoge lo que
/// haga falta. El símbolo de AltGr va abajo a la derecha: entonces, a la
/// izquierda de él.
fn share_of(keyboard: &Keyboard, key: &Key, layer: Option<&str>, share: &str) -> String {
    let (cx, cy) = (key.x * UNIT, key.y * UNIT);
    let (width, height) = (key.w * UNIT, key.h * UNIT);
    let slot = Slot {
        layer,
        level: Level::AltGr,
    };
    let symbol = keyboard.explicit(&key.id, slot).and_then(|legend| {
        let (size, shown) = corner(&legend.face(), width / 2.0, width / 2.0)?;
        // Hay signos, como «@», de un em entero.
        Some(size * shown.graphemes(true).count() as f64)
    });
    let left = cx - width / 2.0 + GAP + 2.0;
    let (x, room, anchor) = match symbol {
        Some(symbol) => {
            let end = cx + width / 2.0 - GAP - 3.0 - symbol - 1.0;
            (left, end - left, " text-anchor=\"start\" dy=\"0.35em\"")
        }
        None => (cx, width - 4.0 * GAP, " dy=\"0.35em\""),
    };
    let ems: f64 = share.graphemes(true).map(share_ems).sum();
    let size = (room.max(1.0) / ems).min(9.0).min(height * 0.2);
    text(x, cy + height * 0.27, size, anchor, share)
}

/// Lo que cabe en una esquina de media tecla.
fn corner(content: &str, half: f64, high: f64) -> Option<(f64, String)> {
    fitted_in(content, half - 3.0 * GAP, high * 2.0 - 4.0 * GAP, 11.0)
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
        let found = corner(&content, half, half);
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

/// Una raya bajo la letra por cada dedo que reposa en la tecla, del color de
/// la letra, que hereda. Por carga es más fina y va más abajo, bajo la parte.
fn rest_marks(key: &Key, fingers: usize, load: bool) -> String {
    let (width, height, up) = match load {
        true => (18.0, 2.7, 7.0),
        false => (18.0, 3.6, 11.7),
    };
    // Con dos, una a cada lado del centro.
    let apart = width + 4.0;
    let first = key.x * UNIT - (width + apart * fingers.saturating_sub(1) as f64) / 2.0;
    let y = (key.y + key.h / 2.0) * UNIT - up;
    let line = |at: usize| {
        format!(
            "<rect class=\"rest\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>\n",
            n(first + apart * at as f64),
            n(y),
            n(width),
            n(height)
        )
    };
    (0..fingers).map(line).collect()
}

fn group(
    keyboard: &Keyboard,
    key: &Key,
    with_fingers: bool,
    layer: Option<&str>,
    tint: Option<&Tint<'_>>,
) -> String {
    let (cx, cy) = (key.x * UNIT, key.y * UNIT);
    let turn = if key.angle == 0.0 {
        String::new()
    } else {
        let angle = n(key.angle);
        format!(" transform=\"rotate({angle} {} {})\"", n(cx), n(cy))
    };
    let finger = keyboard.finger(&key.id).filter(|_| with_fingers);
    let resting = keyboard.resting(&key.id);
    let palette = if resting.is_empty() {
        OTHER_COLOURS
    } else {
        COLOURS
    };
    let colour = match tint {
        Some(tint) => tint.fill.as_str(),
        None => finger.map_or("#ffffff", |finger| palette[finger as usize]),
    };
    let letter = tint.map_or_else(String::new, |tint| format!(" fill=\"{}\"", tint.letter));
    let mut drawn = format!("<g id=\"{}\"{turn}{letter}>\n", key.id);
    let share = tint.and_then(|tint| tint.share);
    // Con su parte debajo, lo que escribe la tecla sube.
    let middle = if share.is_some() { cy - 5.0 } else { cy };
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
        let whole = found.as_ref().is_some_and(|(_, shown)| *shown == legend);
        let lines = (!whole).then(|| two_lines(&legend, key, largest));
        if let Some((size, words)) = lines.flatten() {
            for (word, half) in words.into_iter().zip([-0.5, 0.5]) {
                let y = middle + half * size;
                labels += &text(cx, y, size, " dy=\"0.35em\"", word);
            }
        } else {
            if !whole {
                cut.push(legend.clone());
            }
            if let Some((size, shown)) = found {
                labels += &text(cx, middle, size, " dy=\"0.35em\"", &shown);
            }
        }
    }
    if let Some(share) = share {
        labels += &share_of(keyboard, key, layer, share);
    }
    labels += &corners(keyboard, key, with_fingers, layer, &mut cut);
    if tint.is_some() || finger.is_some() {
        drawn += &rest_marks(key, resting.len(), tint.is_some());
    }
    if let Some(own) = finger {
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
        drawn += &group(keyboard, key, with_fingers, layer, None);
    }
    drawn + "</svg>\n"
}

/// El ancho mínimo de cada paso de la escala y lo que ocupa bajo el teclado.
const STEP: f64 = 52.0;
const SCALE_HEIGHT: f64 = 38.0;
/// Lo que ocupan la frase de lo que se ve y su letra.
const NOTE_HEIGHT: f64 = 18.0;
const NOTE_SIZE: f64 = 10.0;

/// El teclado de una capa coloreado por carga, con la parte de cada tecla y,
/// debajo, la escala. `shares` va en el orden de las teclas y `scale` son los
/// valores de los pasos; sin ellos no hay escala.
pub fn draw_load(
    keyboard: &Keyboard,
    layer: Option<&str>,
    shares: &[Option<KeyShare>],
    scale: &[String],
) -> String {
    draw_load_noted(keyboard, layer, shares, scale, None)
}

/// Como [`draw_load`], con una frase debajo de la escala.
pub fn draw_load_noted(
    keyboard: &Keyboard,
    layer: Option<&str>,
    shares: &[Option<KeyShare>],
    scale: &[String],
    note: Option<&str>,
) -> String {
    let [left, top, right, bottom] = keyboard.bounds(UNIT);
    let (keys, height) = (right - left + 2.0 * MARGIN, bottom - top + 2.0 * MARGIN);
    let step = (keys - 2.0 * MARGIN).max(STEP * scale.len() as f64) / scale.len().max(1) as f64;
    // La frase, contada por lo alto, tampoco se sale.
    let said = note.map_or(0.0, |note| {
        NOTE_SIZE * note.graphemes(true).map(share_ems).sum::<f64>()
    });
    let width = keys.max(said.max(step * scale.len() as f64) + 2.0 * MARGIN);
    let start = left - MARGIN - (width - keys) / 2.0;
    let scaled = height + if scale.is_empty() { 0.0 } else { SCALE_HEIGHT };
    let whole = scaled + if note.is_some() { NOTE_HEIGHT } else { 0.0 };
    let view = [start, top - MARGIN, width, whole].map(n).join(" ");
    let mut drawn = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{view}\" width=\"{}\" \
         height=\"{}\" font-family=\"sans-serif\" text-anchor=\"middle\">\n\
         <title>{}</title>\n",
        n(width),
        n(whole),
        escaped(keyboard.name())
    );
    for (at, key) in keyboard.keys().iter().enumerate() {
        let tint = match shares.get(at).and_then(Option::as_ref) {
            Some(share) => {
                let fill = along(share.heat);
                Tint {
                    letter: letter_on(&fill),
                    fill,
                    share: Some(&share.text),
                }
            }
            None => Tint {
                fill: NO_LOAD.to_owned(),
                letter: LETTER,
                share: None,
            },
        };
        drawn += &group(keyboard, key, false, layer, Some(&tint));
    }
    let first = start + (width - step * scale.len() as f64) / 2.0;
    let y = bottom + MARGIN;
    for (at, (value, colour)) in scale.iter().zip(LOAD_COLOURS).enumerate() {
        let x = first + step * at as f64;
        drawn += &format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"12\" fill=\"{colour}\"/>\n",
            n(x),
            n(y),
            n(step)
        );
        let letter = format!(" fill=\"{LETTER}\"");
        drawn += &text(x + step / 2.0, y + 26.0, 10.0, &letter, value);
    }
    if let Some(note) = note {
        let letter = format!(" fill=\"{LETTER}\"");
        let below = top - MARGIN + scaled + NOTE_HEIGHT - 8.0;
        drawn += &text(start + width / 2.0, below, NOTE_SIZE, &letter, note);
    }
    drawn + "</svg>\n"
}
