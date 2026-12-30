//! El archivo de un perfil, `ZKA-EFFORT`: se lee con las mismas reglas que un
//! teclado, y del mismo perfil salen siempre los mismos bytes.

use crate::keyboard::json::{self, invalid, Fields, Value};
use crate::keyboard::{Finger, ReadError, ReadProblem};

use super::{
    parse_hundredths, valid_name, written, Factory, Formula, Profile, MOST_WEIGHT, WHOLE_TARGET,
};

/// El nombre del formato.
pub const FORMAT: &str = "ZKA-EFFORT";
/// Su versión.
pub const VERSION: u32 = 1;
/// Lo que se admite de un archivo de perfil.
pub const MAX_BYTES: usize = 64 << 10;

/// Un número de 0 a `most`, en centésimas exactas.
fn hundredths(value: &Value, place: &str, most: u32) -> Result<u32, ReadError> {
    let Value::Number(_, text) = value else {
        return Err(invalid(place, ReadProblem::Type));
    };
    let found = parse_hundredths(text).filter(|found| *found <= most);
    found.ok_or_else(|| invalid(place, ReadProblem::Value))
}

fn weight(fields: &mut Fields, name: &str) -> Result<u32, ReadError> {
    let (place, value) = fields.take(name)?;
    hundredths(&value, &place, MOST_WEIGHT)
}

fn table(fields: &mut Fields, name: &str) -> Result<[u32; 3], ReadError> {
    let (place, value) = fields.take(name)?;
    let items = value.list(&place)?;
    let found: Result<Vec<u32>, _> = items
        .iter()
        .enumerate()
        .map(|(at, item)| hundredths(item, &format!("{place}[{at}]"), MOST_WEIGHT))
        .collect();
    <[u32; 3]>::try_from(found?).map_err(|_| invalid(&place, ReadProblem::Type))
}

/// Diez números, uno por dedo.
fn by_finger(value: Value, place: &str, most: u32) -> Result<[u32; 10], ReadError> {
    let mut fields = Fields::new(value, place)?;
    let mut found = [0; 10];
    for (own, finger) in found.iter_mut().zip(Finger::ALL) {
        let (at, value) = fields.take(finger.code())?;
        *own = hundredths(&value, &at, most)?;
    }
    fields.end()?;
    Ok(found)
}

/// Un texto que es uno de los admitidos.
fn one_of<T>(
    fields: &mut Fields,
    name: &str,
    admitted: impl Fn(&str) -> Option<T>,
) -> Result<T, ReadError> {
    let (place, value) = fields.take(name)?;
    let text = value.text(&place)?;
    admitted(&text).ok_or_else(|| invalid(&place, ReadProblem::Value))
}

impl Profile {
    /// Lee un perfil de su archivo, de 64 KiB como mucho.
    pub fn from_json(bytes: &[u8]) -> Result<Self, ReadError> {
        if bytes.len() > MAX_BYTES {
            let max_bytes = MAX_BYTES;
            return Err(ReadError::TooLarge { max_bytes });
        }
        let document = json::document(json::text(bytes)?)?;
        let mut fields = Fields::new(document, "")?;
        // Antes que lo demás: otra versión puede traer campos desconocidos.
        let (place, format) = fields.take("format")?;
        let format = format.text(&place)?;
        if format != FORMAT {
            return Err(ReadError::Format(format));
        }
        match fields.take("version")? {
            (_, Value::Number(_, text)) if text == VERSION.to_string() => {}
            (_, Value::Number(_, text)) => return Err(ReadError::Version(text)),
            (place, _) => return Err(invalid(&place, ReadProblem::Type)),
        }
        let name = one_of(&mut fields, "name", |name| {
            valid_name(name).then(|| name.to_owned())
        })?;
        let base = one_of(&mut fields, "copied_from", Factory::from_id)?;
        let formula = one_of(&mut fields, "formula", Formula::from_id)?;
        let (place, fingers) = fields.take("fingers")?;
        let fingers = by_finger(fingers, &place, MOST_WEIGHT)?;
        let (place, movements) = fields.take("movements")?;
        let mut movements = Fields::new(movements, &place)?;
        let up = weight(&mut movements, "up")?;
        let down = weight(&mut movements, "down")?;
        let side = weight(&mut movements, "side")?;
        movements.end()?;
        let (place, penalties) = fields.take("penalties")?;
        let mut penalties = Fields::new(penalties, &place)?;
        let same_finger = table(&mut penalties, "same_finger")?;
        let pinky_ring = table(&mut penalties, "pinky_ring")?;
        let ring_middle = table(&mut penalties, "ring_middle")?;
        let middle_index = table(&mut penalties, "middle_index")?;
        let lsb = weight(&mut penalties, "lsb")?;
        penalties.end()?;
        let target = match fields.optional("target") {
            None => None,
            Some((place, value)) => {
                let target = by_finger(value, &place, WHOLE_TARGET)?;
                if target.iter().sum::<u32>() != WHOLE_TARGET {
                    return Err(invalid(&place, ReadProblem::Value));
                }
                Some(target)
            }
        };
        fields.end()?;
        Ok(Self {
            name,
            base,
            formula,
            fingers,
            up,
            down,
            side,
            same_finger,
            pinky_ring,
            ring_middle,
            middle_index,
            lsb,
            target,
        })
    }

    /// El archivo del perfil, con final de línea `LF`.
    pub fn to_json(&self) -> String {
        let by_finger = |values: [u32; 10]| {
            let each = Finger::ALL.into_iter().zip(values);
            let each =
                each.map(|(finger, value)| format!("\"{}\":{}", finger.code(), written(value)));
            format!("{{{}}}", each.collect::<Vec<_>>().join(","))
        };
        let table = |cells: [u32; 3]| format!("[{}]", cells.map(written).join(","));
        let quoted = |text: &str| serde_json::Value::from(text).to_string();
        let target = self.target.map_or_else(String::new, |target| {
            format!(",\n \"target\":{}", by_finger(target))
        });
        format!(
            "{{\"format\":\"{FORMAT}\",\"version\":{VERSION},\"name\":{name},\
             \"copied_from\":\"{base}\",\n \
             \"formula\":\"{formula}\",\n \
             \"fingers\":{fingers},\n \
             \"movements\":{{\"up\":{up},\"down\":{down},\"side\":{side}}},\n \
             \"penalties\":{{\"same_finger\":{same},\"pinky_ring\":{pinky},\
             \"ring_middle\":{ring},\n  \"middle_index\":{middle},\"lsb\":{lsb}}}{target}}}\n",
            name = quoted(&self.name),
            base = self.base.id(),
            formula = self.formula.id(),
            fingers = by_finger(self.fingers),
            up = written(self.up),
            down = written(self.down),
            side = written(self.side),
            same = table(self.same_finger),
            pinky = table(self.pinky_ring),
            ring = table(self.ring_middle),
            middle = table(self.middle_index),
            lsb = written(self.lsb),
        )
    }
}
