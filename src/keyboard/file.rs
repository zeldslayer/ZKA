//! El formato propio, `ZKA-KEYBOARD`: un JSON por teclado, con una tecla, un
//! dedo y una letra por línea. Del mismo teclado salen siempre los mismos bytes.

use super::json::{self, inside, invalid, Fields, Value};
use super::{
    Finger, Function, Geometry, Key, Keyboard, Legend, Level, ReadError, ReadProblem, Slot, Stagger,
};

pub(super) const FORMAT: &str = "ZKA-KEYBOARD";
/// La que se escribe. La 1 se sigue leyendo.
pub(super) const VERSION: u32 = 2;

/// Las funciones que no llevan más datos.
const FUNCTIONS: [(&str, Function); 4] = [
    ("enter", Function::Enter),
    ("shift", Function::Shift),
    ("altgr", Function::AltGr),
    ("caps", Function::Caps),
];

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

/// Una cosa de un sitio.
fn item(legend: &Legend) -> String {
    match legend {
        Legend::Text(text) => format!("{{\"text\":{}}}", quoted(text)),
        Legend::Label(label) => format!("{{\"label\":{}}}", quoted(label)),
        Legend::Dead(mark) => format!("{{\"dead\":{}}}", quoted(&mark.to_string())),
        Legend::Function(Function::Layer(name)) => {
            format!("{{\"function\":\"layer\",\"layer\":{}}}", quoted(name))
        }
        Legend::Function(function) => {
            let name = function.name().to_ascii_lowercase();
            format!("{{\"function\":\"{name}\"}}")
        }
    }
}

impl Keyboard {
    /// Una línea por tecla que lleva algo en esa capa.
    fn entries(&self, layer: Option<&str>) -> Vec<String> {
        let mut found = Vec::new();
        for key in self.keys() {
            let levels: Vec<String> = Level::ALL
                .into_iter()
                .filter_map(|level| {
                    let cell = self.cell(&key.id, Slot { layer, level })?;
                    let value = cell.as_ref().map_or("null".to_owned(), item);
                    Some(format!("\"{}\":{value}", level.name()))
                })
                .collect();
            if !levels.is_empty() {
                found.push(format!("{}:{{{}}}", quoted(&key.id), levels.join(",")));
            }
        }
        found
    }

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
        let layers = self.layers().into_iter().filter_map(|name| {
            let entries = self.entries(Some(name));
            (!entries.is_empty()).then(|| format!("{}:{}", quoted(name), lines(entries)))
        });
        for key in self.keys() {
            let id = quoted(&key.id);
            if let Some(finger) = self.finger(&key.id) {
                fingers.push(format!("{id}:\"{}\"", finger.code()));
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
             \"letters\":{letters},\n \
             \"layers\":{layers}}}\n",
            name = quoted(self.name()),
            left = number(geometry.left_angle),
            right = number(geometry.right_angle),
            keys = keys.join(",\n   "),
            fingers = lines(fingers),
            rest = rest.join(","),
            letters = lines(self.entries(None)),
            layers = lines(layers.collect()),
        )
    }
}

/// Se mira antes que lo demás: un archivo de otra versión puede traer campos
/// que aquí no se conocen.
fn header(fields: &mut Fields) -> Result<u32, ReadError> {
    let (place, format) = fields.take("format")?;
    let format = format.text(&place)?;
    if format != FORMAT {
        return Err(ReadError::Format(format));
    }
    match fields.take("version")? {
        (_, Value::Number(_, written)) if written == "1" => Ok(1),
        (_, Value::Number(_, written)) if written == VERSION.to_string() => Ok(VERSION),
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

/// Una cosa de un sitio en la versión 2.
fn read_item(value: Value, place: &str) -> Result<Legend, ReadError> {
    let mut fields = Fields::new(value, place)?;
    let text = fields.optional("text");
    let label = fields.optional("label");
    let dead = fields.optional("dead");
    let function = fields.optional("function");
    let legend = match (text, label, dead, function) {
        (Some((at, text)), None, None, None) => Legend::Text(text.text(&at)?),
        (None, Some((at, label)), None, None) => Legend::Label(label.text(&at)?),
        (None, None, Some((at, dead)), None) => {
            let dead = dead.text(&at)?;
            let mut chars = dead.chars();
            match (chars.next(), chars.next()) {
                (Some(mark), None) => Legend::Dead(mark),
                _ => return Err(invalid(&at, ReadProblem::Value)),
            }
        }
        (None, None, None, Some((at, name))) => {
            let name = name.text(&at)?;
            if name == "layer" {
                let (at, layer) = fields.take("layer")?;
                Legend::Function(Function::Layer(layer.text(&at)?))
            } else {
                let found = FUNCTIONS.into_iter().find(|function| function.0 == name);
                Legend::Function(found.ok_or_else(|| invalid(&at, ReadProblem::Value))?.1)
            }
        }
        _ => {
            // Un campo que no se conoce dice más que el tipo.
            fields.end()?;
            return Err(invalid(place, ReadProblem::Type));
        }
    };
    fields.end()?;
    Ok(legend)
}

/// Pone los niveles de una tecla en una capa, en la versión 2.
fn read_levels(
    keyboard: &mut Keyboard,
    id: &str,
    layer: Option<&str>,
    value: Value,
    place: &str,
) -> Result<(), ReadError> {
    let model = |place: &str, error| invalid(place, ReadProblem::Model(error));
    if keyboard.position(id).is_none() {
        let unknown = super::KeyboardError::UnknownKey(id.to_owned());
        return Err(model(place, unknown));
    }
    let levels = value.object(place)?;
    if levels.is_empty() {
        return Err(invalid(place, ReadProblem::Type));
    }
    for (name, value) in levels {
        let at = inside(place, &name);
        let level = Level::from_name(&name).ok_or_else(|| invalid(&at, ReadProblem::Unknown))?;
        let slot = Slot { layer, level };
        let done = match value {
            // Solo se anula un nivel con mayúscula.
            Value::Null if matches!(level, Level::Shift | Level::ShiftAltGr) => {
                keyboard.silence(id, slot)
            }
            value => {
                let legend = read_item(value, &at)?;
                keyboard.set_slot(id, slot, Some(legend))
            }
        };
        done.map_err(|error| model(&at, error))?;
    }
    Ok(())
}

/// Lo que lleva una tecla en la versión 1: un solo campo, `text` o `label`.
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
        Self::read_json(bytes).map(|read| read.0)
    }

    /// Como [`Keyboard::from_json`], y con la versión del archivo.
    pub fn read_json(bytes: &[u8]) -> Result<(Self, u32), ReadError> {
        // Si no es un teclado pero KLE sí lo lee, es de KLE.
        Self::read(bytes).map_err(|error| match super::kle::import(bytes, None) {
            Ok(_) => ReadError::Kle,
            Err(_) => error,
        })
    }

    fn read(bytes: &[u8]) -> Result<(Self, u32), ReadError> {
        let document = json::document(json::text(bytes)?)?;
        let mut fields = Fields::new(document, "")?;
        let version = header(&mut fields)?;
        let (place, name) = fields.take("name")?;
        let name = name.text(&place)?;
        let geometry = read_geometry(fields.take("geometry")?.1)?;
        let (place, fingering) = fields.take("fingering")?;
        let mut fingering = Fields::new(fingering, &place)?;
        let fingers = fingering.take("fingers")?;
        let rest = fingering.take("rest")?;
        fingering.end()?;
        let letters = fields.take("letters")?;
        let layers = (version > 1).then(|| fields.take("layers")).transpose()?;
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
        for (id, value) in letters.1.object(&letters.0)? {
            let at = inside(&letters.0, &id);
            if version > 1 {
                read_levels(&mut found, &id, None, value, &at)?;
            } else {
                let legend = read_legend(value, &at)?;
                found.set_legend(&id, Some(legend)).map_err(model(&at))?;
            }
        }
        if let Some((place, layers)) = layers {
            for (name, keys) in layers.object(&place)? {
                let at = inside(&place, &name);
                let keys = keys.object(&at)?;
                if keys.is_empty() {
                    return Err(invalid(&at, ReadProblem::Type));
                }
                for (id, value) in keys {
                    let at = inside(&at, &id);
                    read_levels(&mut found, &id, Some(&name), value, &at)?;
                }
            }
        }
        Ok((found, version))
    }
}
