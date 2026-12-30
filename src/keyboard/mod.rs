//! Teclados (U10): forma, dedos, reposos y letras. Su contrato está en
//! `docs/ENCARGO-U10.md`.
//!
//! Desde U11 (`docs/ENCARGO-U11.md`) cada tecla tiene sitios ([`Slot`]): una
//! capa (la base o una con nombre) y un nivel ([`Level`]). En cada sitio hay un
//! [`Legend`] o nada. Para saber qué hace un teclado:
//! [`Keyboard::slots`] da todo lo de una tecla, con la mayúscula implícita, en
//! el orden base y luego capas por nombre, y en cada una `plain`, `shift`,
//! `altgr`, `shift-altgr`; [`Keyboard::effective`], un solo sitio;
//! [`Keyboard::layers`], las capas que existen; y [`DEAD_KEYS`], qué combina
//! cada tecla muerta. Las funciones `Shift`, `AltGr`, `Caps` y de capa solo
//! están en `base`/`plain`, en una tecla que no lleva nada más.
//!
//! La unidad es `u`, una tecla normal; `y` crece hacia abajo y los ángulos, en
//! grados, son positivos en el sentido del reloj. Un [`Keyboard`] solo se
//! obtiene comprobado, y sus cambios no rompen sus invariantes.

use std::collections::{BTreeMap, HashMap};

use unicode_normalization::is_nfc;
use unicode_segmentation::UnicodeSegmentation;

mod catalogue;
mod file;
pub(crate) mod json;
pub mod kle;
mod letters;
mod preset;
mod recipe;
mod size;
mod slot;
pub mod svg;

pub use catalogue::{catalogue, search, Entry, Group, Item, Words};
pub use json::{ReadError, ReadProblem, MAX_BYTES};
pub use letters::Letters;
pub use preset::{Fingering, Preset};
pub use recipe::{Recipe, Refusal};
pub use size::Size;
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

impl Key {
    /// Es de las que un tamaño añade al bloque principal, por su id.
    pub fn is_added_by_size(&self) -> bool {
        size::is_added(&self.id)
    }

    /// Es del teclado numérico: su id empieza por `NUM`.
    pub fn is_numpad(&self) -> bool {
        self.id.starts_with("NUM")
    }

    /// Su contorno: `[x, y, ancho, alto]` de cada uno de sus rectángulos, sin
    /// girar, en unidades de `unit` por `u`.
    pub fn rectangles(&self, unit: f64) -> Vec<[f64; 4]> {
        let (left, top) = (self.x - self.w / 2.0, self.y - self.h / 2.0);
        let second = self.extra.map(|[x, y, w, h]| [left + x, top + y, w, h]);
        let all = std::iter::once([left, top, self.w, self.h]).chain(second);
        all.map(|rectangle| rectangle.map(|side| side * unit))
            .collect()
    }

    /// Las esquinas de sus rectángulos, ya giradas sobre su centro.
    fn corners(&self, unit: f64) -> impl Iterator<Item = (f64, f64)> {
        let (cx, cy) = (self.x * unit, self.y * unit);
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let rectangles = self.rectangles(unit).into_iter();
        rectangles.flat_map(move |[x, y, w, h]| {
            [(x, y), (x + w, y), (x, y + h), (x + w, y + h)].map(|(x, y)| {
                let (dx, dy) = (x - cx, y - cy);
                (cx + cos * dx - sin * dy, cy + sin * dx + cos * dy)
            })
        })
    }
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
    /// Medio izquierdo.
    Lm,
    /// Índice izquierdo.
    Li,
    /// Pulgar izquierdo.
    Lt,
    /// Pulgar derecho.
    Rt,
    /// Índice derecho.
    Ri,
    /// Medio derecho.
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

    /// Su mano.
    pub fn hand(self) -> Hand {
        match self {
            Self::Lp | Self::Lr | Self::Lm | Self::Li | Self::Lt => Hand::Left,
            Self::Rt | Self::Ri | Self::Rm | Self::Rr | Self::Rp => Hand::Right,
        }
    }

    /// Su rango anatómico en la mano: meñique 0, anular 1, medio 2, índice 3
    /// y pulgar 4.
    pub fn rank(self) -> usize {
        let at = self as usize;
        at.min(9 - at)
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
    /// Se mantiene para la capa de ese nombre.
    Layer(String),
}

impl Function {
    /// `Enter`, `Shift`, `AltGr`, `Caps` o el nombre de la capa.
    pub fn name(&self) -> &str {
        match self {
            Self::Enter => "Enter",
            Self::Shift => "Shift",
            Self::AltGr => "AltGr",
            Self::Caps => "Caps",
            Self::Layer(name) => name,
        }
    }

    /// La función que no es de capa con ese nombre, en minúsculas.
    pub fn from_name(name: &str) -> Option<Self> {
        let all = [Self::Enter, Self::Shift, Self::AltGr, Self::Caps];
        all.into_iter()
            .find(|function| function.name().to_ascii_lowercase() == name)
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

/// Las capas que puede haber, además de la base.
const MOST_LAYERS: usize = 8;

/// Lo de cada nivel, en el orden de [`Level::ALL`].
type Levels = [Cell; 4];

/// Vacío (`None`), anulado (`Some(None)`) o con algo.
type Cell = Option<Option<Legend>>;

const EMPTY: Levels = [None, None, None, None];

/// Todo lo que lleva una tecla.
#[derive(Debug, Clone, Default, PartialEq)]
struct Worn {
    base: Levels,
    /// Solo las que tienen algo, por nombre.
    layers: BTreeMap<String, Levels>,
}

impl Worn {
    fn levels(&self, layer: Option<&str>) -> &Levels {
        match layer {
            None => &self.base,
            Some(name) => self.layers.get(name).unwrap_or(&EMPTY),
        }
    }

    fn put(&mut self, slot: Slot, cell: Cell) {
        let levels = match slot.layer {
            None => &mut self.base,
            Some(name) => self.layers.entry(name.to_owned()).or_default(),
        };
        levels[slot.level as usize] = cell;
        self.layers.retain(|_, levels| *levels != EMPTY);
    }

    /// Las capas que nombra: las que usa y la que activa.
    fn names(&self) -> impl Iterator<Item = &str> {
        let activated = match &self.base[0] {
            Some(Some(Legend::Function(Function::Layer(name)))) => Some(name.as_str()),
            _ => None,
        };
        self.layers.keys().map(String::as_str).chain(activated)
    }
}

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
    /// La forma no va con ese tamaño o esa distribución.
    Combination(Refusal),
    /// Solo se anulan los niveles `shift` y `shift-altgr` de esa tecla.
    Silence(String),
    /// La tecla muerta de esa tecla no es una de [`DEAD_KEYS`].
    Dead(String),
    /// Una función que se mantiene, fuera de `base`/`plain`.
    HoldSlot(String),
    /// La tecla de una función que se mantiene no lleva nada más.
    HoldKey(String),
    /// Un nombre de capa que no es `[a-z0-9_-]{1,20}`, o `base`.
    LayerName(String),
    /// Más de ocho capas.
    Layers,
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
    /// Por tecla.
    worn: Vec<Worn>,
    /// Cuántas veces se nombra cada capa.
    layers: BTreeMap<String, usize>,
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
            worn: vec![Worn::default(); count],
            layers: BTreeMap::new(),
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

    /// `[x mínima, y mínima, x máxima, y máxima]` de todas las teclas giradas,
    /// en unidades de `unit` por `u`.
    pub fn bounds(&self, unit: f64) -> [f64; 4] {
        let corners = self.keys().iter().flat_map(|key| key.corners(unit));
        let none = [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ];
        corners.fold(none, |found, (x, y)| {
            [
                found[0].min(x),
                found[1].min(y),
                found[2].max(x),
                found[3].max(y),
            ]
        })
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
        let worn = &self.worn[self.position(id)?];
        worn.levels(slot.layer)[slot.level as usize].as_ref()
    }

    /// Las capas con nombre que existen: tienen algo o una tecla las activa.
    pub fn layers(&self) -> Vec<&str> {
        self.layers.keys().map(String::as_str).collect()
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

    /// Da la tecla a un dedo o a ninguno, compartida por los dos pulgares o no, y
    /// el reposo del dedo que la pierde se retira. Darla sin compartir deja de
    /// compartirla. Devuelve los reposos retirados.
    pub fn give(
        &mut self,
        id: &str,
        chosen: Option<Finger>,
        rest: bool,
        shared: bool,
    ) -> Result<Vec<Finger>, KeyboardError> {
        let previous = self.finger(id);
        let mut withdrawn = Vec::new();
        // Se comparte antes de asignar y se deja de compartir después: así un
        // pulgar no pierde por el camino un reposo que va a conservar.
        if shared {
            withdrawn.extend(self.set_shared_thumb(id, true)?);
        }
        withdrawn.extend(self.assign(id, chosen)?);
        if !shared {
            withdrawn.extend(self.set_shared_thumb(id, false)?);
        }
        let lost = previous.filter(|previous| {
            chosen != Some(*previous)
                && !(shared && previous.is_thumb())
                && self.rest(*previous) == Some(id)
        });
        if let Some(previous) = lost {
            self.set_rest(previous, None)?;
            withdrawn.push(previous);
        }
        if let Some(finger) = chosen.filter(|_| rest) {
            self.set_rest(finger, Some(id))?;
        }
        withdrawn.sort_by_key(|finger| *finger as usize);
        Ok(withdrawn)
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
        let base = Level::ALL
            .into_iter()
            .map(|level| Slot { layer: None, level });
        let layers = self.layers.keys();
        let layers = layers.flat_map(|name| {
            Level::ALL
                .into_iter()
                .map(move |level| Slot::on(name, level))
        });
        base.chain(layers)
            .filter_map(|slot| Some((slot, self.effective(id, slot)?)))
            .collect()
    }

    /// Las teclas cuyo rótulo nombra una función que no hace ninguna tecla:
    /// en la versión 1 del archivo las funciones eran rótulos.
    pub fn idle_function_labels(&self) -> Vec<&str> {
        let ids = self.geometry.keys.iter().map(|key| key.id.as_str());
        let done = |function: &Function| {
            let wanted = Legend::Function(function.clone());
            let mut ids = ids.clone();
            ids.any(|id| self.slots(id).iter().any(|(_, found)| *found == wanted))
        };
        let idle = |id: &&str| match self.legend(id) {
            Some(Legend::Label(label)) => Function::from_name(&label.to_ascii_lowercase())
                .is_some_and(|function| !done(&function)),
            _ => false,
        };
        ids.clone().filter(idle).collect()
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
        if let Some(name) = slot.layer {
            check_layer(name)?;
        }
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
            Some(Legend::Function(Function::Layer(name))) => check_layer(name)?,
            _ => {}
        }
        self.put(at, slot, legend.map(Some))
    }

    /// Cambia un sitio si la tecla sigue cumpliendo sus reglas.
    fn put(&mut self, at: usize, slot: Slot, cell: Cell) -> Result<(), KeyboardError> {
        let mut worn = self.worn[at].clone();
        worn.put(slot, cell);
        self.commit(&[(at, worn)])
    }

    /// Cambia lo de unas teclas, todo o nada.
    fn commit(&mut self, changes: &[(usize, Worn)]) -> Result<(), KeyboardError> {
        let mut layers = self.layers.clone();
        for (at, worn) in changes {
            check_holds(&self.geometry.keys[*at].id, worn)?;
            for name in self.worn[*at].names() {
                if let Some(uses) = layers.get_mut(name) {
                    *uses -= 1;
                }
            }
            for name in worn.names() {
                *layers.entry(name.to_owned()).or_default() += 1;
            }
        }
        layers.retain(|_, uses| *uses > 0);
        if layers.len() > MOST_LAYERS {
            return Err(KeyboardError::Layers);
        }
        self.layers = layers;
        for (at, worn) in changes {
            self.worn[*at] = worn.clone();
        }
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

    /// Intercambia los cuatro niveles de la base de dos teclas.
    pub fn swap(&mut self, one: &str, other: &str) -> Result<(), KeyboardError> {
        self.swap_layer(one, other, None)
    }

    /// Intercambia los cuatro niveles de una capa.
    pub fn swap_layer(
        &mut self,
        one: &str,
        other: &str,
        layer: Option<&str>,
    ) -> Result<(), KeyboardError> {
        self.exchange(one, other, layer, &Level::ALL)
    }

    /// Intercambia un solo nivel. En `shift` y `shift-altgr`, lo que cada
    /// tecla hace ahí, contada la mayúscula implícita; en `plain` y `altgr`, lo
    /// puesto, y la mayúscula implícita va con ello.
    pub fn swap_slot(&mut self, one: &str, other: &str, slot: Slot) -> Result<(), KeyboardError> {
        let below = match slot.level {
            Level::Shift => Level::Plain,
            Level::ShiftAltGr => Level::AltGr,
            Level::Plain | Level::AltGr => {
                return self.exchange(one, other, slot.layer, &[slot.level])
            }
        };
        let (one_at, other_at) = (self.place(one)?, self.place(other)?);
        if let Some(name) = slot.layer {
            check_layer(name)?;
        }
        if one_at == other_at {
            return Ok(());
        }
        let below = Slot {
            level: below,
            ..slot
        };
        // Lo que coincide con la mayúscula de lo de debajo queda implícito.
        let doing = |id: &str, at: usize, taken: Option<Legend>| {
            let implied = match self.explicit(id, below) {
                Some(Legend::Text(text)) => capital(text).map(Legend::Text),
                _ => None,
            };
            let mut worn = self.worn[at].clone();
            worn.put(slot, (taken != implied).then_some(taken));
            (at, worn)
        };
        let changed = [
            doing(one, one_at, self.effective(other, slot)),
            doing(other, other_at, self.effective(one, slot)),
        ];
        self.commit(&changed)
    }

    fn exchange(
        &mut self,
        one: &str,
        other: &str,
        layer: Option<&str>,
        levels: &[Level],
    ) -> Result<(), KeyboardError> {
        let (one, other) = (self.place(one)?, self.place(other)?);
        if let Some(name) = layer {
            check_layer(name)?;
        }
        let mut changed = [
            (one, self.worn[one].clone()),
            (other, self.worn[other].clone()),
        ];
        for level in levels {
            let slot = Slot {
                layer,
                level: *level,
            };
            let cell = |at: usize| self.worn[at].levels(layer)[*level as usize].clone();
            changed[0].1.put(slot, cell(other));
            changed[1].1.put(slot, cell(one));
        }
        if one == other {
            return Ok(());
        }
        self.commit(&changed)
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

/// Una función que ocupa la tecla va en `base`/`plain` y sin nada más.
fn check_holds(id: &str, worn: &Worn) -> Result<(), KeyboardError> {
    let held = |cell: &Cell| matches!(cell, Some(Some(Legend::Function(f))) if f.holds());
    let mut layers = worn.layers.values().flatten();
    if worn.base[1..].iter().any(held) || layers.clone().any(held) {
        return Err(KeyboardError::HoldSlot(id.to_owned()));
    }
    if held(&worn.base[0])
        && (worn.base[1..].iter().any(Option::is_some) || layers.any(|c| c.is_some()))
    {
        return Err(KeyboardError::HoldKey(id.to_owned()));
    }
    Ok(())
}

/// `[a-z0-9_-]{1,20}` y no `base`.
fn check_layer(name: &str) -> Result<(), KeyboardError> {
    let allowed = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_-".contains(&b);
    if name == "base" || !(1..=20).contains(&name.len()) || !name.bytes().all(allowed) {
        return Err(KeyboardError::LayerName(name.to_owned()));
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
fn capital(text: &str) -> Option<String> {
    let only = |mut chars: std::str::Chars| chars.next().filter(|_| chars.next().is_none());
    let lower = only(text.chars())?;
    let mut upper = lower.to_uppercase();
    let upper = upper.next().filter(|_| upper.len() == 0)?;
    let upper = upper.to_string();
    (upper != text && is_text(&upper)).then_some(upper)
}

/// De 1 a 40 caracteres, sin controles.
fn is_label(label: &str) -> bool {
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
