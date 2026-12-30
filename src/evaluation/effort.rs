//! El esfuerzo (U14-B §1): un modelo con los pesos de un perfil, no una medida.
//! La geometría es la de [`super::reach`].

use std::collections::BTreeMap;

use crate::effort::{weight, Profile};
use crate::figures::significant;
use crate::keyboard::{Finger, Keyboard};

use super::reach;
use super::{Amount, Analysis, LsbThreshold, Metric};

/// Un esfuerzo y sobre qué se reparte.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Cost {
    /// El del texto entero; en una mezcla, por grafema.
    pub total: f64,
    /// Los grafemas escritos.
    pub per: Amount,
}

impl Cost {
    /// El de cada grafema; `None`, indefinido, si no hay ninguno.
    pub fn mean(self) -> Option<f64> {
        (!self.per.is_zero()).then(|| self.total / self.per.value())
    }
}

/// Lo que la carga de cada dedo se aparta de su objetivo (Q190).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Deviation {
    /// Carga menos objetivo, en puntos porcentuales, en el orden de
    /// [`Finger::ALL`].
    pub fingers: [f64; 10],
    /// La mitad de la suma de sus valores absolutos.
    pub total: f64,
}

/// Qué castiga a una pareja de pulsaciones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairKind {
    /// Un mismo dedo en dos teclas.
    SameFinger,
    /// Meñique y anular de una mano.
    PinkyRing,
    /// Anular y medio.
    RingMiddle,
    /// Medio e índice.
    MiddleIndex,
    /// Dos dedos contiguos que además se separan a lo ancho.
    Lsb,
}

impl PairKind {
    /// Las cinco, en el orden en que se dan.
    pub const ALL: [Self; 5] = [
        Self::SameFinger,
        Self::PinkyRing,
        Self::RingMiddle,
        Self::MiddleIndex,
        Self::Lsb,
    ];
}

/// Los castigos de una pareja de teclas, por clase.
fn penalties(
    keyboard: &Keyboard,
    profile: &Profile,
    pair: [(usize, Finger); 2],
    lsb: LsbThreshold,
) -> Option<[f64; 5]> {
    let mut found = [0.0; 5];
    let [(first, one), (second, other)] = pair;
    if one == other {
        // Repetir la tecla no castiga.
        if first != second {
            let height = |key| Some(reach::relative(keyboard, one, key)?.1);
            let rows = reach::rows_apart(height(first)? - height(second)?);
            found[PairKind::SameFinger as usize] = weight(profile.same_finger[rows]);
        }
    } else if reach::adjacent(one, other) {
        let marks = reach::stretches(keyboard, pair, lsb)?;
        let rows = if marks.contains(&Metric::ScissorsTwo) {
            2
        } else {
            usize::from(marks.contains(&Metric::ScissorsOne))
        };
        // Por el dedo de fuera: meñique, anular o medio.
        let (kind, table) = match one.rank().min(other.rank()) {
            0 => (PairKind::PinkyRing, profile.pinky_ring),
            1 => (PairKind::RingMiddle, profile.ring_middle),
            _ => (PairKind::MiddleIndex, profile.middle_index),
        };
        found[kind as usize] = weight(table[rows]);
        if marks.contains(&Metric::Lsb) {
            found[PairKind::Lsb as usize] = weight(profile.lsb);
        }
    }
    Some(found)
}

/// El esfuerzo de escribir un texto.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Effort {
    /// La parte de las teclas.
    pub keys: Cost,
    /// La de cada dedo, en el orden de [`Finger::ALL`]: suman la de las teclas.
    pub fingers: [Cost; 10],
    /// Las teclas más las parejas; `None` sin las parejas del texto.
    pub total: Option<Cost>,
    /// La parte de las parejas de pulsaciones seguidas.
    pub pairs: Option<Cost>,
    /// La de las parejas, por clase, en el orden de [`PairKind::ALL`].
    pub kinds: Option<[Cost; 5]>,
    /// El castigo acumulado de cada pareja de teclas que lo tiene.
    weighted: BTreeMap<[usize; 2], f64>,
}

/// Una pareja de teclas y lo que se le ha castigado en todo el texto.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct EffortPair<'a> {
    /// La primera tecla y la segunda.
    pub keys: [&'a str; 2],
    /// Su castigo.
    pub cost: Cost,
}

/// Cuántas parejas se dan.
const HEAVIEST: usize = 10;

impl Effort {
    /// Las parejas con más castigo acumulado, las primeras antes; en los
    /// empates, por orden de teclas. El ruido de las sumas no decide.
    pub(super) fn heaviest(&self) -> Vec<([usize; 2], Cost)> {
        let mut found: Vec<_> = self.weighted.iter().map(|(k, v)| (*k, *v)).collect();
        found.sort_by(|one, other| significant(other.1).total_cmp(&significant(one.1)));
        found.truncate(HEAVIEST);
        let cost = |total| Cost {
            total,
            per: self.keys.per,
        };
        found.into_iter().map(|(k, v)| (k, cost(v))).collect()
    }
}

impl Cost {
    fn mean_with(self, other: Self) -> Self {
        Self {
            total: (self.total + other.total) / 2.0,
            per: self.per.mean(other.per),
        }
    }
}

impl Effort {
    /// La media de dos escenarios del mismo texto.
    pub(super) fn mean(&self, other: &Self) -> Self {
        let mut fingers = self.fingers;
        let both = fingers.iter_mut().zip(other.fingers);
        both.for_each(|(one, other)| *one = one.mean_with(other));
        let part = |one: Option<Cost>, other: Option<Cost>| Some(one?.mean_with(other?));
        let kinds = self.kinds.zip(other.kinds).map(|(mut kinds, others)| {
            let both = kinds.iter_mut().zip(others);
            both.for_each(|(one, other)| *one = one.mean_with(other));
            kinds
        });
        // La que falta en un lado cuenta cero.
        let mut weighted = self.weighted.clone();
        for keys in other.weighted.keys() {
            weighted.entry(*keys).or_insert(0.0);
        }
        for (keys, cost) in &mut weighted {
            *cost = (*cost + other.weighted.get(keys).unwrap_or(&0.0)) / 2.0;
        }
        Self {
            weighted,
            total: part(self.total, other.total),
            pairs: part(self.pairs, other.pairs),
            kinds,
            keys: self.keys.mean_with(other.keys),
            fingers,
        }
    }
}

/// El esfuerzo de un análisis con esos pesos; `None` sin pulsaciones o sin un
/// reposo que haga falta.
pub(super) fn of(keyboard: &Keyboard, found: &Analysis, profile: &Profile) -> Option<Effort> {
    if !found.pressed() || !found.reached.unrested.is_empty() {
        return None;
    }
    let mut fingers = [0.0; 10];
    for (key, (times, finger)) in found.presses.iter().zip(&found.fingers).enumerate() {
        let Some(finger) = *finger else {
            continue;
        };
        if times.is_zero() {
            continue;
        }
        fingers[finger as usize] += of_press(keyboard, profile, finger, key)? * times.value();
    }
    let cost = |total| Cost {
        total,
        per: found.graphemes,
    };
    let keys: f64 = fingers.iter().sum();
    // Las mismas parejas de SFB, en orden.
    let mut kinds = [0.0; 5];
    let mut weighted = BTreeMap::new();
    for (&[first, second], times) in &found.windows.pairs {
        let [Some(one), Some(other)] = [first, second].map(|key| found.fingers[key]) else {
            continue;
        };
        let pair = [(first, one), (second, other)];
        let penalties = penalties(keyboard, profile, pair, found.lsb)?;
        let both = kinds.iter_mut().zip(penalties);
        both.for_each(|(sum, penalty)| *sum += penalty * times.value());
        let cost = penalties.iter().sum::<f64>() * times.value();
        if cost > 0.0 {
            weighted.insert([first, second], cost);
        }
    }
    let pairs = found.two.then(|| kinds.iter().sum::<f64>());
    Some(Effort {
        total: pairs.map(|pairs| cost(keys + pairs)),
        pairs: pairs.map(cost),
        kinds: found.two.then(|| kinds.map(cost)),
        keys: cost(keys),
        weighted,
        fingers: fingers.map(cost),
    })
}

/// Lo que una tecla se aparta del reposo de ese dedo, arriba o abajo y a un
/// lado, cada parte con su peso.
fn moved(keyboard: &Keyboard, profile: &Profile, finger: Finger, key: usize) -> Option<(f64, f64)> {
    let (x, y) = reach::relative(keyboard, finger, key)?;
    // Arriba es `y` negativa.
    let v = y.abs() * weight(if y < 0.0 { profile.up } else { profile.down });
    Some((v, x.abs() * weight(profile.side)))
}

/// Lo que cuesta pulsar una tecla con ese dedo; `None` sin su reposo.
fn of_press(keyboard: &Keyboard, profile: &Profile, finger: Finger, key: usize) -> Option<f64> {
    let (v, l) = moved(keyboard, profile, finger, key)?;
    Some(profile.finger(finger) * profile.formula.of(v, l))
}

/// De qué sale el esfuerzo de una tecla: su dedo y lo que se aparta del reposo,
/// ya pesado.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct KeyParts {
    /// El dedo que la pulsa.
    pub finger: Finger,
    /// Arriba o abajo, por «sube» o «baja».
    pub vertical: f64,
    /// A un lado, por «lado».
    pub lateral: f64,
}

/// Las partes de una tecla; `None` sin dedo o reposo, y en la que comparten los
/// pulgares, cuyo esfuerzo es una media.
pub fn key_parts(keyboard: &Keyboard, profile: &Profile, id: &str) -> Option<KeyParts> {
    let at = keyboard.position(id)?;
    let finger = keyboard.finger(id)?;
    if keyboard.keys()[at].shared_thumb && finger.is_thumb() {
        return None;
    }
    let (vertical, lateral) = moved(keyboard, profile, finger, at)?;
    Some(KeyParts {
        finger,
        vertical,
        lateral,
    })
}

/// El esfuerzo de pulsar una tecla, sin contar cuánto se usa; `None` sin dedo
/// o sin el reposo de su dedo. El de una que comparten los pulgares es la media
/// de los dos.
pub fn key_effort(keyboard: &Keyboard, profile: &Profile, id: &str) -> Option<f64> {
    let at = keyboard.position(id)?;
    let finger = keyboard.finger(id)?;
    let with = |finger| of_press(keyboard, profile, finger, at);
    if keyboard.keys()[at].shared_thumb && finger.is_thumb() {
        return Some((with(Finger::Lt)? + with(Finger::Rt)?) / 2.0);
    }
    with(finger)
}
