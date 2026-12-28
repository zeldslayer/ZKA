//! Las ventanas físicas de dos y tres pulsaciones y lo que se mira en ellas.

use std::cmp::Ordering;

use crate::keyboard::Finger;

use super::amount::{Amount, Fraction};
use super::routes::left;

/// Lo que se busca en las ventanas de pulsaciones. Los nombres son los de
/// METRICS §3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Metric {
    /// Mismo dedo, distinta tecla.
    Sfb,
    /// Misma tecla.
    Skb,
    /// Cambio de mano.
    Alternation,
    /// Misma mano.
    SameHand,
    /// Misma mano, hacia el índice o el pulgar; dos pulsaciones.
    Inward2,
    /// Misma mano, hacia el meñique; dos pulsaciones.
    Outward2,
    /// Los de [`Metric::Inward2`] que llevan un pulgar.
    InwardThumb2,
    /// Los de [`Metric::Outward2`] que llevan un pulgar.
    OutwardThumb2,
    /// Tres pulsaciones de una mano que cambian de sentido.
    Redirect,
}

/// Cuántas métricas se cuentan en las ventanas.
const COUNTED: usize = 9;

#[derive(Debug, Clone)]
pub(super) struct Windows {
    zero: Amount,
    two: Amount,
    three: Amount,
    /// Por métrica.
    events: [Amount; COUNTED],
}

impl Windows {
    pub fn new(zero: Amount) -> Self {
        Self {
            zero,
            two: zero,
            three: zero,
            events: [zero; COUNTED],
        }
    }

    fn found(&mut self, metric: Metric, times: Amount) {
        self.events[metric as usize].add(times);
    }

    pub fn two(&mut self, fingers: &[Option<Finger>], keys: [usize; 2], times: Amount) {
        self.two.add(times);
        let [Some(one), Some(other)] = keys.map(|key| fingers[key]) else {
            return;
        };
        if keys[0] == keys[1] {
            self.found(Metric::Skb, times);
        } else if one == other {
            self.found(Metric::Sfb, times);
        }
        if left(one) != left(other) {
            self.found(Metric::Alternation, times);
            return;
        }
        self.found(Metric::SameHand, times);
        let thumb = one.is_thumb() || other.is_thumb();
        let roll = match rank(one).cmp(&rank(other)) {
            Ordering::Less => Some((Metric::Inward2, Metric::InwardThumb2)),
            Ordering::Greater => Some((Metric::Outward2, Metric::OutwardThumb2)),
            Ordering::Equal => None,
        };
        if let Some((any, with_thumb)) = roll {
            self.found(any, times);
            if thumb {
                self.found(with_thumb, times);
            }
        }
    }

    pub fn three(&mut self, _fingers: &[Option<Finger>], _keys: [usize; 3], times: Amount) {
        self.three.add(times);
    }

    pub fn fraction(&self, metric: Metric) -> Option<Fraction> {
        let whole = match metric {
            Metric::Redirect => self.three,
            _ => self.two,
        };
        let part = self.events.get(metric as usize).copied();
        Some(Fraction::new(part.unwrap_or(self.zero), whole))
    }
}

/// Meñique 0, anular 1, corazón 2, índice 3 y pulgar 4.
fn rank(finger: Finger) -> usize {
    let at = finger as usize;
    at.min(9 - at)
}
