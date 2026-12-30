//! Perfiles de esfuerzo (U14-B): los pesos elegidos con que se calcula. No es
//! una medida, y no sabe nada de la consola ni de la ventana.

use crate::keyboard::Finger;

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

    /// El peso de un dedo.
    pub fn finger(&self, finger: Finger) -> f64 {
        weight(self.fingers[finger as usize])
    }
}

/// El valor de un peso en centésimas.
pub(crate) fn weight(hundredths: u32) -> f64 {
    f64::from(hundredths) / 100.0
}
