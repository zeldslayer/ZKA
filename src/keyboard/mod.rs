//! Teclados (U10): forma, dedos, reposos y letras. Su contrato está en
//! `docs/ENCARGO-U10.md`.
//!
//! La unidad es `u`, una tecla normal; `y` crece hacia abajo y los ángulos, en
//! grados, son positivos en el sentido del reloj. Un [`Keyboard`] solo se
//! obtiene comprobado, y sus cambios no rompen sus invariantes.

use std::collections::HashMap;

use unicode_normalization::is_nfc;
use unicode_segmentation::UnicodeSegmentation;

mod file;
mod json;
pub mod kle;
mod preset;
mod slot;
pub mod svg;

pub use json::{ReadError, ReadProblem, MAX_BYTES};
pub use preset::{Fingering, Letters, Preset};
pub use slot::{Level, Slot};

/// Los límites del modelo.
const MOST_KEYS: usize = 1000;
const MOST_POINTS: usize = 64;
const FARTHEST: f64 = 1000.0;
const SMALLEST: f64 = 0.01;
const LARGEST: f64 = 100.0;
const WIDEST_ANGLE: f64 = 360.0;

/// Una tecla. `x` e `y` son su centro, y gira sobre él.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    /// `[A-Z][A-Z0-9]{1,7}`, único en el teclado.
    pub id: String,
    /// Centro.
    pub x: f64,
    /// Centro, hacia abajo.
    pub y: f64,
    /// Ancho.
    pub w: f64,
    /// Alto.
    pub h: f64,
    /// Giro sobre su centro.
    pub angle: f64,
    /// Segundo rectángulo `[x, y, ancho, alto]`, desde la esquina superior
    /// izquierda del primero, como en KLE. Solo para dibujar.
    pub extra: Option<[f64; 4]>,
    /// Los dos pulgares pueden reposar en ella.
    pub shared_thumb: bool,
}

/// Hacia dónde se escalonan las teclas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stagger {
    /// Por filas, como en una máquina de escribir.
    Row,
    /// Por columnas.
    Column,
    /// Cuadrícula.
    None,
}

/// La forma física.
#[derive(Debug, Clone, PartialEq)]
pub struct Geometry {
    /// `None` si no se sabe.
    pub stagger: Option<Stagger>,
    /// Si las manos van separadas; `None` si no se sabe.
    pub split: Option<bool>,
    /// Ángulo de la mano izquierda.
    pub left_angle: f64,
    /// Ángulo de la mano derecha.
    pub right_angle: f64,
    /// En el orden en que se guardan.
    pub keys: Vec<Key>,
}

/// Un dedo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Finger {
    /// Meñique izquierdo.
    Lp,
    /// Anular izquierdo.
    Lr,
    /// Corazón izquierdo.
    Lm,
    /// Índice izquierdo.
    Li,
    /// Pulgar izquierdo.
    Lt,
    /// Pulgar derecho.
    Rt,
    /// Índice derecho.
    Ri,
    /// Corazón derecho.
    Rm,
    /// Anular derecho.
    Rr,
    /// Meñique derecho.
    Rp,
}

impl Finger {
    /// Los diez, de izquierda a derecha.
    pub const ALL: [Self; 10] = [
        Self::Lp,
        Self::Lr,
        Self::Lm,
        Self::Li,
        Self::Lt,
        Self::Rt,
        Self::Ri,
        Self::Rm,
        Self::Rr,
        Self::Rp,
    ];

    /// `LP`, `LR`…
    pub fn code(self) -> &'static str {
        const CODES: [&str; 10] = ["LP", "LR", "LM", "LI", "LT", "RT", "RI", "RM", "RR", "RP"];
        CODES[self as usize]
    }

    /// El de ese código, en mayúsculas.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|finger| finger.code() == code)
    }

    /// Es un pulgar.
    pub fn is_thumb(self) -> bool {
        matches!(self, Self::Lt | Self::Rt)
    }
}

/// Una mano.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    /// Izquierda.
    Left,
    /// Derecha.
    Right,
}

/// Lo que lleva una tecla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Legend {
    /// El grafema que escribe, en NFC y de 64 puntos de código como mucho.
    Text(String),
    /// Un rótulo de 1 a 40 caracteres, que no escribe nada.
    Label(String),
    /// Una tecla muerta: la marca suelta, una de [`DEAD_KEYS`].
    Dead(char),
    /// Una función.
    Function(Function),
}

/// Lo que hace una tecla que no escribe un carácter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Function {
    /// Salto de línea; vale en cualquier sitio.
    Enter,
    /// Se mantiene para el nivel Shift.
    Shift,
    /// Se mantiene para el nivel AltGr.
    AltGr,
    /// Bloq Mayús.
    Caps,
}

impl Function {
    /// `Enter`, `Shift`, `AltGr` o `Caps`.
    pub fn name(&self) -> &str {
        match self {
            Self::Enter => "Enter",
            Self::Shift => "Shift",
            Self::AltGr => "AltGr",
            Self::Caps => "Caps",
        }
    }

    /// Ocupa la tecla entera: solo va en `base`/`plain` y sin nada más.
    pub fn holds(&self) -> bool {
        *self != Self::Enter
    }
}

/// Las teclas muertas: la marca suelta y la combinante que añade a la base.
pub const DEAD_KEYS: [(char, char); 13] = [
    ('´', '\u{301}'),
    ('`', '\u{300}'),
    ('¨', '\u{308}'),
    ('^', '\u{302}'),
    ('~', '\u{303}'),
    ('¸', '\u{327}'),
    ('ˇ', '\u{30c}'),
    ('°', '\u{30a}'),
    ('˘', '\u{306}'),
    ('˛', '\u{328}'),
    ('˙', '\u{307}'),
    ('˝', '\u{30b}'),
    ('¯', '\u{304}'),
];

impl Legend {
    /// Lo que se rotula en la tecla.
    pub(crate) fn face(&self) -> String {
        match self {
            Self::Text(text) | Self::Label(text) => text.clone(),
            Self::Dead(mark) => mark.to_string(),
            Self::Function(function) => function.name().to_owned(),
        }
    }
}

/// Lo de cada nivel, en el orden de [`Level::ALL`].
type Levels = [Cell; 4];

/// Vacío (`None`), anulado (`Some(None)`) o con algo.
type Cell = Option<Option<Legend>>;

/// Qué invariante no se cumple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyboardError {
    /// El nombre no tiene de 1 a 200 caracteres sin controles.
    Name,
    /// No hay de 1 a 1000 teclas.
    KeyCount(usize),
    /// Un id que no tiene la forma pedida.
    Id(String),
    /// Dos teclas con el mismo id.
    RepeatedId(String),
    /// Un número de una tecla que no es finito o se sale de sus límites.
    Number {
        /// La tecla.
        id: String,
        /// `x`, `y`, `w`, `h`, `angle` o `extra`.
        field: &'static str,
    },
    /// El ángulo de una mano no es finito o pasa de 360.
    HandAngle,
    /// Lo que escribe esa tecla no es un solo grafema, en NFC y sin controles.
    Text(String),
    /// El rótulo de esa tecla no tiene de 1 a 40 caracteres sin controles.
    Label(String),
    /// No hay ninguna tecla con ese id.
    UnknownKey(String),
    /// Ese dedo no puede reposar en esa tecla.
    Rest {
        /// El dedo.
        finger: Finger,
        /// La tecla.
        id: String,
    },
    /// La digitación simétrica solo es de ANSI, ISO y JIS.
    NoSymmetric,
    /// Solo se anulan los niveles `shift` y `shift-altgr` de esa tecla.
    Silence(String),
    /// La tecla muerta de esa tecla no es una de [`DEAD_KEYS`].
    Dead(String),
    /// Una función que se mantiene, fuera de `base`/`plain`.
    HoldSlot(String),
    /// La tecla de una función que se mantiene no lleva nada más.
    HoldKey(String),
}

/// Un teclado que cumple sus invariantes.
#[derive(Debug, Clone, PartialEq)]
pub struct Keyboard {
    name: String,
    geometry: Geometry,
    /// Dónde está cada id.
    places: HashMap<String, usize>,
    /// Por tecla.
    fingers: Vec<Option<Finger>>,
    /// Por tecla, lo de cada nivel.
    legends: Vec<Levels>,
    /// Por dedo, en el orden de [`Finger::ALL`].
    rest: [Option<usize>; 10],
}

impl Keyboard {
    /// Un teclado sin dedos ni letras.
    pub fn new(name: &str, geometry: Geometry) -> Result<Self, KeyboardError> {
        check_name(name)?;
        let count = geometry.keys.len();
        if !(1..=MOST_KEYS).contains(&count) {
            return Err(KeyboardError::KeyCount(count));
        }
        let mut places = HashMap::new();
        for (at, key) in geometry.keys.iter().enumerate() {
            check_key(key)?;
            if places.insert(key.id.clone(), at).is_some() {
                return Err(KeyboardError::RepeatedId(key.id.clone()));
            }
        }
        if ![geometry.left_angle, geometry.right_angle]
            .into_iter()
            .all(angle)
        {
            return Err(KeyboardError::HandAngle);
        }
        Ok(Self {
            name: name.to_owned(),
            geometry,
            places,
            fingers: vec![None; count],
            legends: vec![Levels::default(); count],
            rest: [None; 10],
        })
    }

    /// El nombre.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Cambia el nombre.
    pub fn rename(&mut self, name: &str) -> Result<(), KeyboardError> {
        check_name(name)?;
        self.name = name.to_owned();
        Ok(())
    }

    /// La forma.
    pub fn geometry(&self) -> &Geometry {
        &self.geometry
    }

    /// Las teclas, en su orden.
    pub fn keys(&self) -> &[Key] {
        &self.geometry.keys
    }

    /// El lugar de una tecla en [`Keyboard::keys`].
    pub fn position(&self, id: &str) -> Option<usize> {
        self.places.get(id).copied()
    }

    fn place(&self, id: &str) -> Result<usize, KeyboardError> {
        let unknown = || KeyboardError::UnknownKey(id.to_owned());
        self.position(id).ok_or_else(unknown)
    }

    /// El dedo de una tecla.
    pub fn finger(&self, id: &str) -> Option<Finger> {
        self.fingers[self.position(id)?]
    }

    /// Lo que lleva una tecla.
    pub fn legend(&self, id: &str) -> Option<&Legend> {
        self.explicit(id, Slot::PLAIN)
    }

    /// Lo que se puso en ese sitio.
    pub fn explicit(&self, id: &str, slot: Slot) -> Option<&Legend> {
        self.cell(id, slot)?.as_ref()
    }

    fn cell(&self, id: &str, slot: Slot) -> Option<&Option<Legend>> {
        self.legends[self.position(id)?][slot.level as usize].as_ref()
    }

    /// Ese nivel `shift` o `shift-altgr` está anulado: ni la mayúscula.
    pub fn is_silenced(&self, id: &str, slot: Slot) -> bool {
        matches!(self.cell(id, slot), Some(None))
    }

    /// La tecla de reposo de un dedo.
    pub fn rest(&self, finger: Finger) -> Option<&str> {
        let at = self.rest[finger as usize]?;
        Some(&self.geometry.keys[at].id)
    }

    /// Los dedos que reposan en una tecla.
    pub fn resting(&self, id: &str) -> Vec<Finger> {
        let fingers = Finger::ALL.into_iter();
        fingers.filter(|f| self.rest(*f) == Some(id)).collect()
    }

    /// Da la tecla a un dedo, o a ninguno. Devuelve los dedos cuyo reposo en
    /// ella deja de valer y se retira.
    pub fn assign(
        &mut self,
        id: &str,
        finger: Option<Finger>,
    ) -> Result<Vec<Finger>, KeyboardError> {
        let at = self.place(id)?;
        self.fingers[at] = finger;
        Ok(self.retire(at))
    }

    /// Comparte o deja de compartir una tecla entre los pulgares. Devuelve los
    /// reposos retirados.
    pub fn set_shared_thumb(
        &mut self,
        id: &str,
        shared: bool,
    ) -> Result<Vec<Finger>, KeyboardError> {
        let at = self.place(id)?;
        self.geometry.keys[at].shared_thumb = shared;
        Ok(self.retire(at))
    }

    /// Pone o quita el reposo de un dedo.
    pub fn set_rest(&mut self, finger: Finger, id: Option<&str>) -> Result<(), KeyboardError> {
        let at = id.map(|id| self.place(id)).transpose()?;
        if let Some(at) = at.filter(|at| !self.may_rest(finger, *at)) {
            let id = self.geometry.keys[at].id.clone();
            return Err(KeyboardError::Rest { finger, id });
        }
        self.rest[finger as usize] = at;
        Ok(())
    }

    /// Lo que hace la tecla en ese sitio: lo puesto o, en `shift` y
    /// `shift-altgr` vacíos, la mayúscula de lo de `plain` o `altgr`.
    pub fn effective(&self, id: &str, slot: Slot) -> Option<Legend> {
        if let Some(found) = self.cell(id, slot) {
            return found.clone();
        }
        let below = match slot.level {
            Level::Shift => Level::Plain,
            Level::ShiftAltGr => Level::AltGr,
            Level::Plain | Level::AltGr => return None,
        };
        match self.explicit(
            id,
            Slot {
                level: below,
                ..slot
            },
        )? {
            Legend::Text(text) => capital(text).map(Legend::Text),
            _ => None,
        }
    }

    /// Todo lo que hace la tecla, contada la mayúscula implícita, en el orden
    /// de los sitios.
    pub fn slots(&self, id: &str) -> Vec<(Slot<'_>, Legend)> {
        let slots = Level::ALL.into_iter().map(Slot::base);
        slots
            .filter_map(|slot| Some((slot, self.effective(id, slot)?)))
            .collect()
    }

    /// Pone o quita lo que lleva una tecla en `base`/`plain`.
    pub fn set_legend(&mut self, id: &str, legend: Option<Legend>) -> Result<(), KeyboardError> {
        self.set_slot(id, Slot::PLAIN, legend)
    }

    /// Pone o quita lo de un sitio.
    pub fn set_slot(
        &mut self,
        id: &str,
        slot: Slot,
        legend: Option<Legend>,
    ) -> Result<(), KeyboardError> {
        let at = self.place(id)?;
        match &legend {
            Some(Legend::Text(text)) if !is_text(text) => {
                return Err(KeyboardError::Text(id.to_owned()))
            }
            Some(Legend::Label(label)) if !is_label(label) => {
                return Err(KeyboardError::Label(id.to_owned()))
            }
            Some(Legend::Dead(dead)) if !DEAD_KEYS.iter().any(|(mark, _)| mark == dead) => {
                return Err(KeyboardError::Dead(id.to_owned()))
            }
            _ => {}
        }
        self.put(at, slot, legend.map(Some))
    }

    /// Cambia un sitio si la tecla sigue cumpliendo sus reglas.
    fn put(&mut self, at: usize, slot: Slot, cell: Cell) -> Result<(), KeyboardError> {
        let mut levels = self.legends[at].clone();
        levels[slot.level as usize] = cell;
        check_holds(&self.geometry.keys[at].id, &levels)?;
        self.legends[at] = levels;
        Ok(())
    }

    /// Anula un nivel `shift` o `shift-altgr`: no escribe ni la mayúscula.
    pub fn silence(&mut self, id: &str, slot: Slot) -> Result<(), KeyboardError> {
        let at = self.place(id)?;
        if !matches!(slot.level, Level::Shift | Level::ShiftAltGr) {
            return Err(KeyboardError::Silence(id.to_owned()));
        }
        self.put(at, slot, Some(None))
    }

    /// Deja un sitio sin escribir nada: lo vacía y, si quedaría una mayúscula
    /// implícita, lo anula.
    pub fn clear(&mut self, id: &str, slot: Slot) -> Result<(), KeyboardError> {
        self.set_slot(id, slot, None)?;
        match self.effective(id, slot) {
            Some(_) => self.silence(id, slot),
            None => Ok(()),
        }
    }

    /// Intercambia lo que llevan dos teclas.
    pub fn swap(&mut self, one: &str, other: &str) -> Result<(), KeyboardError> {
        let (one, other) = (self.place(one)?, self.place(other)?);
        self.legends.swap(one, other);
        Ok(())
    }

    /// Un punto visto desde una mano: desde el reposo de su índice y con su
    /// giro, `x` positiva hacia el meñique e `y` positiva hacia el pulgar.
    /// `None` sin reposo del índice.
    pub fn local(&self, hand: Hand, (x, y): (f64, f64)) -> Option<(f64, f64)> {
        let (index, turned, pinky) = match hand {
            Hand::Left => (Finger::Li, self.geometry.left_angle, -1.0),
            Hand::Right => (Finger::Ri, self.geometry.right_angle, 1.0),
        };
        let origin = &self.geometry.keys[self.rest[index as usize]?];
        let (dx, dy) = (x - origin.x, y - origin.y);
        let (sin, cos) = turned.to_radians().sin_cos();
        Some((pinky * (cos * dx + sin * dy), cos * dy - sin * dx))
    }

    fn may_rest(&self, finger: Finger, at: usize) -> bool {
        match self.fingers[at] {
            Some(own) if own == finger => true,
            Some(own) => finger.is_thumb() && own.is_thumb() && self.geometry.keys[at].shared_thumb,
            None => false,
        }
    }

    /// Retira los reposos de esa tecla que ya no valen.
    fn retire(&mut self, at: usize) -> Vec<Finger> {
        let mut retired = Vec::new();
        for finger in Finger::ALL {
            if self.rest[finger as usize] == Some(at) && !self.may_rest(finger, at) {
                self.rest[finger as usize] = None;
                retired.push(finger);
            }
        }
        retired
    }
}

/// Una función que ocupa la tecla va en `plain` y sin nada más.
fn check_holds(id: &str, levels: &Levels) -> Result<(), KeyboardError> {
    let held = |cell: &Cell| matches!(cell, Some(Some(Legend::Function(f))) if f.holds());
    if levels[1..].iter().any(held) {
        return Err(KeyboardError::HoldSlot(id.to_owned()));
    }
    if held(&levels[0]) && levels[1..].iter().any(Option::is_some) {
        return Err(KeyboardError::HoldKey(id.to_owned()));
    }
    Ok(())
}

/// Un solo grafema, en NFC, sin controles y de 64 puntos de código como mucho.
pub fn is_text(text: &str) -> bool {
    // El recuento va primero: un grafema puede ser tan largo como el archivo.
    text.chars().nth(MOST_POINTS).is_none()
        && text.graphemes(true).count() == 1
        && is_nfc(text)
        && !text.chars().any(char::is_control)
}

/// La mayúscula de un texto de un carácter, si es otro carácter y uno solo.
pub fn capital(text: &str) -> Option<String> {
    let only = |mut chars: std::str::Chars| chars.next().filter(|_| chars.next().is_none());
    let lower = only(text.chars())?;
    let mut upper = lower.to_uppercase();
    let upper = upper.next().filter(|_| upper.len() == 0)?;
    let upper = upper.to_string();
    (upper != text && is_text(&upper)).then_some(upper)
}

/// De 1 a 40 caracteres, sin controles.
pub fn is_label(label: &str) -> bool {
    let length = label.chars().count();
    (1..=40).contains(&length) && !label.chars().any(char::is_control)
}

fn check_name(name: &str) -> Result<(), KeyboardError> {
    let length = name.chars().count();
    if !(1..=200).contains(&length) || name.chars().any(char::is_control) {
        return Err(KeyboardError::Name);
    }
    Ok(())
}

fn angle(angle: f64) -> bool {
    // NaN no cumple ninguna comparación.
    angle.abs() <= WIDEST_ANGLE
}

fn check_key(key: &Key) -> Result<(), KeyboardError> {
    let id = key.id.as_bytes();
    let formed = (2..=8).contains(&id.len())
        && id[0].is_ascii_uppercase()
        && id
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    if !formed {
        return Err(KeyboardError::Id(key.id.clone()));
    }
    let place = |value: f64| value.abs() <= FARTHEST;
    let size = |value: f64| (SMALLEST..=LARGEST).contains(&value);
    let checks = [
        (place(key.x), "x"),
        (place(key.y), "y"),
        (size(key.w), "w"),
        (size(key.h), "h"),
        (angle(key.angle), "angle"),
        (
            key.extra
                .is_none_or(|[x, y, w, h]| place(x) && place(y) && size(w) && size(h)),
            "extra",
        ),
    ];
    match checks.into_iter().find(|check| !check.0) {
        None => Ok(()),
        Some((_, field)) => Err(KeyboardError::Number {
            id: key.id.clone(),
            field,
        }),
    }
}
