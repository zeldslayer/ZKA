//! Las ventanas físicas de dos y tres pulsaciones y lo que se mira en ellas.

use crate::keyboard::Finger;

use super::amount::{Amount, Fraction};

/// Lo que se busca en las ventanas de pulsaciones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Metric {
    /// Cambio de mano.
    Alternation,
    /// Tres pulsaciones de una mano que cambian de sentido.
    Redirect,
}

#[derive(Debug, Clone)]
pub(super) struct Windows {
    two: Amount,
    three: Amount,
    alternation: Amount,
    redirect: Amount,
}

impl Windows {
    pub fn new(zero: Amount) -> Self {
        Self {
            two: zero,
            three: zero,
            alternation: zero,
            redirect: zero,
        }
    }

    pub fn two(&mut self, fingers: &[Option<Finger>], keys: [usize; 2], times: Amount) {
        let [one, other] = keys.map(|key| fingers[key].map(left));
        self.two.add(times);
        if one != other {
            self.alternation.add(times);
        }
    }

    pub fn three(&mut self, _fingers: &[Option<Finger>], _keys: [usize; 3], times: Amount) {
        self.three.add(times);
    }

    pub fn fraction(&self, metric: Metric) -> Option<Fraction> {
        let (part, whole) = match metric {
            Metric::Alternation => (self.alternation, self.two),
            Metric::Redirect => (self.redirect, self.three),
        };
        Some(Fraction::new(part, whole))
    }
}

fn left(finger: Finger) -> bool {
    (finger as usize) < 5
}
