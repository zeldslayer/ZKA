//! El formato propio, `ZKA-KEYBOARD`: un JSON por teclado, con una tecla, un
//! dedo y una letra por línea. Del mismo teclado salen siempre los mismos bytes.

use super::{Finger, Key, Keyboard, Legend, Stagger};

pub(super) const FORMAT: &str = "ZKA-KEYBOARD";
pub(super) const VERSION: u32 = 1;

/// El nombre de cada escalonado.
const STAGGERS: [(Stagger, &str); 3] = [
    (Stagger::Row, "row"),
    (Stagger::Column, "column"),
    (Stagger::None, "none"),
];

impl Stagger {
    /// `row`, `column` o `none`.
    pub fn name(self) -> &'static str {
        STAGGERS[self as usize].1
    }
}

/// Una cadena de JSON.
pub(super) fn quoted(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}

/// La forma más corta que da el mismo número; los enteros, sin punto.
pub(super) fn number(value: f64) -> String {
    // El cero no lleva signo.
    if value == 0.0 {
        return "0".to_owned();
    }
    value.to_string()
}

fn key_line(key: &Key) -> String {
    let [x, y, w, h, angle] = [key.x, key.y, key.w, key.h, key.angle].map(number);
    let mut line = format!(
        "{{\"id\":{},\"x\":{x},\"y\":{y},\"w\":{w},\"h\":{h},\"angle\":{angle}",
        quoted(&key.id)
    );
    if let Some(extra) = key.extra {
        line += &format!(",\"extra\":[{}]", extra.map(number).join(","));
    }
    if key.shared_thumb {
        line += ",\"shared_thumb\":true";
    }
    line + "}"
}

/// Un objeto con una entrada por línea.
fn lines(entries: Vec<String>) -> String {
    if entries.is_empty() {
        return "{}".to_owned();
    }
    format!("{{\n   {}}}", entries.join(",\n   "))
}

impl Keyboard {
    /// El archivo del teclado, con final de línea `LF`.
    pub fn to_json(&self) -> String {
        let geometry = self.geometry();
        let stagger = geometry
            .stagger
            .map_or("null".to_owned(), |stagger| quoted(stagger.name()));
        let split = geometry
            .split
            .map_or("null".to_owned(), |split| split.to_string());
        let keys: Vec<String> = self.keys().iter().map(key_line).collect();
        let mut fingers = Vec::new();
        let mut letters = Vec::new();
        for key in self.keys() {
            let id = quoted(&key.id);
            if let Some(finger) = self.finger(&key.id) {
                fingers.push(format!("{id}:\"{}\"", finger.code()));
            }
            match self.legend(&key.id) {
                Some(Legend::Text(text)) => {
                    letters.push(format!("{id}:{{\"text\":{}}}", quoted(text)));
                }
                Some(Legend::Label(label)) => {
                    letters.push(format!("{id}:{{\"label\":{}}}", quoted(label)));
                }
                None => {}
            }
        }
        let rest: Vec<String> = Finger::ALL
            .into_iter()
            .filter_map(|finger| {
                let id = quoted(self.rest(finger)?);
                Some(format!("\"{}\":{id}", finger.code()))
            })
            .collect();
        format!(
            "{{\"format\":\"{FORMAT}\",\"version\":{VERSION},\"name\":{name},\n \
             \"geometry\":{{\"stagger\":{stagger},\"split\":{split},\
             \"hands\":{{\"left\":{left},\"right\":{right}}},\n  \
             \"keys\":[\n   {keys}]}},\n \
             \"fingering\":{{\"fingers\":{fingers},\n  \
             \"rest\":{{{rest}}}}},\n \
             \"letters\":{letters}}}\n",
            name = quoted(self.name()),
            left = number(geometry.left_angle),
            right = number(geometry.right_angle),
            keys = keys.join(",\n   "),
            fingers = lines(fingers),
            rest = rest.join(","),
            letters = lines(letters),
        )
    }
}
