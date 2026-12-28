//! De dónde salen las frecuencias: conteos enteros o las tasas de una mezcla.

use std::num::NonZeroUsize;

use crate::composite::{Composite, FamilyRates};
use crate::statistics::{Counts, Family, FamilyCounts, Pattern};

use super::amount::Amount;

/// La mayor separación de skipgrams que se busca: [`Counts`] no dice cuáles
/// trae.
const FARTHEST_SKIP: usize = 1000;

/// Las frecuencias de un texto. No copia los conteos; las tasas de una mezcla se
/// calculan familia por familia.
#[derive(Debug, Clone, Copy)]
pub struct Frequencies<'a>(Origin<'a>);

#[derive(Debug, Clone, Copy)]
enum Origin<'a> {
    Counts(&'a Counts),
    Mix(&'a Composite),
}

impl<'a> Frequencies<'a> {
    /// Las de unos conteos enteros exactos.
    pub fn from_counts(counts: &'a Counts) -> Self {
        Self(Origin::Counts(counts))
    }

    /// Las de un compuesto: los conteos de una suma directa o las tasas por
    /// grafema de una mezcla.
    pub fn from_composite(composite: &'a Composite) -> Self {
        match composite.counts() {
            Some(counts) => Self::from_counts(counts),
            None => Self(Origin::Mix(composite)),
        }
    }

    /// Cero de la clase de sus cantidades.
    pub(super) fn zero(&self) -> Amount {
        match self.0 {
            Origin::Counts(_) => Amount::Count(0),
            Origin::Mix(_) => Amount::Rate(0.0),
        }
    }

    /// Todos los grafemas contados: en una mezcla, 1.
    pub(super) fn graphemes(&self) -> Amount {
        match self.0 {
            Origin::Counts(counts) => Amount::Count(counts.graphemes().into()),
            Origin::Mix(_) => Amount::Rate(1.0),
        }
    }

    /// Una familia, si está.
    pub(super) fn table(&self, family: Family) -> Option<Table<'a>> {
        match self.0 {
            Origin::Counts(counts) => counts.family(family).map(Table::Counted),
            Origin::Mix(composite) => composite.family(family).ok().map(Table::Mixed),
        }
    }

    /// Las separaciones de 2 o más cuyos skipgrams trae.
    pub(super) fn far_skips(&self) -> impl Iterator<Item = (usize, Table<'a>)> + '_ {
        (2..=FARTHEST_SKIP).filter_map(|distance| {
            let family = Family::Skipgrams(NonZeroUsize::new(distance)?);
            Some((distance, self.table(family)?))
        })
    }
}

/// Una familia: sus patrones, en orden, y sus ventanas.
pub(super) enum Table<'a> {
    Counted(&'a FamilyCounts),
    Mixed(FamilyRates),
}

impl Table<'_> {
    pub fn windows(&self) -> Amount {
        match self {
            Self::Counted(family) => Amount::Count(family.windows().into()),
            Self::Mixed(family) => Amount::Rate(family.windows_per_grapheme),
        }
    }

    pub fn rows(&self) -> Box<dyn Iterator<Item = (&Pattern, Amount)> + '_> {
        match self {
            Self::Counted(family) => {
                let rows = family.patterns().iter();
                Box::new(rows.map(|(pattern, count)| (pattern, Amount::Count((*count).into()))))
            }
            Self::Mixed(family) => {
                let rows = family.patterns.iter();
                Box::new(rows.map(|(pattern, r)| (pattern, Amount::Rate(r.per_grapheme))))
            }
        }
    }
}
