//! Cómo se escribe cada grafema: las pulsaciones de su ruta.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};

use unicode_normalization::UnicodeNormalization;

use crate::keyboard::{Finger, Function, Hand, Key, Keyboard, Legend, Level, DEAD_KEYS};

use super::{Options, ShiftHand, Unreachable};

/// Las pulsaciones que escriben un grafema, en orden: posiciones de teclas.
#[derive(Debug, Clone)]
pub(super) struct Route {
    pub keys: Vec<usize>,
    /// Dónde cuenta cada una: su capa y su nivel.
    pub at: Vec<Spot>,
    /// Cuántas de las últimas son de la tecla que escribe al final: ella y lo
    /// que se mantiene para ella, sin la tecla muerta.
    tail: usize,
    /// Las veces que Shift no es de la mano preferida.
    pub fallbacks: usize,
    /// Alguna tecla que se mantiene no es de la mano preferida.
    other: bool,
    /// Usa una tecla muerta.
    dead: bool,
    /// Las teclas que escriben, sin las que se mantienen.
    pressed: Vec<usize>,
    /// Sus sitios.
    sites: Vec<Spot>,
}

/// Una capa (`None`, la base) y un nivel.
pub(super) type Spot = (Option<String>, Level);

/// Lo que hace falta de un teclado para buscar rutas.
pub(super) struct Router {
    fingers: Vec<Option<Finger>>,
    /// Qué teclas son del numérico.
    numpad: Vec<bool>,
    /// Las teclas que se mantienen para Shift.
    shifts: Vec<usize>,
    altgrs: Vec<usize>,
    /// Por capa, las teclas que la activan.
    layers: HashMap<String, Vec<usize>>,
    preferred: ShiftHand,
    /// La tecla Bloq Mayús, si se usa.
    caps: Option<usize>,
    /// Por grafema, la tecla en que deben acabar sus rutas.
    chosen: HashMap<String, usize>,
    /// Dónde se escribe cada grafema.
    sites: HashMap<String, Vec<Site>>,
    /// Dónde está cada tecla muerta, por su marca suelta.
    dead: HashMap<char, Vec<Site>>,
}

/// Un sitio de una tecla.
#[derive(Debug, Clone)]
struct Site {
    key: usize,
    layer: Option<String>,
    level: Level,
}

impl Router {
    pub fn new(keyboard: &Keyboard, options: &Options) -> Self {
        let (mut shifts, mut altgrs) = (Vec::new(), Vec::new());
        let mut layers: HashMap<String, Vec<usize>> = HashMap::new();
        let mut sites: HashMap<String, Vec<Site>> = HashMap::new();
        let mut dead: HashMap<char, Vec<Site>> = HashMap::new();
        let mut caps = None;
        let used = |key: &Key| options.numpad || !key.is_numpad();
        let keys = keyboard.keys().iter().enumerate();
        for (at, key) in keys.filter(|(_, key)| used(key)) {
            for (slot, legend) in keyboard.slots(&key.id) {
                // Del numérico, solo lo que escribe: ni sus modificadores ni
                // sus capas.
                let held = matches!(
                    legend,
                    Legend::Function(ref function) if *function != Function::Enter
                );
                if key.is_numpad() && (held || slot.layer.is_some()) {
                    continue;
                }
                let site = Site {
                    key: at,
                    layer: slot.layer.map(str::to_owned),
                    level: slot.level,
                };
                match legend {
                    Legend::Text(text) => sites.entry(text).or_default().push(site),
                    Legend::Dead(mark) => dead.entry(mark).or_default().push(site),
                    Legend::Function(function) => match function {
                        Function::Enter => sites.entry("\n".to_owned()).or_default().push(site),
                        Function::Shift => shifts.push(at),
                        Function::AltGr => altgrs.push(at),
                        Function::Layer(name) => layers.entry(name).or_default().push(at),
                        Function::Caps if keyboard.finger(&key.id).is_some() => {
                            caps = caps.or(Some(at));
                        }
                        Function::Caps => {}
                    },
                    Legend::Label(_) => {}
                }
            }
        }
        let fingers = keyboard.keys().iter().map(|key| keyboard.finger(&key.id));
        let numpad = keyboard.keys().iter().map(Key::is_numpad);
        Self {
            numpad: numpad.collect(),
            fingers: fingers.collect(),
            shifts,
            altgrs,
            layers,
            preferred: options.shift,
            caps: caps.filter(|_| options.caps_lock),
            chosen: options
                .chosen
                .iter()
                .filter_map(|(grapheme, id)| {
                    let grapheme = grapheme.nfc().collect();
                    Some((grapheme, keyboard.position(id)?))
                })
                .collect(),
            sites,
            dead,
        }
    }

    pub fn fingers(&self) -> Vec<Option<Finger>> {
        self.fingers.clone()
    }

    /// El mismo teclado con el pulgar contrario en esas teclas.
    pub fn with_other_thumb(mut self, keys: &[usize]) -> Self {
        for &key in keys {
            self.fingers[key] = match self.fingers[key] {
                Some(Finger::Lt) => Some(Finger::Rt),
                Some(Finger::Rt) => Some(Finger::Lt),
                other => other,
            };
        }
        self
    }

    /// Algún sitio que escribe tiene una ruta válida.
    pub fn types_something(&self) -> bool {
        let mut sites = self.sites.values().flatten();
        sites.any(|site| self.through(site).is_some())
    }

    /// Esa tecla escribe el grafema, sola o como base de una tecla muerta.
    pub fn written_by(&self, grapheme: &str, key: usize) -> bool {
        let grapheme: String = grapheme.nfc().collect();
        let on = |grapheme: &str| {
            let sites = self.sites.get(grapheme);
            sites.is_some_and(|sites| sites.iter().any(|site| site.key == key))
        };
        let composed = composition(&grapheme)
            .is_some_and(|(mark, base)| self.dead.contains_key(&mark) && on(&base.to_string()));
        on(&grapheme) || composed
    }

    pub fn caps(&self) -> Option<usize> {
        self.caps
    }

    /// La mejor ruta de un grafema: en un sitio que lo escribe, o con una
    /// tecla muerta y su base.
    pub fn route(&self, grapheme: &str) -> Option<Route> {
        self.search(grapheme, true)
    }

    /// La mejor ruta sin Shift.
    pub fn unshifted(&self, grapheme: &str) -> Option<Route> {
        self.search(grapheme, false)
    }

    fn search(&self, grapheme: &str, shift: bool) -> Option<Route> {
        let wanted = self.chosen.get(grapheme).copied();
        let direct = self.direct(grapheme, wanted, shift);
        let composed = composition(grapheme).and_then(|(mark, base)| {
            let dead = self.best(self.dead.get(&mark)?, None, shift, false);
            // La tecla pedida es la de la base, la última de la ruta.
            let base = self.direct(&base.to_string(), wanted, shift);
            let pairs = dead.iter().flat_map(|dead| {
                let joined = base.iter().map(|base| dead.clone().then(base));
                joined.collect::<Vec<_>>()
            });
            pairs.min_by(Route::compare)
        });
        direct.into_iter().chain(composed).min_by(Route::compare)
    }

    /// Por qué no hay ruta para un grafema: la causa del primer sitio que lo
    /// escribe, en el orden de las teclas.
    pub fn why_not(&self, grapheme: &str) -> Unreachable {
        let chosen = self.chosen.get(grapheme);
        if chosen.is_some() && !self.best_of_all(grapheme).is_empty() {
            return Unreachable::ChosenKey;
        }
        let direct = self.sites.get(grapheme).into_iter().flatten();
        // Con tecla muerta, fallan la muerta o la base.
        let composed = composition(grapheme).and_then(|(mark, base)| {
            let dead = self.dead.get(&mark)?;
            let base = self.sites.get(&base.to_string())?;
            Some(dead.iter().chain(base))
        });
        let mut sites = direct.chain(composed.into_iter().flatten());
        sites
            .find_map(|site| self.blocked(site))
            .unwrap_or(Unreachable::NotOnKeyboard)
    }

    /// Las rutas de un grafema sin mirar la tecla elegida.
    fn best_of_all(&self, grapheme: &str) -> Vec<Route> {
        let direct = self.direct(grapheme, None, true);
        if !direct.is_empty() {
            return direct;
        }
        let composed = composition(grapheme).and_then(|(mark, base)| {
            let dead = self.best(self.dead.get(&mark)?, None, true, false);
            let base = self.direct(&base.to_string(), None, true);
            Some(dead.first()?.clone().then(base.first()?))
        });
        composed.into_iter().collect()
    }

    /// Qué impide pulsar un sitio.
    fn blocked(&self, site: &Site) -> Option<Unreachable> {
        if self.through(site).is_some() {
            return None;
        }
        if self.fingers[site.key].is_none() {
            return Some(Unreachable::NoFinger);
        }
        let altgr = matches!(site.level, Level::AltGr | Level::ShiftAltGr);
        let layer = site.layer.as_ref().map(|name| {
            let keys = self.layers.get(name);
            keys.map_or(&[][..], Vec::as_slice)
        });
        if layer.is_some_and(<[usize]>::is_empty) {
            return Some(Unreachable::IdleLayer);
        }
        if (site.shifted() && self.shifts.is_empty()) || (altgr && self.altgrs.is_empty()) {
            return Some(Unreachable::NoModifier);
        }
        let held = [
            site.shifted().then_some(&self.shifts[..]),
            altgr.then_some(&self.altgrs[..]),
            layer,
        ];
        let unfingered = |keys: &[usize]| keys.iter().all(|key| self.fingers[*key].is_none());
        if held.into_iter().flatten().any(unfingered) {
            return Some(Unreachable::NoFinger);
        }
        Some(Unreachable::FingerClash)
    }

    /// Las rutas de los sitios que escriben un grafema.
    fn direct(&self, grapheme: &str, wanted: Option<usize>, shift: bool) -> Vec<Route> {
        let digit = grapheme.len() == 1 && grapheme.starts_with(|c: char| c.is_ascii_digit());
        self.sites
            .get(grapheme)
            .map_or_else(Vec::new, |sites| self.best(sites, wanted, shift, digit))
    }

    /// De las rutas de unos sitios, las que pueden acabar siendo la mejor: la
    /// primera de cada número de pulsaciones y cada estado de las manos. Así no
    /// se combinan miles con miles.
    fn best(&self, sites: &[Site], wanted: Option<usize>, shift: bool, digit: bool) -> Vec<Route> {
        let mut found: BTreeMap<(usize, bool), Route> = BTreeMap::new();
        let sites = sites
            .iter()
            .filter(|site| wanted.is_none_or(|key| site.key == key))
            .filter(|site| shift || !site.shifted());
        let mut routes: Vec<(bool, Route)> = sites
            .filter_map(|site| Some((self.numpad[site.key], self.through(site)?)))
            .collect();
        // Con el numérico en uso, las cifras se escriben con él y lo demás, con
        // el bloque principal, salvo que se pida una tecla. Lo que solo está en
        // el otro lado se escribe allí. Sin usarlo, el numérico no tiene sitios.
        if wanted.is_none() && routes.iter().any(|(numpad, _)| *numpad == digit) {
            routes.retain(|(numpad, _)| *numpad == digit);
        }
        for (_, route) in routes {
            let class = (route.keys.len(), route.other);
            match found.get(&class) {
                Some(kept) if kept.preference() <= route.preference() => {}
                _ => {
                    found.insert(class, route);
                }
            }
        }
        found.into_values().collect()
    }

    /// La ruta `[Shift][AltGr][capa][tecla]` de un sitio, si es válida: cada
    /// tecla que se mantiene y la que se pulsa, con dedos distintos.
    fn through(&self, site: &Site) -> Option<Route> {
        let finger = self.fingers[site.key]?;
        let opposite = finger.hand() != Hand::Left;
        let shift = site.shifted().then(|| {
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
            other: others.contains(&true),
            dead: false,
            pressed: vec![site.key],
            sites: vec![site.order()],
            // Lo que se mantiene cuenta donde la tecla que escribe.
            at: vec![site.order(); keys.len()],
            tail: keys.len(),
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
            if best
                .as_ref()
                .is_none_or(|best| (&others, &keys) < (&best.0, &best.1))
            {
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
                found.push(((finger.hand() == Hand::Left) != wanted, key, finger));
            }
        }
        found
    }
}

/// Lo que decide entre dos rutas: cuanto menor, mejor.
type Preference<'a> = (
    usize,
    bool,
    bool,
    &'a [usize],
    &'a [(Option<String>, Level)],
    &'a [usize],
);

impl Route {
    /// Menos pulsaciones; sin tecla muerta; con todas las manos preferidas; el
    /// orden de las teclas que escriben y el de sus sitios; y, por último, el de
    /// las teclas que se mantienen.
    fn preference(&self) -> Preference<'_> {
        (
            self.keys.len(),
            self.dead,
            self.other,
            &self.pressed,
            &self.sites,
            &self.keys,
        )
    }

    /// Con la mayúscula de lo que escribe: lo que Bloq Mayús convierte se ve
    /// en el nivel con Shift de su capa.
    pub fn capitalized(mut self) -> Self {
        let tail = self.at.len() - self.tail;
        for (_, level) in &mut self.at[tail..] {
            *level = match level {
                Level::Plain | Level::Shift => Level::Shift,
                Level::AltGr | Level::ShiftAltGr => Level::ShiftAltGr,
            };
        }
        self
    }

    /// Con la pulsación de esa tecla antes.
    pub fn preceded_by(mut self, key: usize) -> Self {
        self.keys.insert(0, key);
        // Bloq Mayús cuenta donde la última, la que escribe.
        let spot = self.at.last().expect("una ruta no está vacía").clone();
        self.at.insert(0, spot);
        self
    }

    /// Con la pulsación de esa tecla después.
    pub fn followed_by(mut self, key: usize) -> Self {
        self.keys.push(key);
        self.at.extend(self.at.last().cloned());
        self
    }

    fn compare(&self, other: &Self) -> Ordering {
        self.preference().cmp(&other.preference())
    }

    /// La ruta de una tecla muerta seguida de la de su base.
    fn then(mut self, base: &Route) -> Self {
        self.keys.extend(&base.keys);
        self.at.extend(base.at.iter().cloned());
        self.tail = base.tail;
        self.pressed.extend(&base.pressed);
        self.sites.extend(base.sites.iter().cloned());
        self.fallbacks += base.fallbacks;
        self.other |= base.other;
        self.dead = true;
        self
    }
}

impl Site {
    fn shifted(&self) -> bool {
        matches!(self.level, Level::Shift | Level::ShiftAltGr)
    }

    /// `base` antes que las capas, y en cada una el orden de los niveles.
    fn order(&self) -> (Option<String>, Level) {
        (self.layer.clone(), self.level)
    }
}

/// La marca suelta y la base con que se escribe un grafema de un carácter cuya
/// descomposición es exactamente una base y la combinante de una tecla muerta;
/// la marca suelta se escribe con la muerta y el espacio.
fn composition(grapheme: &str) -> Option<(char, char)> {
    let mut chars = grapheme.chars();
    let only = chars.next().filter(|_| chars.next().is_none())?;
    if DEAD_KEYS.iter().any(|(mark, _)| *mark == only) {
        return Some((only, ' '));
    }
    let parts: Vec<char> = std::iter::once(only).nfd().take(3).collect();
    let [base, combining] = parts[..] else {
        return None;
    };
    let mark = DEAD_KEYS.iter().find(|(_, added)| *added == combining)?;
    Some((mark.0, base))
}
