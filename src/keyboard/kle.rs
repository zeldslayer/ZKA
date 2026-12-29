//! KLE (keyboard-layout-editor.com): leer lo que guarda y escribir lo que abre.
//! La semántica es la de su editor (`serial.js`). El modelo no sabe de KLE.

use unicode_normalization::UnicodeNormalization;

use super::file::{number, quoted};
use super::json::{self, invalid, Value};
use super::{
    capital, is_text, Function, Geometry, Key, Keyboard, KeyboardError, Legend, Level, ReadError,
    ReadProblem, Slot,
};

/// Lo leído de un archivo de KLE.
#[derive(Debug, Clone, PartialEq)]
pub struct Imported {
    /// Sin dedos, reposos, `stagger` ni `split`.
    pub keyboard: Keyboard,
    /// Adornos, que no son teclas.
    pub decals: usize,
    /// Teclas fantasma, que no son teclas.
    pub ghosts: usize,
    /// Leyendas que no quedan, o que quedan recortadas.
    pub lost: usize,
    /// Rótulos que pasan a función.
    pub functions: usize,
    /// El nombre de los metadatos se tuvo que cambiar para usarlo.
    pub renamed: bool,
}

impl Imported {
    /// Alguna cifra está en más de una tecla: una puede ser del numérico, y
    /// KLE no guarda cuáles lo son.
    pub fn digits_repeat(&self) -> bool {
        let mut seen = std::collections::BTreeSet::new();
        self.keyboard.keys().iter().any(|key| {
            let slots = self.keyboard.slots(&key.id).into_iter();
            let digits: std::collections::BTreeSet<char> = slots
                .filter_map(|(_, legend)| match legend {
                    Legend::Text(text) if text.len() == 1 => text.chars().next(),
                    _ => None,
                })
                .filter(char::is_ascii_digit)
                .collect();
            digits.into_iter().any(|digit| !seen.insert(digit))
        })
    }
}

/// Lo que el editor arrastra de una tecla a otra.
struct State {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    /// Segundo rectángulo; ancho o alto 0 son los del primero.
    second: [f64; 4],
    angle: f64,
    /// Origen del giro.
    origin: (f64, f64),
    /// Alineación de las leyendas.
    alignment: usize,
    decal: bool,
    ghost: bool,
}

/// A seis decimales y sin cero con signo.
fn rounded(value: f64) -> f64 {
    (value * 1e6).round() / 1e6 + 0.0
}

impl State {
    fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
            second: [0.0; 4],
            angle: 0.0,
            origin: (0.0, 0.0),
            alignment: 4,
            decal: false,
            ghost: false,
        }
    }

    /// Las propiedades que preceden a una tecla.
    fn apply(&mut self, fields: &[(String, Value)], place: &str) -> Result<(), ReadError> {
        let number = |name: &str| {
            let found = fields.iter().find(|field| field.0 == name);
            found
                .map(|field| field.1.number(&format!("{place}.{name}")))
                .transpose()
        };
        if let Some(angle) = number("r")? {
            self.angle = angle;
        }
        // `rx` y `ry` vuelven al origen del grupo.
        let (rx, ry) = (number("rx")?, number("ry")?);
        if rx.is_some() || ry.is_some() {
            self.origin = (rx.unwrap_or(self.origin.0), ry.unwrap_or(self.origin.1));
            (self.x, self.y) = self.origin;
        }
        self.x += number("x")?.unwrap_or(0.0);
        self.y += number("y")?.unwrap_or(0.0);
        // Un ancho o un alto de 0 no cambia nada, como en el editor.
        let given = |name| Ok::<_, ReadError>(number(name)?.filter(|value| *value != 0.0));
        if let Some(w) = given("w")? {
            (self.w, self.second[2]) = (w, w);
        }
        if let Some(h) = given("h")? {
            (self.h, self.second[3]) = (h, h);
        }
        for (at, name) in ["x2", "y2", "w2", "h2"].into_iter().enumerate() {
            if let Some(value) = given(name)? {
                self.second[at] = value;
            }
        }
        if let Some(alignment) = number("a")? {
            let found = (0..ALIGNMENTS.len()).find(|at| *at as f64 == alignment);
            let place = format!("{place}.a");
            self.alignment = found.ok_or_else(|| invalid(&place, ReadProblem::Value))?;
        }
        for (name, value) in fields {
            let flag = || value.boolean(&format!("{place}.{name}"));
            match name.as_str() {
                "d" => self.decal = flag()?,
                "g" => self.ghost = flag()?,
                _ => {}
            }
        }
        Ok(())
    }

    /// La tecla que sale de lo acumulado.
    fn key(&self, id: String) -> Key {
        let (w, h) = (self.w, self.h);
        let [x2, y2, mut w2, mut h2] = self.second;
        if w2 == 0.0 {
            w2 = w;
        }
        if h2 == 0.0 {
            h2 = h;
        }
        let (dx, dy) = (
            self.x + w / 2.0 - self.origin.0,
            self.y + h / 2.0 - self.origin.1,
        );
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let second = [x2, y2, w2, h2].map(rounded);
        Key {
            id,
            x: rounded(self.origin.0 + cos * dx - sin * dy),
            y: rounded(self.origin.1 + sin * dx + cos * dy),
            w: rounded(w),
            h: rounded(h),
            angle: rounded(self.angle),
            extra: (second != [0.0, 0.0, rounded(w), rounded(h)]).then_some(second),
            shared_thumb: false,
        }
    }

    /// Tras una tecla, lo que solo valía para ella se olvida.
    fn advance(&mut self) {
        self.x += self.w;
        (self.w, self.h) = (1.0, 1.0);
        self.second = [0.0; 4];
        self.decal = false;
    }
}

/// El nombre y las filas: con el corchete de fuera o sin él.
fn rows(text: &str) -> Result<(Option<String>, Vec<Value>), ReadError> {
    let mut values = json::sequence(text)?;
    // Una fila no lleva listas dentro: si las hay, el corchete es el de fuera.
    let whole = |items: &[Value]| items.iter().any(|item| matches!(item, Value::List(_)));
    if matches!(values.as_slice(), [Value::List(items)] if whole(items)) {
        if let Some(Value::List(items)) = values.pop() {
            values = items;
        }
    }
    let mut name = None;
    if let Some(Value::Object(fields)) = values.first() {
        let ours = |field: &(String, Value)| {
            field.0 == "format" && matches!(&field.1, Value::Text(f) if f == super::file::FORMAT)
        };
        if fields.iter().any(ours) {
            return Err(ReadError::Zka);
        }
        let found = fields.iter().find(|field| field.0 == "name");
        if let Some((_, Value::Text(text))) = found {
            name = Some(text.clone());
        }
        values.remove(0);
    }
    Ok((name, values))
}

/// Dónde pone el editor cada trozo de la leyenda, según la alineación: 0 a 8
/// son la cara, de arriba a la izquierda a abajo a la derecha; 9 a 11, el
/// frente; -1 no se ve. Es la tabla `labelMap` de `serial.js`.
#[rustfmt::skip]
const ALIGNMENTS: [[i8; 12]; 8] = [
    [0, 6, 2, 8, 9, 11, 3, 5, 1, 4, 7, 10],
    [1, 7, -1, -1, 9, 11, 4, -1, -1, -1, -1, 10],
    [3, -1, 5, -1, 9, 11, -1, -1, 4, -1, -1, 10],
    [4, -1, -1, -1, 9, 11, -1, -1, -1, -1, -1, 10],
    [0, 6, 2, 8, 10, -1, 3, 5, 1, 4, 7, -1],
    [1, 7, -1, -1, 10, -1, 4, -1, -1, -1, -1, -1],
    [3, -1, 5, -1, 10, -1, -1, -1, 4, -1, -1, -1],
    [4, -1, -1, -1, 10, -1, -1, -1, -1, -1, -1, -1],
];

/// Las entidades de HTML que se descifran al leer, que el editor muestra así.
const ENTITIES: [(&str, char); 5] = [
    ("&lt;", '<'),
    ("&gt;", '>'),
    ("&amp;", '&'),
    ("&quot;", '"'),
    ("&nbsp;", '\u{a0}'),
];

/// Una sola pasada: `&amp;lt;` es `&lt;`.
fn decoded(mut text: &str) -> String {
    let mut found = String::new();
    while let Some(at) = text.find('&') {
        found.push_str(&text[..at]);
        text = &text[at..];
        let entity = ENTITIES.iter().find(|entity| text.starts_with(entity.0));
        let (length, c) = entity.map_or((1, '&'), |entity| (entity.0.len(), entity.1));
        found.push(c);
        text = &text[length..];
    }
    found + text
}

/// Escapa lo que el editor tomaría por HTML: `<` ante una letra, `/`, `!` o
/// `?`, y `&` ante una letra, una cifra o `#`.
fn escaped(legend: &str) -> String {
    let mut found = String::new();
    let mut rest = legend.chars().peekable();
    while let Some(c) = rest.next() {
        let next = rest.peek().copied();
        match c {
            '<' if next.is_some_and(|n| n.is_alphabetic() || "/!?".contains(n)) => {
                found.push_str("&lt;");
            }
            '&' if next.is_some_and(|n| n.is_alphanumeric() || n == '#') => {
                found.push_str("&amp;");
            }
            c => found.push(c),
        }
    }
    found
}

/// Un grafema que se escribe: no es una flecha, un símbolo técnico ni de uso
/// privado.
fn written_by_a_key(text: &str) -> bool {
    let symbol = |c: char| {
        matches!(c, '\u{2190}'..='\u{21ff}' | '\u{2300}'..='\u{23ff}'
            | '\u{2b00}'..='\u{2bff}' | '\u{e000}'..='\u{f8ff}')
    };
    is_text(text) && !text.chars().any(symbol)
}

/// Otros rótulos con que KLE nombra una función.
const ALIASES: [(&str, &str); 5] = [
    ("return", "enter"),
    ("intro", "enter"),
    ("alt gr", "altgr"),
    ("caps lock", "caps"),
    ("bloq mayús", "caps"),
];

/// Lo decodificado, sin controles, que no caben en una leyenda, y en NFC.
fn clean(chosen: &str) -> String {
    let chars = chosen.chars();
    chars
        .map(|c| if c.is_control() { ' ' } else { c })
        .nfc()
        .collect()
}

/// Una letra o un rótulo; dice si el rótulo se ha recortado.
fn worded(chosen: String, one: bool) -> (Legend, bool) {
    if one && written_by_a_key(&chosen) {
        return (Legend::Text(chosen), false);
    }
    let short: String = chosen.chars().take(40).collect();
    let cut = short != chosen;
    (Legend::Label(short), cut)
}

/// Lo que se ve en cada nivel de la tecla y cuántas de sus leyendas no quedan.
fn legends(written: &str, alignment: usize) -> (Vec<(Level, Legend)>, usize) {
    // Por posición; la de delante no se conserva.
    let mut face: [Option<&str>; 9] = [None; 9];
    let mut all = 0;
    for (at, part) in written.split('\n').enumerate() {
        if part.is_empty() {
            continue;
        }
        all += 1;
        // Solo controles, o con espacios: no es una leyenda.
        let empty = |c: char| c.is_control() || c == ' ';
        if part.chars().all(empty) && part.chars().any(char::is_control) {
            continue;
        }
        let place = ALIGNMENTS[alignment].get(at).copied().unwrap_or(-1);
        if let Some(slot) = usize::try_from(place).ok().and_then(|p| face.get_mut(p)) {
            *slot = Some(part);
        }
    }
    let shown: Vec<&str> = face.into_iter().flatten().collect();
    // La pareja, a la izquierda o centrada: arriba y abajo.
    let pair = [(0, 6), (1, 7)]
        .into_iter()
        .find_map(|(upper, lower)| face[upper].zip(face[lower]));
    let (chosen, mut kept) = match pair {
        Some((_, lower)) => (decoded(lower), 1),
        None => {
            let parts: Vec<String> = shown.iter().map(|part| decoded(part)).collect();
            (parts.join(" "), parts.len())
        }
    };
    let chosen = clean(&chosen);
    let mut found = Vec::new();
    if !chosen.is_empty() {
        let (mut plain, cut) = worded(chosen, pair.is_some() || kept == 1);
        // Una recortada tampoco se conserva.
        kept -= usize::from(cut);
        if let Legend::Text(text) = &mut plain {
            let lower: String = text.to_lowercase().nfc().collect();
            if lower.chars().count() == 1 && is_text(&lower) {
                *text = lower;
            }
        }
        found.push((Level::Plain, plain));
    }
    if let Some((upper, _)) = pair {
        let others = [
            (Level::Shift, Some(upper)),
            (Level::AltGr, face[8]),
            (Level::ShiftAltGr, face[2]),
        ];
        for (level, part) in others {
            let Some(chosen) = part.map(|part| clean(&decoded(part))) else {
                continue;
            };
            let (legend, cut) = worded(chosen, true);
            kept += usize::from(!cut);
            // Una mayúscula sobre su minúscula queda implícita.
            let below = match level {
                Level::Shift => Some(Level::Plain),
                Level::ShiftAltGr => Some(Level::AltGr),
                _ => None,
            };
            let low = found.iter().find(|one| Some(one.0) == below);
            let implied = matches!((low, &legend),
                (Some((_, Legend::Text(low))), Legend::Text(up)) if capital(low).as_ref() == Some(up));
            if !implied {
                found.push((level, legend));
            }
        }
    }
    (found, all - kept)
}

/// El rótulo de `plain` que nombra una función pasa a serlo; las que ocupan la
/// tecla, solo si no lleva nada más. Dice cuántas.
fn functions(levels: &mut [(Level, Legend)]) -> usize {
    let alone = levels.len() == 1;
    let Some((Level::Plain, legend)) = levels.first_mut() else {
        return 0;
    };
    let Legend::Label(label) = legend else {
        return 0;
    };
    let label = label.to_lowercase();
    let alias = ALIASES.into_iter().find(|alias| alias.0 == label);
    match Function::from_name(alias.map_or(&*label, |alias| alias.1)) {
        Some(function) if alone || !function.holds() => {
            *legend = Legend::Function(function);
            1
        }
        _ => 0,
    }
}

/// Lee un archivo de KLE de 4 MiB y 1000 teclas como mucho: JSON o los datos
/// crudos de la web. El nombre es `name`; si no, el de sus metadatos; si no,
/// `KLE`.
pub fn import(bytes: &[u8], name: Option<&str>) -> Result<Imported, ReadError> {
    let model = |error| invalid("", ReadProblem::Model(error));
    let (own, rows) = rows(json::text(bytes)?)?;
    let mut state = State::new();
    let mut keys = Vec::new();
    let mut worn = Vec::new();
    let (mut decals, mut ghosts, mut lost, mut made_functions) = (0, 0, 0, 0);
    for (row, items) in rows.into_iter().enumerate() {
        let place = format!("[{row}]");
        for (at, item) in items.list(&place)?.into_iter().enumerate() {
            let place = format!("{place}[{at}]");
            match item {
                Value::Object(fields) => {
                    let turns = |field: &(String, Value)| ["r", "rx", "ry"].contains(&&*field.0);
                    if at > 0 && fields.iter().any(turns) {
                        return Err(invalid(&place, ReadProblem::Rotation));
                    }
                    state.apply(&fields, &place)?;
                }
                item => {
                    let written = item.text(&place)?;
                    if state.decal {
                        decals += 1;
                    } else if state.ghost {
                        ghosts += 1;
                    } else {
                        let id = format!("K{:03}", keys.len() + 1);
                        let (mut levels, dropped) = self::legends(&written, state.alignment);
                        lost += dropped;
                        made_functions += functions(&mut levels);
                        let levels = levels.into_iter();
                        worn.extend(levels.map(|(level, legend)| (id.clone(), level, legend)));
                        keys.push(state.key(id));
                        // Uno de más basta para rechazarlo.
                        if keys.len() > super::MOST_KEYS {
                            return Err(model(KeyboardError::KeyCount(keys.len())));
                        }
                    }
                    state.advance();
                }
            }
        }
        state.y += 1.0;
        state.x = state.origin.0;
    }
    let mut renamed = false;
    let name = name.map(str::to_owned).or_else(|| {
        let own = own.filter(|own| !own.is_empty())?;
        // Los controles pasan a espacio y lo que sobra de 200 se quita.
        let valid: String = own
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(200)
            .collect();
        renamed = valid != own;
        Some(valid)
    });
    let geometry = Geometry {
        stagger: None,
        split: None,
        left_angle: 0.0,
        right_angle: 0.0,
        keys,
    };
    let mut keyboard = Keyboard::new(name.as_deref().unwrap_or("KLE"), geometry).map_err(model)?;
    for (id, level, legend) in worn {
        keyboard
            .set_slot(&id, Slot::base(level), Some(legend))
            .map_err(model)?;
    }
    Ok(Imported {
        keyboard,
        decals,
        ghosts,
        lost,
        functions: made_functions,
        renamed,
    })
}

/// Lo que se rotula en una tecla: solo `plain` o, si hay algo más puesto, las
/// cuatro posiciones: `shift`, `plain`, `shift-altgr` y `altgr`.
fn legend(keyboard: &Keyboard, id: &str, layer: Option<&str>) -> String {
    let slot = |level| Slot { layer, level };
    let order = [Level::Shift, Level::Plain, Level::ShiftAltGr, Level::AltGr];
    let explicit = |level| keyboard.explicit(id, slot(level));
    let alone = [Level::Shift, Level::AltGr, Level::ShiftAltGr]
        .into_iter()
        .all(|level| explicit(level).is_none());
    let face = |legend: Option<Legend>| escaped(&legend.map(|l| l.face()).unwrap_or_default());
    if alone {
        return face(explicit(Level::Plain).cloned());
    }
    // La mayúscula implícita de `shift` hace falta para formar la pareja.
    let parts = order.map(|level| match level {
        Level::Shift => face(keyboard.effective(id, slot(level))),
        level => face(explicit(level).cloned()),
    });
    let used = parts.iter().rposition(|part| !part.is_empty());
    let used = used.map_or(0, |last| last + 1);
    parts[..used].join("\n")
}

/// El texto de una tecla y lo que le precede.
fn item(
    keyboard: &Keyboard,
    key: &Key,
    layer: Option<&str>,
    mut properties: Vec<(&str, f64)>,
) -> Vec<String> {
    for (name, size) in [("w", key.w), ("h", key.h)] {
        if size != 1.0 {
            properties.push((name, size));
        }
    }
    if let Some(extra) = key.extra {
        properties.extend(["x2", "y2", "w2", "h2"].into_iter().zip(extra));
    }
    let properties: Vec<String> = properties
        .into_iter()
        .map(|(name, value)| format!("\"{name}\":{}", number(value)))
        .collect();
    let mut items = Vec::new();
    if !properties.is_empty() {
        items.push(format!("{{{}}}", properties.join(",")));
    }
    // Sin alineación, el primer trozo va arriba a la izquierda.
    items.push(quoted(&legend(keyboard, &key.id, layer)));
    items
}

/// Algo del teclado que no vuelve al leer lo exportado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loss {
    /// Una tecla muerta vuelve como letra.
    DeadKeys,
    /// La tecla que activa una capa vuelve como rótulo.
    LayerKeys,
    /// Una mayúscula anulada vuelve a escribirse.
    SilencedCapitals,
    /// Los niveles solo se reconocen con algo en `plain` y en `shift`.
    UnpairedLevels,
}

/// Lo que se perderá al exportar la base (`None`) o una capa, con las teclas
/// afectadas; solo lo que haya.
pub fn losses<'a>(keyboard: &'a Keyboard, layer: Option<&str>) -> Vec<(Loss, Vec<&'a str>)> {
    let slot = |level| Slot { layer, level };
    let dead = |id: &str| {
        let mut levels = Level::ALL.into_iter();
        levels.any(|level| matches!(keyboard.explicit(id, slot(level)), Some(Legend::Dead(_))))
    };
    let holds_layer = |id: &str| {
        let plain = keyboard.explicit(id, slot(Level::Plain));
        matches!(plain, Some(Legend::Function(Function::Layer(_))))
    };
    let silenced = |id: &str| {
        let pairs = [
            (Level::Plain, Level::Shift),
            (Level::AltGr, Level::ShiftAltGr),
        ];
        pairs.into_iter().any(|(below, above)| {
            let has_capital = matches!(keyboard.explicit(id, slot(below)),
                Some(Legend::Text(text)) if capital(text).is_some());
            has_capital && keyboard.is_silenced(id, slot(above))
        })
    };
    let unpaired = |id: &str| {
        let more = [Level::Shift, Level::AltGr, Level::ShiftAltGr];
        let mut more = more.into_iter();
        let paired = keyboard.explicit(id, slot(Level::Plain)).is_some()
            && keyboard.effective(id, slot(Level::Shift)).is_some();
        !paired && more.any(|level| keyboard.explicit(id, slot(level)).is_some())
    };
    let keys = |lost: &dyn Fn(&str) -> bool| -> Vec<&'a str> {
        let ids = keyboard.keys().iter().map(|key| key.id.as_str());
        ids.filter(|id| lost(id)).collect()
    };
    [
        (Loss::DeadKeys, keys(&dead)),
        (Loss::LayerKeys, keys(&holds_layer)),
        (Loss::SilencedCapitals, keys(&silenced)),
        (Loss::UnpairedLevels, keys(&unpaired)),
    ]
    .into_iter()
    .filter(|(_, keys)| !keys.is_empty())
    .collect()
}

/// El teclado como lo abre KLE, con su nombre en los metadatos. Primero las
/// teclas sin girar, por filas; cada tecla girada va en su fila, con el origen
/// del giro en su centro. No lleva dedos, reposos, pulgar compartido ni capas.
pub fn export(keyboard: &Keyboard) -> String {
    export_layer(keyboard, None)
}

/// Como [`export`], con lo de una capa en vez de la base (`None`).
pub fn export_layer(keyboard: &Keyboard, layer: Option<&str>) -> String {
    let (mut straight, rotated): (Vec<&Key>, Vec<&Key>) =
        keyboard.keys().iter().partition(|key| key.angle == 0.0);
    let top = |key: &Key| rounded(key.y - key.h / 2.0);
    let left = |key: &Key| key.x - key.w / 2.0;
    straight.sort_by(|a, b| top(a).total_cmp(&top(b)).then(left(a).total_cmp(&left(b))));
    let mut lines = vec![format!("{{\"name\":{}}}", quoted(keyboard.name()))];
    // Se lleva la cuenta como el lector, para que el redondeo no se acumule.
    let mut y = 0.0;
    for row in straight.chunk_by(|a, b| top(a) == top(b)) {
        let down = rounded(top(row[0]) - y);
        y += down;
        let mut x = 0.0;
        let mut items = Vec::new();
        for (at, key) in row.iter().enumerate() {
            let right = rounded(left(key) - x);
            x += right;
            x += key.w;
            let mut properties = Vec::new();
            if at == 0 && down != 0.0 {
                properties.push(("y", down));
            }
            if right != 0.0 {
                properties.push(("x", right));
            }
            items.extend(item(keyboard, key, layer, properties));
        }
        lines.push(format!("[{}]", items.join(",")));
        y += 1.0;
    }
    for key in rotated {
        let properties = vec![
            ("r", key.angle),
            ("rx", key.x),
            ("ry", key.y),
            ("y", -key.h / 2.0),
            ("x", -key.w / 2.0),
        ];
        let items = item(keyboard, key, layer, properties);
        lines.push(format!("[{}]", items.join(",")));
    }
    format!("[{}]\n", lines.join(",\n"))
}
