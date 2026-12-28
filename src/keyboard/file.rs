//! El formato propio, `ZKA-KEYBOARD`: un JSON por teclado, con una tecla, un
//! dedo y una letra por línea. Del mismo teclado salen siempre los mismos bytes.

use super::json::{self, inside, invalid, Fields, Value};
use super::{Finger, Geometry, Key, Keyboard, Legend, ReadError, ReadProblem, Stagger};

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
                Some(Legend::Dead(_) | Legend::Function(_)) => {}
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

/// Se mira antes que lo demás: un archivo de otra versión puede traer campos
/// que aquí no se conocen.
fn header(fields: &mut Fields) -> Result<(), ReadError> {
    let (place, format) = fields.take("format")?;
    let format = format.text(&place)?;
    if format != FORMAT {
        return Err(ReadError::Format(format));
    }
    match fields.take("version")? {
        (_, Value::Number(_, written)) if written == VERSION.to_string() => Ok(()),
        (_, Value::Number(_, written)) => Err(ReadError::Version(written)),
        (place, _) => Err(invalid(&place, ReadProblem::Type)),
    }
}

fn read_key(value: Value, place: &str) -> Result<Key, ReadError> {
    let mut fields = Fields::new(value, place)?;
    let (at, id) = fields.take("id")?;
    let id = id.text(&at)?;
    let mut number = |name| {
        let (at, value) = fields.take(name)?;
        value.number(&at)
    };
    let (x, y) = (number("x")?, number("y")?);
    let (w, h) = (number("w")?, number("h")?);
    let angle = number("angle")?;
    let extra = fields.optional("extra").map(|(at, value)| {
        let items = value.list(&at)?;
        let numbers: Result<Vec<f64>, _> = items.iter().map(|item| item.number(&at)).collect();
        <[f64; 4]>::try_from(numbers?).map_err(|_| invalid(&at, ReadProblem::Type))
    });
    let shared = fields.optional("shared_thumb");
    let shared_thumb = shared.map(|(at, value)| value.boolean(&at));
    let key = Key {
        id,
        x,
        y,
        w,
        h,
        angle,
        extra: extra.transpose()?,
        shared_thumb: shared_thumb.transpose()?.unwrap_or(false),
    };
    fields.end()?;
    Ok(key)
}

fn read_geometry(value: Value) -> Result<Geometry, ReadError> {
    let mut fields = Fields::new(value, "geometry")?;
    let stagger = match fields.take("stagger")? {
        (_, Value::Null) => None,
        (place, value) => {
            let name = value.text(&place)?;
            let found = STAGGERS.iter().find(|stagger| stagger.1 == name);
            Some(found.ok_or_else(|| invalid(&place, ReadProblem::Value))?.0)
        }
    };
    let split = match fields.take("split")? {
        (_, Value::Null) => None,
        (place, value) => Some(value.boolean(&place)?),
    };
    let (place, hands) = fields.take("hands")?;
    let mut hands = Fields::new(hands, &place)?;
    let mut hand = |name| {
        let (at, value) = hands.take(name)?;
        value.number(&at)
    };
    let (left_angle, right_angle) = (hand("left")?, hand("right")?);
    hands.end()?;
    let (place, keys) = fields.take("keys")?;
    let keys = keys.list(&place)?.into_iter().enumerate();
    let keys = keys.map(|(at, key)| read_key(key, &format!("{place}[{at}]")));
    let geometry = Geometry {
        stagger,
        split,
        left_angle,
        right_angle,
        keys: keys.collect::<Result<_, _>>()?,
    };
    fields.end()?;
    Ok(geometry)
}

/// Lo que lleva una tecla: un solo campo, `text` o `label`.
fn read_legend(value: Value, place: &str) -> Result<Legend, ReadError> {
    let mut fields = Fields::new(value, place)?;
    let text = fields.optional("text");
    let label = fields.optional("label");
    fields.end()?;
    match (text, label) {
        (Some((at, text)), None) => Ok(Legend::Text(text.text(&at)?)),
        (None, Some((at, label))) => Ok(Legend::Label(label.text(&at)?)),
        _ => Err(invalid(place, ReadProblem::Type)),
    }
}

impl Keyboard {
    /// Lee un teclado del formato propio, de 4 MiB como mucho.
    pub fn from_json(bytes: &[u8]) -> Result<Self, ReadError> {
        // Si no es un teclado pero KLE sí lo lee, es de KLE.
        Self::read(bytes).map_err(|error| match super::kle::import(bytes, None) {
            Ok(_) => ReadError::Kle,
            Err(_) => error,
        })
    }

    fn read(bytes: &[u8]) -> Result<Self, ReadError> {
        let document = json::document(json::text(bytes)?)?;
        let mut fields = Fields::new(document, "")?;
        header(&mut fields)?;
        let (place, name) = fields.take("name")?;
        let name = name.text(&place)?;
        let geometry = read_geometry(fields.take("geometry")?.1)?;
        let (place, fingering) = fields.take("fingering")?;
        let mut fingering = Fields::new(fingering, &place)?;
        let fingers = fingering.take("fingers")?;
        let rest = fingering.take("rest")?;
        fingering.end()?;
        let letters = fields.take("letters")?;
        fields.end()?;

        let model = |place: &str| {
            let place = place.to_owned();
            move |error| invalid(&place, ReadProblem::Model(error))
        };
        let mut found = Keyboard::new(&name, geometry).map_err(model("geometry"))?;
        for (id, finger) in fingers.1.object(&fingers.0)? {
            let at = inside(&fingers.0, &id);
            let code = finger.text(&at)?;
            let finger =
                Finger::from_code(&code).ok_or_else(|| invalid(&at, ReadProblem::Value))?;
            found.assign(&id, Some(finger)).map_err(model(&at))?;
        }
        for (code, id) in rest.1.object(&rest.0)? {
            let at = inside(&rest.0, &code);
            let finger =
                Finger::from_code(&code).ok_or_else(|| invalid(&at, ReadProblem::Unknown))?;
            let id = id.text(&at)?;
            found.set_rest(finger, Some(&id)).map_err(model(&at))?;
        }
        for (id, legend) in letters.1.object(&letters.0)? {
            let at = inside(&letters.0, &id);
            let legend = read_legend(legend, &at)?;
            found.set_legend(&id, Some(legend)).map_err(model(&at))?;
        }
        Ok(found)
    }
}
