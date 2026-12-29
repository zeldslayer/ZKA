//! Las filas de una familia guardadas aparte, y qué posiciones pide una
//! consulta: quien las enseña por tramos guarda números, no textos.

use std::cmp::Ordering;

use crate::presentation::number::Value;
use crate::statistics::Pattern;

use super::compare::{by_size, shares};
use super::query::Query;
use super::source::{Distribution, Raw};

/// Las filas de una familia, ordenadas por patrón. Una posición es `None` para
/// un patrón que no está: vale lo que la familia dé a lo no observado.
pub struct Listing {
    figures: Distribution<'static>,
    rows: Vec<(Pattern, Raw)>,
}

impl Listing {
    pub(super) fn new(figures: Distribution<'static>, rows: Vec<(Pattern, Raw)>) -> Self {
        Self { figures, rows }
    }

    /// Lo que convierte una fila en cifras; no lleva patrones.
    pub fn figures(&self) -> &Distribution<'static> {
        &self.figures
    }

    /// Cuántos patrones distintos se observaron.
    pub fn distinct(&self) -> usize {
        self.rows.len()
    }

    /// El patrón de una posición.
    pub fn pattern(&self, at: u32) -> &Pattern {
        &self.rows[at as usize].0
    }

    /// El valor de una posición; `None` donde no hay ventanas.
    pub fn raw(&self, at: Option<u32>) -> Option<Raw> {
        at.map(|at| self.rows[at as usize].1).or(self.figures.zero)
    }

    fn find(&self, pattern: &Pattern) -> Option<u32> {
        let found = self.rows.binary_search_by(|row| row.0.cmp(pattern));
        found.ok().map(|at| at as u32)
    }
}

/// Por qué columna se ordena una comparación, salvo que sea por patrón.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// El tamaño de B−A, como la consola.
    Difference,
    /// El porcentaje en A.
    A,
    /// El porcentaje en B.
    B,
}

/// Las filas de una comparación.
pub struct Selected {
    /// La posición de cada patrón en A y en B.
    pub rows: Vec<[Option<u32>; 2]>,
    /// Alguna diferencia no es exacta.
    pub approximate: bool,
}

impl Query {
    /// Las posiciones de los patrones que cumplen los filtros, en el orden de
    /// [`Query::rows`].
    pub fn select(&self, listing: &Listing) -> Vec<Option<u32>> {
        if let Some(wanted) = &self.pattern {
            let at = listing.find(wanted);
            let there = listing.raw(at).is_some() && self.accepts(wanted);
            return there.then_some(at).into_iter().collect();
        }
        // Las posiciones van en el orden de los patrones, que es el desempate.
        let mut found: Vec<(Raw, u32)> = (0u32..)
            .zip(&listing.rows)
            .filter(|(_, (pattern, _))| self.accepts(pattern))
            .map(|(at, (_, raw))| (*raw, at))
            .collect();
        if !self.by_pattern {
            found.sort_unstable_by(|one, other| {
                let order = match self.ascending {
                    true => one.0.order(&other.0),
                    false => other.0.order(&one.0),
                };
                order.then_with(|| one.1.cmp(&other.1))
            });
        }
        found.into_iter().map(|(_, at)| Some(at)).collect()
    }

    /// Las de la unión de dos listas, en el orden de [`Query::compared`] o por
    /// el porcentaje de un lado; sin ese dato van al final en los dos sentidos.
    pub fn select_compared(&self, a: &Listing, b: &Listing, by: By) -> Selected {
        let union = match &self.pattern {
            Some(wanted) => {
                let some = a.figures.zero.is_some() || b.figures.zero.is_some();
                let row = [a.find(wanted), b.find(wanted)];
                (some && self.accepts(wanted))
                    .then_some(row)
                    .into_iter()
                    .collect()
            }
            None => union(self, a, b),
        };
        let mut approximate = false;
        let mut found: Vec<(Option<Key>, u32)> = (0u32..)
            .zip(&union)
            .map(|(place, &[one, other])| {
                let row = [a.raw(one), b.raw(other)];
                let difference = shares(&a.figures, &b.figures, &row).difference;
                approximate |= difference.is_some_and(|it| it.approximate);
                let key = match by {
                    By::Difference => difference.map(|it| Key::Size(it.size)),
                    By::A => side(row[0]),
                    By::B => side(row[1]),
                };
                (key, place)
            })
            .collect();
        // La unión va en el orden de los patrones, que es el desempate.
        if !self.by_pattern {
            found.sort_unstable_by(|one, other| {
                let order = match (&one.0, &other.0) {
                    (Some(one), Some(other)) if self.ascending => one.order(other),
                    (Some(one), Some(other)) => other.order(one),
                    (one, other) => one.is_none().cmp(&other.is_none()),
                };
                order.then_with(|| one.1.cmp(&other.1))
            });
        }
        Selected {
            rows: found
                .into_iter()
                .map(|(_, place)| union[place as usize])
                .collect(),
            approximate,
        }
    }
}

enum Key {
    Size(Value),
    Share(Raw),
}

impl Key {
    fn order(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Size(one), Self::Size(other)) => by_size(one, other),
            (Self::Share(one), Self::Share(other)) => one.order(other),
            _ => Ordering::Equal,
        }
    }
}

/// Lo desconocido no se ordena: va con lo que falta.
fn side(raw: Option<Raw>) -> Option<Key> {
    raw.filter(|raw| !matches!(raw, Raw::Unknown))
        .map(Key::Share)
}

/// Las dos listas van por patrón: se recorren a la vez.
fn union(query: &Query, a: &Listing, b: &Listing) -> Vec<[Option<u32>; 2]> {
    let (mut one, mut other) = (0, 0);
    let mut rows = Vec::new();
    while one < a.rows.len() || other < b.rows.len() {
        let order = match (a.rows.get(one), b.rows.get(other)) {
            (Some(first), Some(second)) => first.0.cmp(&second.0),
            (Some(_), None) => Ordering::Less,
            _ => Ordering::Greater,
        };
        let (pattern, row) = match order {
            Ordering::Less => (&a.rows[one].0, [Some(one as u32), None]),
            Ordering::Greater => (&b.rows[other].0, [None, Some(other as u32)]),
            Ordering::Equal => (&a.rows[one].0, [Some(one as u32), Some(other as u32)]),
        };
        one += usize::from(order != Ordering::Greater);
        other += usize::from(order != Ordering::Less);
        if query.accepts(pattern) {
            rows.push(row);
        }
    }
    rows
}
