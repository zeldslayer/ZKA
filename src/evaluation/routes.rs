//! Cómo se escribe cada grafema: las pulsaciones de su ruta.

use std::collections::HashMap;

use crate::keyboard::{Finger, Function, Keyboard, Legend, Level};

/// Las pulsaciones que escriben un grafema, en orden: posiciones de teclas.
#[derive(Debug, Clone)]
pub(super) struct Route {
    pub keys: Vec<usize>,
}

/// Lo que hace falta de un teclado para buscar rutas.
pub(super) struct Router {
    fingers: Vec<Option<Finger>>,
    /// Las teclas que se mantienen para Shift.
    shifts: Vec<usize>,
    /// Dónde se escribe cada grafema.
    sites: HashMap<String, Vec<(usize, Level)>>,
}

impl Router {
    pub fn new(keyboard: &Keyboard) -> Self {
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
            sites,
        }
    }

    pub fn fingers(&self) -> Vec<Option<Finger>> {
        self.fingers.clone()
    }

    pub fn route(&self, grapheme: &str) -> Option<Route> {
        let &(key, level) = self.sites.get(grapheme)?.first()?;
        let mut keys = Vec::new();
        if level == Level::Shift {
            keys.push(*self.shifts.first()?);
        }
        keys.push(key);
        Some(Route { keys })
    }
}
