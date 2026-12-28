//! Las ventanas físicas de dos y tres pulsaciones y lo que se mira en ellas.

use std::cmp::Ordering;

use crate::keyboard::Finger;

use super::amount::{Amount, Fraction};
use super::routes::left;

/// Lo que se busca en las ventanas de pulsaciones. Los nombres son los de
/// METRICS §3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
    /// Mismo dedo y misma tecla con ese número de pulsaciones en medio.
    SfsSame(usize),
    /// Mismo dedo y distinta tecla con ese número de pulsaciones en medio.
    SfsOther(usize),
    /// Tres de una mano hacia dentro.
    Inward3,
    /// Tres de una mano hacia fuera.
    Outward3,
    /// Los de [`Metric::Inward3`] que llevan un pulgar.
    InwardThumb3,
    /// Los de [`Metric::Outward3`] que llevan un pulgar.
    OutwardThumb3,
    /// Tres pulsaciones de una mano que cambian de sentido.
    Redirect,
    /// Los redirects que llevan un pulgar.
    RedirectThumb,
    /// Redirect sin índice ni pulgar.
    WeakRedirect,
    /// Cada pulsación, con la otra mano que la anterior.
    FullAlternation,
    /// Dos de una mano y la tercera de la otra.
    TwoThenSwitch,
    /// Una de una mano y dos de la otra.
    SwitchThenTwo,
    /// Las tres de una mano.
    OneHand,
    /// Vista comunitaria: dos seguidas de una mano hacia dentro, y la otra.
    CommunityRollIn,
    /// Lo mismo hacia fuera.
    CommunityRollOut,
    /// Vista comunitaria de [`Metric::Inward3`].
    CommunityOnehandIn,
    /// Vista comunitaria de [`Metric::Outward3`].
    CommunityOnehandOut,
    /// Vista comunitaria de [`Metric::FullAlternation`].
    CommunityAlternate,
    /// Vista comunitaria de [`Metric::Redirect`].
    CommunityRedirect,
    /// Vista comunitaria de [`Metric::WeakRedirect`].
    CommunityBadRedirect,
}

impl Metric {
    /// Dónde se guarda su cuenta: las vistas, con la métrica que repiten.
    fn counted(self) -> usize {
        match self {
            Self::Sfb => 0,
            Self::Skb => 1,
            Self::Alternation => 2,
            Self::SameHand => 3,
            Self::Inward2 => 4,
            Self::Outward2 => 5,
            Self::InwardThumb2 => 6,
            Self::OutwardThumb2 => 7,
            Self::SfsSame(_) => 8,
            Self::SfsOther(_) => 9,
            Self::Inward3 | Self::CommunityOnehandIn => 10,
            Self::Outward3 | Self::CommunityOnehandOut => 11,
            Self::InwardThumb3 => 12,
            Self::OutwardThumb3 => 13,
            Self::Redirect | Self::CommunityRedirect => 14,
            Self::RedirectThumb => 15,
            Self::WeakRedirect | Self::CommunityBadRedirect => 16,
            Self::FullAlternation | Self::CommunityAlternate => 17,
            Self::TwoThenSwitch => 18,
            Self::SwitchThenTwo => 19,
            Self::OneHand => 20,
            Self::CommunityRollIn => 21,
            Self::CommunityRollOut => 22,
        }
    }

    /// Las métricas en el orden en que se enseñan, con los SFS de esas
    /// separaciones.
    pub(super) fn listed(distances: impl IntoIterator<Item = usize>) -> Vec<Self> {
        let skips = distances
            .into_iter()
            .flat_map(|d| [Self::SfsSame(d), Self::SfsOther(d)]);
        let rest = [
            Self::Alternation,
            Self::SameHand,
            Self::Inward2,
            Self::Outward2,
            Self::InwardThumb2,
            Self::OutwardThumb2,
            Self::Inward3,
            Self::Outward3,
            Self::InwardThumb3,
            Self::OutwardThumb3,
            Self::Redirect,
            Self::RedirectThumb,
            Self::WeakRedirect,
            Self::FullAlternation,
            Self::TwoThenSwitch,
            Self::SwitchThenTwo,
            Self::OneHand,
            Self::CommunityRollIn,
            Self::CommunityRollOut,
            Self::CommunityOnehandIn,
            Self::CommunityOnehandOut,
            Self::CommunityAlternate,
            Self::CommunityRedirect,
            Self::CommunityBadRedirect,
        ];
        [Self::Sfb, Self::Skb]
            .into_iter()
            .chain(skips)
            .chain(rest)
            .collect()
    }

    /// Se busca en ventanas de tres pulsaciones.
    pub(super) fn of_three(self) -> bool {
        self.counted() >= 8
    }
}

/// Cuántas métricas se cuentan en las ventanas.
const COUNTED: usize = 23;

#[derive(Debug, Clone)]
pub(super) struct Windows {
    /// Las ventanas con pulgar no cuentan en el ritmo de las manos.
    without_thumbs: bool,
    /// Las ventanas de dos y de tres sin ningún pulgar.
    hands: [Amount; 2],
    two: Amount,
    three: Amount,
    /// Por métrica.
    events: [Amount; COUNTED],
}

impl Windows {
    pub fn new(zero: Amount, without_thumbs: bool) -> Self {
        Self {
            without_thumbs,
            hands: [zero; 2],
            two: zero,
            three: zero,
            events: [zero; COUNTED],
        }
    }

    fn found(&mut self, metric: Metric, times: Amount) {
        self.events[metric.counted()].add(times);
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
        if self.without_thumbs && (one.is_thumb() || other.is_thumb()) {
            return;
        }
        self.hands[0].add(times);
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

    pub fn three(&mut self, fingers: &[Option<Finger>], keys: [usize; 3], times: Amount) {
        self.three.add(times);
        let [Some(one), Some(middle), Some(other)] = keys.map(|key| fingers[key]) else {
            return;
        };
        if one == other {
            let same = keys[0] == keys[2];
            let sfs = if same {
                Metric::SfsSame(1)
            } else {
                Metric::SfsOther(1)
            };
            self.found(sfs, times);
        }
        let fingers = [one, middle, other];
        if self.without_thumbs && fingers.iter().any(|finger| finger.is_thumb()) {
            return;
        }
        self.hands[1].add(times);
        let hands = fingers.map(left);
        match (hands[0] == hands[1], hands[1] == hands[2]) {
            (false, false) => self.found(Metric::FullAlternation, times),
            (true, false) => {
                self.found(Metric::TwoThenSwitch, times);
                self.community(one, middle, times);
            }
            (false, true) => {
                self.found(Metric::SwitchThenTwo, times);
                self.community(middle, other, times);
            }
            (true, true) => self.one_hand(fingers, times),
        }
    }

    /// Las dos pulsaciones seguidas de una mano de un trigrama 2+1 o 1+2.
    fn community(&mut self, one: Finger, other: Finger, times: Amount) {
        match rank(one).cmp(&rank(other)) {
            Ordering::Less => self.found(Metric::CommunityRollIn, times),
            Ordering::Greater => self.found(Metric::CommunityRollOut, times),
            Ordering::Equal => {}
        }
    }

    /// Rolls y redirects: tres pulsaciones de una mano.
    fn one_hand(&mut self, fingers: [Finger; 3], times: Amount) {
        self.found(Metric::OneHand, times);
        let [one, middle, other] = fingers.map(rank);
        let turns = (one < middle && middle > other) || (one > middle && middle < other);
        let kind = if one < middle && middle < other {
            (Metric::Inward3, Metric::InwardThumb3)
        } else if one > middle && middle > other {
            (Metric::Outward3, Metric::OutwardThumb3)
        } else if turns {
            (Metric::Redirect, Metric::RedirectThumb)
        } else {
            return;
        };
        self.found(kind.0, times);
        if fingers.iter().any(|finger| finger.is_thumb()) {
            self.found(kind.1, times);
        } else if turns && fingers.iter().all(|finger| rank(*finger) < INDEX) {
            self.found(Metric::WeakRedirect, times);
        }
    }

    pub fn fraction(&self, metric: Metric) -> Option<Fraction> {
        let whole = match metric {
            Metric::Sfb | Metric::Skb => self.two,
            Metric::SfsSame(_) | Metric::SfsOther(_) => self.three,
            _ => self.hands[usize::from(metric.of_three())],
        };
        // Los skipgrams a más distancia no se miran en estas ventanas.
        if let Metric::SfsSame(d) | Metric::SfsOther(d) = metric {
            if d != 1 {
                return None;
            }
        }
        Some(Fraction::new(self.events[metric.counted()], whole))
    }
}

/// El rango del índice.
const INDEX: usize = 3;

/// Meñique 0, anular 1, corazón 2, índice 3 y pulgar 4.
fn rank(finger: Finger) -> usize {
    let at = finger as usize;
    at.min(9 - at)
}
