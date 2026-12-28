//! Cómo se escribe cada grafema: las pulsaciones de su ruta.

use std::collections::HashMap;

use crate::keyboard::{Finger, Function, Keyboard, Legend, Level};

use super::ShiftHand;

/// Las pulsaciones que escriben un grafema, en orden: posiciones de teclas.
#[derive(Debug, Clone)]
pub(super) struct Route {
    pub keys: Vec<usize>,
    /// Las veces que Shift no es de la mano preferida.
    pub fallbacks: usize,
}

/// Lo que hace falta de un teclado para buscar rutas.
pub(super) struct Router {
    fingers: Vec<Option<Finger>>,
    /// Las teclas que se mantienen para Shift.
    shifts: Vec<usize>,
    preferred: ShiftHand,
    /// Dónde se escribe cada grafema.
    sites: HashMap<String, Vec<(usize, Level)>>,
}

impl Router {
    pub fn new(keyboard: &Keyboard, preferred: ShiftHand) -> Self {
        let mut shifts = Vec::new();
        let mut sites: HashMap<String, Vec<(usize, Level)>> = HashMap::new();
        for (at, key) in keyboard.keys().iter().enumerate() {
            for (slot, legend) in keyboard.slots(&key.id) {
                match legend {
                    Legend::Function(Function::Shift) => shifts.push(at),
                    Legend::Text(text) => sites.entry(text).or_default().push((at, slot.level)),
                    _ => {}
                }
            }
        }
        let fingers = keyboard.keys().iter().map(|key| keyboard.finger(&key.id));
        Self {
            fingers: fingers.collect(),
            shifts,
            preferred,
            sites,
        }
    }

    pub fn fingers(&self) -> Vec<Option<Finger>> {
        self.fingers.clone()
    }

    /// La mejor ruta de un grafema.
    pub fn route(&self, grapheme: &str) -> Option<Route> {
        let sites = self.sites.get(grapheme)?.iter();
        let found = sites.filter_map(|&(key, level)| self.through(key, level));
        found.min_by_key(Route::rank)
    }

    /// La ruta que acaba en esa tecla y ese nivel, si es válida.
    fn through(&self, key: usize, level: Level) -> Option<Route> {
        let finger = self.fingers[key]?;
        let mut keys = Vec::new();
        let mut fallbacks = 0;
        if level == Level::Shift {
            let wanted = match self.preferred {
                ShiftHand::Opposite => !left(finger),
                ShiftHand::Left => true,
                ShiftHand::Right => false,
            };
            let (shift, other) = self.choose(&self.shifts, wanted, &[finger])?;
            keys.push(shift);
            fallbacks += usize::from(other);
        }
        keys.push(key);
        Some(Route { keys, fallbacks })
    }

    /// De las teclas que se mantienen, la primera con un dedo libre, mejor de
    /// la mano que se quiere; con ella, si no es de esa mano.
    fn choose(&self, held: &[usize], wanted: bool, busy: &[Finger]) -> Option<(usize, bool)> {
        let free = held.iter().filter_map(|&key| {
            let finger = self.fingers[key]?;
            (!busy.contains(&finger)).then_some((left(finger) != wanted, key))
        });
        free.min().map(|(other, key)| (key, other))
    }
}

impl Route {
    /// Cuanto menor, mejor: menos pulsaciones, con las manos preferidas y en
    /// el orden de las teclas.
    fn rank(&self) -> (usize, bool, Vec<usize>) {
        (self.keys.len(), self.fallbacks > 0, self.keys.clone())
    }
}

/// La mano izquierda.
pub(super) fn left(finger: Finger) -> bool {
    (finger as usize) < 5
}
