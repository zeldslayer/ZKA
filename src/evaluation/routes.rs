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
    altgrs: Vec<usize>,
    /// Por capa, las teclas que la activan.
    layers: HashMap<String, Vec<usize>>,
    preferred: ShiftHand,
    /// Dónde se escribe cada grafema.
    sites: HashMap<String, Vec<Site>>,
}

/// Un sitio de una tecla.
#[derive(Debug, Clone)]
struct Site {
    key: usize,
    layer: Option<String>,
    level: Level,
}

impl Router {
    pub fn new(keyboard: &Keyboard, preferred: ShiftHand) -> Self {
        let (mut shifts, mut altgrs) = (Vec::new(), Vec::new());
        let mut layers: HashMap<String, Vec<usize>> = HashMap::new();
        let mut sites: HashMap<String, Vec<Site>> = HashMap::new();
        for (at, key) in keyboard.keys().iter().enumerate() {
            for (slot, legend) in keyboard.slots(&key.id) {
                let written = match legend {
                    Legend::Text(text) => text,
                    Legend::Function(Function::Enter) => "\n".to_owned(),
                    Legend::Function(function) => {
                        match function {
                            Function::Shift => shifts.push(at),
                            Function::AltGr => altgrs.push(at),
                            Function::Layer(name) => layers.entry(name).or_default().push(at),
                            _ => {}
                        }
                        continue;
                    }
                    _ => continue,
                };
                sites.entry(written).or_default().push(Site {
                    key: at,
                    layer: slot.layer.map(str::to_owned),
                    level: slot.level,
                });
            }
        }
        let fingers = keyboard.keys().iter().map(|key| keyboard.finger(&key.id));
        Self {
            fingers: fingers.collect(),
            shifts,
            altgrs,
            layers,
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
        sites
            .filter_map(|site| self.through(site))
            .min_by_key(Route::rank)
    }

    /// La ruta `[Shift][AltGr][capa][tecla]` de un sitio, si es válida: cada
    /// tecla que se mantiene y la que se pulsa, con dedos distintos.
    fn through(&self, site: &Site) -> Option<Route> {
        let finger = self.fingers[site.key]?;
        let opposite = !left(finger);
        let shift = matches!(site.level, Level::Shift | Level::ShiftAltGr).then(|| {
            let wanted = match self.preferred {
                ShiftHand::Opposite => opposite,
                ShiftHand::Left => true,
                ShiftHand::Right => false,
            };
            (&self.shifts[..], wanted)
        });
        let altgr = matches!(site.level, Level::AltGr | Level::ShiftAltGr)
            .then_some((&self.altgrs[..], opposite));
        let layer = site.layer.as_ref().map(|name| {
            let keys = self.layers.get(name).map_or(&[][..], Vec::as_slice);
            (keys, opposite)
        });
        let needed: Vec<(&[usize], bool)> = [shift, altgr, layer].into_iter().flatten().collect();
        let (mut keys, others) = self.hold(&needed, &mut vec![finger])?;
        keys.push(site.key);
        Some(Route {
            fallbacks: usize::from(shift.is_some() && others.first() == Some(&true)),
            keys,
        })
    }

    /// Una tecla por cada modificador, todas con dedos libres: la mejor
    /// combinación, mirando primero las manos preferidas en el orden de los
    /// modificadores y después el orden de las teclas. Con ellas, cuáles no
    /// son de la mano preferida.
    fn hold(
        &self,
        needed: &[(&[usize], bool)],
        busy: &mut Vec<Finger>,
    ) -> Option<(Vec<usize>, Vec<bool>)> {
        let Some((&(held, wanted), rest)) = needed.split_first() else {
            return Some((Vec::new(), Vec::new()));
        };
        let mut best: Option<(Vec<bool>, Vec<usize>)> = None;
        // Las teclas de un mismo dedo son intercambiables: basta la primera.
        for (other, key, finger) in self.free(held, wanted, busy) {
            busy.push(finger);
            let found = self.hold(rest, busy);
            busy.pop();
            let Some((mut keys, mut others)) = found else {
                continue;
            };
            keys.insert(0, key);
            others.insert(0, other);
            if best.as_ref().is_none_or(|best| (&others, &keys) < (&best.0, &best.1)) {
                best = Some((others, keys));
            }
        }
        best.map(|(others, keys)| (keys, others))
    }

    /// La primera tecla de cada dedo libre, y si no es de la mano que se
    /// quiere.
    fn free(&self, held: &[usize], wanted: bool, busy: &[Finger]) -> Vec<(bool, usize, Finger)> {
        let mut found: Vec<(bool, usize, Finger)> = Vec::new();
        for &key in held {
            let Some(finger) = self.fingers[key] else {
                continue;
            };
            if !busy.contains(&finger) && found.iter().all(|(_, _, taken)| *taken != finger) {
                found.push((left(finger) != wanted, key, finger));
            }
        }
        found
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
