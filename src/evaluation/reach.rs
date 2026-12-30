//! Distancias desde el reposo (METRICS §4; U14-A). Cada tecla se mide en su
//! centro, en `u`, y las sumas van en un orden fijo.

use std::collections::BTreeMap;

use crate::keyboard::{Finger, Hand, Keyboard};

use super::amount::{Amount, Fraction};
use super::windows::Metric;
use crate::figures::significant;

/// Desde qué diferencia de alto, en `u`, hay tijera de una fila y de dos
/// (Q171). El margen es para la columna interior de las partidas.
const ONE_ROW: f64 = 0.75;
const TWO_ROWS: f64 = 1.75;

/// Lo que puede faltar a un umbral y aún llegar a él.
const TOLERANCE: f64 = 1e-9;

/// La separación añadida desde la que hay LSB (Q170): de 0,25 a 3 `u`, en
/// centésimas exactas; si no se pide otra cosa, 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LsbThreshold(u32);

impl Default for LsbThreshold {
    fn default() -> Self {
        Self(100)
    }
}

impl LsbThreshold {
    /// El de esas centésimas; `None` fuera de 25 a 300.
    pub fn from_hundredths(hundredths: u32) -> Option<Self> {
        (25..=300).contains(&hundredths).then_some(Self(hundredths))
    }

    /// Sus centésimas de `u`.
    pub fn hundredths(self) -> u32 {
        self.0
    }

    fn u(self) -> f64 {
        f64::from(self.0) / 100.0
    }
}

/// Unas `u` y sobre qué se reparten.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Length {
    /// Las del texto entero; en una mezcla, por grafema.
    pub u: f64,
    /// Aquello entre lo que se dividen.
    pub per: Amount,
}

impl Length {
    /// Las `u` por cada uno; `None`, indefinido, si no hay ninguno.
    pub fn mean(self) -> Option<f64> {
        (!self.per.is_zero()).then(|| self.u / self.per.value())
    }
}

/// El recorrido estimado de los dedos, ida y vuelta desde su reposo.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Travel {
    /// El de todos, por grafema escrito.
    pub total: Length,
    /// El mismo sin los pulgares, sobre los mismos grafemas.
    pub without_thumbs: Length,
    /// El de cada dedo, en el orden de [`Finger::ALL`].
    pub fingers: [Length; 10],
}

/// Las pulsaciones por fila (Q175): la `y` de la tecla desde el reposo de su
/// dedo, al entero más próximo. Las seis suman A.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Rows {
    /// Dos filas o más arriba.
    pub two_up: Fraction,
    /// Una arriba.
    pub one_up: Fraction,
    /// En la del reposo.
    pub home: Fraction,
    /// Una abajo.
    pub one_down: Fraction,
    /// Dos o más abajo.
    pub two_down: Fraction,
    /// Las de los pulgares, aparte.
    pub thumbs: Fraction,
}

/// En cuál de las cinco filas cae esa `y`, de arriba abajo; las mitades, a la
/// más lejana.
fn row(y: f64) -> usize {
    let limits = [-1.5, -0.5];
    let up = limits.iter().filter(|limit| y <= **limit + TOLERANCE);
    let down = limits.iter().filter(|limit| y >= -**limit - TOLERANCE);
    2 + down.count() - up.count()
}

/// Todo lo que sale de medir las pulsaciones y sus parejas.
#[derive(Debug, Clone)]
pub(super) struct Reached {
    /// Los dedos con pulsaciones y sin reposo: con alguno, lo demás no vale.
    pub unrested: Vec<Finger>,
    pub travel: Travel,
    /// El alcance, `Σ d(p, h)`, sobre las pulsaciones.
    pub reach: Length,
    pub rows: Rows,
    /// Las veces de cada métrica de parejas.
    pub events: BTreeMap<Metric, Amount>,
    /// Las veces de cada pareja de teclas en las métricas de
    /// [`HEAVIEST_OF`].
    pub weighted: BTreeMap<Metric, Weighted>,
}

/// Las veces de cada pareja de teclas.
pub(super) type Weighted = BTreeMap<[usize; 2], Amount>;

/// Las parejas que más pesan, las más pesadas primero. En los empates, por
/// orden de teclas. Las tasas se comparan por las cifras que valen: el ruido no
/// decide.
pub(super) fn heaviest(pairs: &Weighted) -> Vec<([usize; 2], Amount)> {
    let weight = |times: Amount| match times {
        Amount::Count(_) | Amount::Halves(_) => times.value(),
        Amount::Rate(rate) => significant(rate),
    };
    let mut found: Vec<_> = pairs.iter().map(|(keys, times)| (*keys, *times)).collect();
    found.sort_by(|one, other| weight(other.1).total_cmp(&weight(one.1)));
    found.truncate(HEAVIEST);
    found
}

/// De qué métricas se dan las parejas, y cuántas.
const HEAVIEST_OF: [Metric; 2] = [Metric::Lsb, Metric::ScissorsTwo];
const HEAVIEST: usize = 10;

/// La distancia entre los centros de dos teclas.
fn between(keyboard: &Keyboard, one: usize, other: usize) -> f64 {
    let (one, other) = (&keyboard.keys()[one], &keyboard.keys()[other]);
    (one.x - other.x).hypot(one.y - other.y)
}

/// Dónde está una tecla desde el reposo de un dedo, en la mano de este: `x`
/// positiva hacia el meñique e `y` hacia el pulgar, como
/// [`Keyboard::local`].
pub(super) fn relative(keyboard: &Keyboard, finger: Finger, key: usize) -> Option<(f64, f64)> {
    let home = &keyboard.keys()[rest(keyboard, finger)?];
    let key = &keyboard.keys()[key];
    let (turned, pinky) = match finger.hand() {
        Hand::Left => (keyboard.geometry().left_angle, -1.0),
        Hand::Right => (keyboard.geometry().right_angle, 1.0),
    };
    let (dx, dy) = (key.x - home.x, key.y - home.y);
    let (sin, cos) = turned.to_radians().sin_cos();
    Some((pinky * (cos * dx + sin * dy), cos * dy - sin * dx))
}

/// Dos dedos contiguos de una mano, sin pulgares: solo ellos dan LSB y
/// tijeras.
pub(super) fn adjacent(one: Finger, other: Finger) -> bool {
    one.hand() == other.hand()
        && one.rank().abs_diff(other.rank()) == 1
        && !one.is_thumb()
        && !other.is_thumb()
}

/// Cuántas filas separan dos teclas con esa diferencia de alto: 0, 1, o 2 o
/// más.
pub(super) fn rows_apart(apart: f64) -> usize {
    let apart = apart.abs();
    usize::from(apart >= ONE_ROW - TOLERANCE) + usize::from(apart >= TWO_ROWS - TOLERANCE)
}

/// Lo que es una pareja de pulsaciones, cada una con su dedo.
pub(super) fn stretches(
    keyboard: &Keyboard,
    mut pair: [(usize, Finger); 2],
    lsb: LsbThreshold,
) -> Option<Vec<Metric>> {
    // El de fuera, el de menor rango, primero.
    pair.sort_by_key(|(_, finger)| finger.rank());
    let [outer, inner] = pair.map(|(key, finger)| relative(keyboard, finger, key));
    let (outer, inner) = (outer?, inner?);
    let mut found = Vec::new();
    if outer.0 - inner.0 >= lsb.u() - TOLERANCE {
        found.push(Metric::Lsb);
    }
    // Abajo está el de mayor `y`.
    let apart = outer.1 - inner.1;
    let below = pair[usize::from(apart < 0.0)].1;
    let scissors = match rows_apart(apart) {
        2 => Some((Metric::ScissorsTwo, Metric::ScissorsTwoMiddleDown)),
        1 => Some((Metric::ScissorsOne, Metric::ScissorsOneMiddleDown)),
        _ => None,
    };
    if let Some((any, middle_down)) = scissors {
        found.push(any);
        if matches!(below, Finger::Lm | Finger::Lr | Finger::Rm | Finger::Rr) {
            found.push(middle_down);
        }
    }
    Some(found)
}

/// La tecla de reposo de un dedo.
fn rest(keyboard: &Keyboard, finger: Finger) -> Option<usize> {
    keyboard.position(keyboard.rest(finger)?)
}

pub(super) fn measure(
    keyboard: &Keyboard,
    fingers: &[Option<Finger>],
    presses: &[Amount],
    pairs: &BTreeMap<[usize; 2], Amount>,
    graphemes: Amount,
    lsb: LsbThreshold,
) -> Reached {
    // Por dedo: de él salen los totales.
    let mut travelled = [0.0; 10];
    // Las cinco filas y los pulgares.
    let mut by_row = [graphemes.zero(); 6];
    let mut reach = Length {
        u: 0.0,
        per: graphemes.zero(),
    };
    for (key, (times, finger)) in presses.iter().zip(fingers).enumerate() {
        let Some(finger) = *finger else {
            continue;
        };
        let Some(home) = rest(keyboard, finger) else {
            continue;
        };
        let away = between(keyboard, key, home) * times.value();
        travelled[finger as usize] += 2.0 * away;
        reach.u += away;
        reach.per.add(*times);
        let at = match relative(keyboard, finger, key) {
            _ if finger.is_thumb() => 5,
            Some((_, y)) => row(y),
            None => continue,
        };
        by_row[at].add(*times);
    }
    // Seguidas con un mismo dedo, va de una tecla a la otra sin pasar por el
    // reposo; con la misma tecla no se mueve (Q167).
    for (&[one, other], times) in pairs {
        let Some(finger) = fingers[one].filter(|finger| fingers[other] == Some(*finger)) else {
            continue;
        };
        let Some(home) = rest(keyboard, finger) else {
            continue;
        };
        let direct = between(keyboard, one, other);
        let back = between(keyboard, one, home) + between(keyboard, home, other);
        travelled[finger as usize] += (direct - back) * times.value();
    }
    let [two_up, one_up, home, one_down, two_down, thumbs] =
        by_row.map(|part| Fraction::new(part, reach.per));
    let rows = Rows {
        two_up,
        one_up,
        home,
        one_down,
        two_down,
        thumbs,
    };
    let mut events = BTreeMap::from(Metric::OF_REACH.map(|metric| (metric, graphemes.zero())));
    let mut weighted = BTreeMap::from(HEAVIEST_OF.map(|metric| (metric, Weighted::new())));
    for (&keys, times) in pairs {
        let [Some(one), Some(other)] = keys.map(|key| fingers[key]) else {
            continue;
        };
        if !adjacent(one, other) {
            continue;
        }
        let pair = [(keys[0], one), (keys[1], other)];
        for metric in stretches(keyboard, pair, lsb).into_iter().flatten() {
            let count = events.get_mut(&metric).expect("puesta antes");
            count.add(*times);
            if let Some(found) = weighted.get_mut(&metric) {
                found.insert(keys, *times);
            }
        }
    }
    let length = |wanted: &dyn Fn(Finger) -> bool| {
        let own = Finger::ALL.into_iter().filter(|finger| wanted(*finger));
        Length {
            u: own.map(|finger| travelled[finger as usize]).sum(),
            per: graphemes,
        }
    };
    let unrested = Finger::ALL.into_iter().filter(|own| {
        let mut pressed = presses.iter().zip(fingers);
        rest(keyboard, *own).is_none()
            && pressed.any(|(times, finger)| *finger == Some(*own) && !times.is_zero())
    });
    let unrested = unrested.collect();
    let travel = Travel {
        total: length(&|_| true),
        without_thumbs: length(&|finger| !finger.is_thumb()),
        fingers: Finger::ALL.map(|own| length(&|finger| finger == own)),
    };
    Reached {
        unrested,
        travel,
        reach,
        rows,
        events,
        weighted,
    }
}
