//! La barra con los dos pulgares (D-107, Q180): las teclas compartidas se miden
//! con todas en un pulgar y con todas en el otro, y lo que se da es la media de
//! los sucesos y de sus denominadores. Es escribir la mitad del texto con cada
//! uno. Nada fuera de aquí sabe que una tecla se comparte.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::effort::Profile;
use crate::figures::significant;
use crate::keyboard::{Finger, Keyboard};

use super::amount::Amount;
use super::effort::{self, Effort};
use super::measure::{measure, Far, Tables};
use super::reach::{Length, Reached, Weighted};
use super::routes::Router;
use super::{Analysis, Options};

/// Las teclas que comparten los pulgares: las marcadas que tienen dedo de
/// pulgar.
pub(super) fn shared(keyboard: &Keyboard, router: &Router) -> Vec<usize> {
    let fingers = router.fingers();
    let keys = keyboard.keys().iter().enumerate();
    keys.filter(|(at, key)| key.shared_thumb && fingers[*at].is_some_and(Finger::is_thumb))
        .map(|(at, _)| at)
        .collect()
}

/// Se escribe algo con alguno de los dos pulgares: el asignado no importa.
pub(super) fn types_something(keyboard: &Keyboard, options: &Options, shared: &[usize]) -> bool {
    [Finger::Lt, Finger::Rt].into_iter().any(|thumb| {
        let router = Router::new(keyboard, options);
        router.with_thumb(shared, thumb).types_something()
    })
}

/// Cómo se han usado los dos escenarios.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Split {
    /// La mitad del texto con cada pulgar.
    Halves,
    /// Solo vale el izquierdo: el derecho escribe menos.
    Left,
    /// Solo vale el derecho.
    Right,
}

/// Lo mismo con todas las teclas compartidas en cada pulgar.
#[derive(Debug, Clone)]
pub struct ByThumb {
    left: Analysis,
    right: Analysis,
    split: Split,
}

impl ByThumb {
    /// Con todas en el izquierdo.
    pub fn left(&self) -> &Analysis {
        &self.left
    }

    /// Con todas en el derecho.
    pub fn right(&self) -> &Analysis {
        &self.right
    }

    /// Si se han repartido o solo vale uno.
    pub fn split(&self) -> Split {
        self.split
    }
}

/// Mide los dos escenarios y da lo que corresponde.
pub(super) fn measured(
    keyboard: &Keyboard,
    router: Router,
    tables: &Tables,
    options: &Options,
    shared: &[usize],
) -> Analysis {
    let left = router.with_thumb(shared, Finger::Lt);
    let left = measure(keyboard, &left, tables, options);
    let right = Router::new(keyboard, options).with_thumb(shared, Finger::Rt);
    let right = measure(keyboard, &right, tables, options);
    // Sin pulsaciones en ninguna compartida, los dos son el mismo.
    let pressed = |at: &&usize| !left.presses[**at].is_zero() || !right.presses[**at].is_zero();
    let Some(&first) = shared.iter().find(pressed) else {
        return left;
    };
    let (mut left, mut right) = (left, right);
    let split = split(&left, &right, keyboard.finger(&keyboard.keys()[first].id));
    let mut found = match split {
        Split::Halves => mean(&left, &right),
        Split::Left => {
            right.comparable = false;
            left.clone()
        }
        Split::Right => {
            left.comparable = false;
            right.clone()
        }
    };
    found.by_thumb = Some(Box::new(ByThumb { left, right, split }));
    found
}

/// El esfuerzo de un análisis y de sus dos escenarios.
pub(super) fn exert(keyboard: &Keyboard, found: &mut Analysis, profile: &Profile) {
    if let Some(by_thumb) = found.by_thumb.as_deref_mut() {
        for side in [&mut by_thumb.left, &mut by_thumb.right] {
            side.effort = effort::of(keyboard, side, profile);
        }
    }
    found.effort = weighed(keyboard, found, profile);
}

/// El esfuerzo que corresponde a un análisis: con reparto, la media de los dos
/// escenarios.
pub(super) fn weighed(keyboard: &Keyboard, found: &Analysis, profile: &Profile) -> Option<Effort> {
    let of = |found| effort::of(keyboard, found, profile);
    match found.by_thumb() {
        Some(by_thumb) if by_thumb.split == Split::Halves => {
            Some(of(&by_thumb.left)?.mean(&of(&by_thumb.right)?))
        }
        // Sin reparto es el análisis del lado que vale.
        _ => of(found),
    }
}

/// Se reparte si los dos escriben lo mismo. Si no, vale el que escribe más
/// grafemas y, en un empate, el asignado a la primera tecla compartida que se
/// pulsa.
fn split(left: &Analysis, right: &Analysis, assigned: Option<Finger>) -> Split {
    if left.missing == right.missing {
        return Split::Halves;
    }
    // Las tasas de una mezcla se comparan por las cifras que valen.
    let written = |found: &Analysis| significant(found.graphemes.value());
    match written(left).total_cmp(&written(right)) {
        Ordering::Greater => Split::Left,
        Ordering::Less => Split::Right,
        Ordering::Equal if assigned == Some(Finger::Rt) => Split::Right,
        Ordering::Equal => Split::Left,
    }
}

/// La media de dos análisis del mismo texto que escriben lo mismo. Las rutas
/// que se enseñan son las del primero.
fn mean(left: &Analysis, right: &Analysis) -> Analysis {
    let mut found = left.clone();
    let one = |own: &mut Amount, other: &Amount| *own = own.mean(*other);
    let zero = found.activations.zero();

    for (own, other) in [
        (&mut found.graphemes, right.graphemes),
        (&mut found.activations, right.activations),
        (&mut found.fallbacks, right.fallbacks),
    ] {
        one(own, &other);
    }
    found
        .loads
        .iter_mut()
        .zip(&right.loads)
        .for_each(|(a, b)| one(a, b));
    found
        .presses
        .iter_mut()
        .zip(&right.presses)
        .for_each(|(a, b)| one(a, b));
    let none = vec![zero; found.presses.len()];
    let spots: BTreeSet<_> = left.by_spot.keys().chain(right.by_spot.keys()).collect();
    for spot in spots {
        let there = found
            .by_spot
            .entry(spot.clone())
            .or_insert_with(|| none.clone());
        let other = right.by_spot.get(spot).unwrap_or(&none);
        there.iter_mut().zip(other).for_each(|(a, b)| one(a, b));
    }

    found.counted = left.counted && right.counted;
    found.two = left.two && right.two;
    found.three = left.three && right.three;
    for (distance, own) in &mut found.far {
        let other = right.far.get(distance).copied().flatten();
        *own = own.zip(other).map(|(own, other)| Far {
            same: own.same.mean(other.same),
            other: own.other.mean(other.other),
            windows: own.windows.mean(other.windows),
        });
    }

    let (windows, other) = (&mut found.windows, &right.windows);
    let totals = [&mut windows.two, &mut windows.three].into_iter();
    let totals = totals.chain(&mut windows.hands).chain(&mut windows.events);
    let others = [&other.two, &other.three].into_iter();
    let others = others.chain(&other.hands).chain(&other.events);
    totals.zip(others).for_each(|(a, b)| one(a, b));
    mean_of_pairs(&mut windows.pairs, &other.pairs, zero);

    mean_of_reached(&mut found.reached, &right.reached, zero);
    found
}

/// La de unas veces por pareja: la que falta en un lado cuenta cero.
fn mean_of_pairs(own: &mut Weighted, other: &Weighted, zero: Amount) {
    for keys in other.keys() {
        own.entry(*keys).or_insert(zero);
    }
    for (keys, times) in own {
        *times = times.mean(other.get(keys).copied().unwrap_or(zero));
    }
}

/// La de lo que se mide desde los reposos.
fn mean_of_reached(own: &mut Reached, other: &Reached, zero: Amount) {
    // Faltan los que falten en cualquiera de los dos.
    let lacking =
        |finger: &Finger| own.unrested.contains(finger) || other.unrested.contains(finger);
    own.unrested = Finger::ALL.into_iter().filter(lacking).collect();

    let length = |own: &mut Length, other: Length| {
        own.u = (own.u + other.u) / 2.0;
        own.per = own.per.mean(other.per);
    };
    length(&mut own.travel.total, other.travel.total);
    length(&mut own.travel.without_thumbs, other.travel.without_thumbs);
    let fingers = own.travel.fingers.iter_mut().zip(other.travel.fingers);
    fingers.for_each(|(a, b)| length(a, b));
    length(&mut own.reach, other.reach);

    let (rows, others) = (&mut own.rows, other.rows);
    for (row, other) in [
        (&mut rows.two_up, others.two_up),
        (&mut rows.one_up, others.one_up),
        (&mut rows.home, others.home),
        (&mut rows.one_down, others.one_down),
        (&mut rows.two_down, others.two_down),
        (&mut rows.thumbs, others.thumbs),
    ] {
        row.part = row.part.mean(other.part);
        row.whole = row.whole.mean(other.whole);
    }

    for (metric, events) in &mut own.events {
        *events = events.mean(other.events[metric]);
    }
    for (metric, pairs) in &mut own.weighted {
        mean_of_pairs(pairs, &other.weighted[metric], zero);
    }
}
