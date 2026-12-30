//! Perfiles de esfuerzo (U14-B): los pesos elegidos con que se calcula. No es
//! una medida, y no sabe nada de la consola ni de la ventana.

use crate::keyboard::Finger;

mod file;
mod store;

pub use file::{FORMAT, MAX_BYTES, VERSION};
pub use store::{
    data_folder, factory_named, Damage, Damaged, Listing, Store, StoreError, Stored, DATA_VARIABLE,
};

/// Los de fábrica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Factory {
    /// Equilibrado, el de por defecto.
    #[default]
    Balanced,
    /// Suave.
    Light,
    /// Fuerza.
    Strength,
    /// Solo distancia.
    Distance,
}

impl Factory {
    /// Los cuatro, en el orden en que se dan.
    pub const ALL: [Self; 4] = [Self::Balanced, Self::Light, Self::Strength, Self::Distance];

    /// Cómo se escribe en los archivos y en la consola.
    pub fn id(self) -> &'static str {
        ["balanced", "light", "strength", "distance"][self as usize]
    }

    /// El de ese id.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|own| own.id() == id)
    }

    /// Sus nombres, en español y en inglés.
    pub fn names(self) -> [&'static str; 2] {
        [
            ["Equilibrado", "Balanced"],
            ["Suave", "Light"],
            ["Fuerza", "Strength"],
            ["Solo distancia", "Distance only"],
        ][self as usize]
    }
}

/// Cómo se juntan lo que sube o baja un dedo y lo que se va a un lado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Formula {
    /// `f · (1 + v + l)`.
    Sum,
    /// `f · (1 + √(v² + l²))`.
    #[default]
    Straight,
    /// `f · (1 + log₂(1 + √(v² + l²)))`.
    Log,
}

impl Formula {
    /// Las tres.
    pub const ALL: [Self; 3] = [Self::Sum, Self::Straight, Self::Log];

    /// `sum`, `straight` o `log`.
    pub fn id(self) -> &'static str {
        ["sum", "straight", "log"][self as usize]
    }

    /// La de ese id.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|own| own.id() == id)
    }

    /// Lo que multiplica el peso del dedo, con `v` y `l` ya pesados.
    pub(crate) fn of(self, v: f64, l: f64) -> f64 {
        match self {
            Self::Sum => 1.0 + v + l,
            Self::Straight => 1.0 + v.hypot(l),
            Self::Log => 1.0 + (1.0 + v.hypot(l)).log2(),
        }
    }
}

/// Un perfil: cada peso, en centésimas exactas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// Su nombre; vacío en uno de fábrica, que no lleva ninguno propio.
    pub name: String,
    /// De qué perfil de fábrica salió.
    pub base: Factory,
    /// La fórmula de cada tecla.
    pub formula: Formula,
    /// El de cada dedo, en el orden de [`Finger::ALL`].
    pub fingers: [u32; 10],
    /// Lo que pesa una `u` hacia arriba.
    pub up: u32,
    /// Hacia abajo.
    pub down: u32,
    /// A los lados.
    pub side: u32,
    /// El castigo a dos teclas seguidas de un mismo dedo, según las filas que
    /// las separan: la misma, una, dos o más.
    pub same_finger: [u32; 3],
    /// El del meñique con el anular.
    pub pinky_ring: [u32; 3],
    /// El del anular con el medio.
    pub ring_middle: [u32; 3],
    /// El del medio con el índice.
    pub middle_index: [u32; 3],
    /// Lo que se suma a una pareja de dedos contiguos que hace LSB.
    pub lsb: u32,
    /// La carga que se busca por dedo, en centésimas de punto que suman 10000.
    pub target: Option<[u32; 10]>,
}

/// Por qué no se cambia un valor de un perfil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetError {
    /// No hay ningún valor con esa clave.
    Key,
    /// No van los valores que la clave pide: uno, o diez en el objetivo.
    Count,
    /// No es una fórmula.
    Formula,
    /// No es un peso: de 0 a 10, con dos decimales como mucho.
    Weight,
    /// No es un porcentaje: de 0 a 100, con dos decimales como mucho.
    Percent,
    /// Los objetivos no suman 100, sino estas centésimas.
    Sum(u32),
}

/// Las casillas de cada tabla de parejas, por las filas que separan las teclas.
pub const CELLS: [&str; 3] = ["same", "one", "two"];

/// Las tablas de parejas, como se escriben.
pub const TABLES: [&str; 4] = ["same_finger", "pinky_ring", "ring_middle", "middle_index"];

/// El objetivo de los valores escritos: diez, sueltos o juntos, o `none`.
fn target(values: &[&str]) -> Result<Option<[u32; 10]>, SetError> {
    let parts: Vec<&str> = values.iter().flat_map(|v| v.split_whitespace()).collect();
    if parts == ["none"] {
        return Ok(None);
    }
    if parts.len() != 10 {
        return Err(SetError::Count);
    }
    let mut found = [0; 10];
    for (own, part) in found.iter_mut().zip(parts) {
        let value = parse_hundredths(part).filter(|value| *value <= WHOLE_TARGET);
        *own = value.ok_or(SetError::Percent)?;
    }
    match found.iter().sum() {
        WHOLE_TARGET => Ok(Some(found)),
        other => Err(SetError::Sum(other)),
    }
}

/// Los pesos por dedo de una mano, del meñique al pulgar, en las dos.
fn mirrored([pinky, ring, middle, index, thumb]: [u32; 5]) -> [u32; 10] {
    [
        pinky, ring, middle, index, thumb, thumb, index, middle, ring, pinky,
    ]
}

impl Default for Profile {
    fn default() -> Self {
        Self::factory(Factory::default())
    }
}

impl Profile {
    /// El perfil de fábrica.
    pub fn factory(which: Factory) -> Self {
        let (fingers, side) = match which {
            Factory::Balanced => ([160, 130, 110, 100, 100], 200),
            Factory::Light => ([120, 110, 100, 100, 100], 200),
            Factory::Strength => ([280, 140, 100, 100, 100], 200),
            Factory::Distance => ([100; 5], 100),
        };
        // «Solo distancia» no juzga las parejas.
        let judged = u32::from(which != Factory::Distance);
        let table = |cells: [u32; 3]| cells.map(|cell| cell * judged);
        Self {
            name: String::new(),
            base: which,
            formula: Formula::Straight,
            fingers: mirrored(fingers),
            up: 100,
            down: 100,
            side,
            same_finger: table([250, 300, 400]),
            pinky_ring: table([50, 100, 150]),
            ring_middle: table([10, 20, 30]),
            middle_index: table([0, 0, 0]),
            lsb: 100 * judged,
            target: None,
        }
    }

    /// Es uno de los cuatro de fábrica, que no se modifican.
    ///
    /// Se sabe por de dónde sale: solo [`Profile::factory`] da uno sin nombre,
    /// que ningún archivo ni copia puede dar.
    pub fn is_factory(&self) -> bool {
        self.name.is_empty()
    }

    /// Con qué pedirlo: el id de uno de fábrica o el nombre de uno propio.
    pub fn id(&self) -> &str {
        match self.is_factory() {
            true => self.base.id(),
            false => &self.name,
        }
    }

    /// Cambia un valor por su clave: `formula`, el código de un dedo, `up`,
    /// `down`, `side`, `TABLA.same|one|two`, `lsb` o `target` (diez valores o
    /// `none`). Con un error no cambia nada.
    pub fn set(&mut self, key: &str, values: &[&str]) -> Result<(), SetError> {
        if key == "target" {
            self.target = target(values)?;
            return Ok(());
        }
        let cell = |key: &str| {
            let (table, cell) = key.split_once('.')?;
            let table = TABLES.iter().position(|own| *own == table)?;
            Some((table, CELLS.iter().position(|own| *own == cell)?))
        };
        let finger = Finger::ALL.into_iter().find(|finger| finger.code() == key);
        let found = if let Some(finger) = finger {
            &mut self.fingers[finger as usize]
        } else if let Some((table, cell)) = cell(key) {
            let table = match table {
                0 => &mut self.same_finger,
                1 => &mut self.pinky_ring,
                2 => &mut self.ring_middle,
                _ => &mut self.middle_index,
            };
            &mut table[cell]
        } else {
            match key {
                "up" => &mut self.up,
                "down" => &mut self.down,
                "side" => &mut self.side,
                "lsb" => &mut self.lsb,
                "formula" => {
                    let [value] = values else {
                        return Err(SetError::Count);
                    };
                    self.formula = Formula::from_id(value).ok_or(SetError::Formula)?;
                    return Ok(());
                }
                _ => return Err(SetError::Key),
            }
        };
        let [value] = values else {
            return Err(SetError::Count);
        };
        let value = parse_hundredths(value).filter(|value| *value <= MOST_WEIGHT);
        *found = value.ok_or(SetError::Weight)?;
        Ok(())
    }

    /// Devuelve la fórmula y los pesos del de fábrica del que salió; el nombre
    /// y el objetivo se quedan.
    pub fn reset(&mut self) {
        let factory = Self::factory(self.base);
        *self = Self {
            name: std::mem::take(&mut self.name),
            target: self.target,
            ..factory
        };
    }

    /// El peso de un dedo.
    pub fn finger(&self, finger: Finger) -> f64 {
        weight(self.fingers[finger as usize])
    }
}

/// Lo más que vale un peso, en centésimas.
pub const MOST_WEIGHT: u32 = 1000;

/// Lo más largo que puede ser un nombre, en caracteres.
pub const MOST_NAME: usize = 60;

/// Lo que suman los diez objetivos, en centésimas de punto.
pub const WHOLE_TARGET: u32 = 10_000;

/// Unas centésimas exactas escritas con punto o coma, sin pasar por un `f64`.
pub fn parse_hundredths(written: &str) -> Option<u32> {
    let (units, decimals) = written.split_once([',', '.']).unwrap_or((written, "0"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(units) || !digits(decimals) {
        return None;
    }
    // Los ceros de más no cambian el valor.
    let decimals = decimals.trim_end_matches('0');
    if decimals.len() > 2 {
        return None;
    }
    let hundredths: u32 = format!("{decimals:0<2}").parse().ok()?;
    let units: u32 = units.parse().ok()?;
    units.checked_mul(100)?.checked_add(hundredths)
}

/// Esas centésimas escritas sin ceros de más y con punto.
pub fn written(hundredths: u32) -> String {
    let (units, rest) = (hundredths / 100, hundredths % 100);
    match rest {
        0 => units.to_string(),
        _ if rest % 10 == 0 => format!("{units}.{}", rest / 10),
        _ => format!("{units}.{rest:02}"),
    }
}

/// Un nombre que vale: de 1 a 60 caracteres, sin controles ni blancos en los
/// extremos.
pub fn valid_name(name: &str) -> bool {
    let count = name.chars().count();
    (1..=MOST_NAME).contains(&count) && name.trim() == name && !name.chars().any(char::is_control)
}

/// El valor de un peso en centésimas.
pub(crate) fn weight(hundredths: u32) -> f64 {
    f64::from(hundredths) / 100.0
}
