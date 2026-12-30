//! Bloq Mayús (Q99): las rachas de dos o más mayúsculas se escriben
//! `[Caps]`, las rutas de las minúsculas y `[Caps]`.
//!
//! Sin el texto, las rachas salen exactas de los patrones: cuántas veces cada
//! mayúscula abre, cierra o va en medio de una, y cuántas parejas tienen al
//! otro lado otra mayúscula.

use std::collections::HashMap;

use super::amount::Amount;
use super::measure::Tables;
use super::routes::Route;

/// Cómo cae una aparición respecto a sus vecinas.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    /// Fuera de una racha.
    Alone,
    /// La última de una.
    End,
    /// La primera.
    Start,
    /// Entre dos mayúsculas.
    Middle,
}

/// Las rutas de una mayúscula dentro de una racha: al final, `[minúscula][Caps]`;
/// al principio, `[Caps][minúscula]`; y en medio, la minúscula sola.
pub(super) struct InRun {
    end: Route,
    start: Route,
    middle: Route,
}

impl InRun {
    /// Las de una minúscula que Bloq Mayús convierte en esta mayúscula.
    pub fn new(lower: &Route, caps: usize) -> Self {
        // Bloq Mayús cuenta donde la tecla que escribe la mayúscula.
        let lower = lower.clone().capitalized();
        Self {
            end: lower.clone().followed_by(caps),
            start: lower.clone().preceded_by(caps),
            middle: lower,
        }
    }
}

/// Las rutas de un grafema: la suya y, si Bloq Mayús lo escribe, las de dentro
/// de una racha.
pub(super) struct Entry {
    pub lone: Option<Route>,
    pub run: Option<InRun>,
}

impl Entry {
    pub fn route(&self, place: Place) -> Option<&Route> {
        match place {
            Place::Alone => self.lone.as_ref(),
            Place::End => Some(&self.run.as_ref()?.end),
            Place::Start => Some(&self.run.as_ref()?.start),
            Place::Middle => Some(&self.run.as_ref()?.middle),
        }
    }
}

/// Las veces que una mayúscula tiene otra al lado.
#[derive(Clone, Copy)]
struct Neighbours {
    /// Tras otra.
    after: Amount,
    /// Antes de otra.
    before: Amount,
    /// Entre dos.
    between: Amount,
}

impl Neighbours {
    fn none(zero: Amount) -> Self {
        Self {
            after: zero,
            before: zero,
            between: zero,
        }
    }
}

/// Lo que las rachas cambian en las cuentas.
#[derive(Default)]
pub(super) struct Runs<'a> {
    /// Hay alguna racha.
    pub any: bool,
    /// No se puede saber: faltan los patrones para contarlas.
    pub unknown: bool,
    /// Por mayúscula, sus vecinas.
    single: HashMap<&'a str, Neighbours>,
    /// Por pareja con una sola mayúscula: las veces que otra al otro lado la
    /// deja en una racha.
    pairs: HashMap<(&'a str, &'a str), Amount>,
}

impl<'a> Runs<'a> {
    /// Cuenta las rachas de las mayúsculas que Bloq Mayús escribe.
    pub fn count(tables: &'a Tables, entries: &HashMap<&str, Entry>) -> Self {
        let in_run = |g: &str| entries.get(g).is_some_and(|entry| entry.run.is_some());
        let mut runs = Self::default();
        if !entries.values().any(|entry| entry.run.is_some()) {
            return runs;
        }
        let Some(two) = &tables.two else {
            runs.unknown = true;
            return runs;
        };
        let zero = tables.zero;
        let none = Neighbours::none(zero);
        for (pattern, count) in two.rows() {
            let (x, y) = (pattern[0].as_str(), pattern[1].as_str());
            if in_run(x) && in_run(y) {
                runs.any = true;
                runs.single.entry(x).or_insert(none).before.add(count);
                runs.single.entry(y).or_insert(none).after.add(count);
            }
        }
        if !runs.any {
            return runs;
        }
        let Some(three) = &tables.three else {
            runs.unknown = true;
            return runs;
        };
        for (pattern, count) in three.rows() {
            let [x, y, z] = [0, 1, 2].map(|at| pattern[at].as_str());
            match [x, y, z].map(in_run) {
                [true, true, true] => runs.single.entry(y).or_insert(none).between.add(count),
                [true, true, false] => runs.pairs.entry((y, z)).or_insert(zero).add(count),
                [false, true, true] => runs.pairs.entry((x, y)).or_insert(zero).add(count),
                _ => {}
            }
        }
        runs
    }

    /// Las apariciones de un grafema según cómo cae: sola, al final, al
    /// principio y en medio de una racha.
    pub fn split(&self, grapheme: &str, total: Amount) -> [(Place, Amount); 4] {
        let none = Neighbours::none(total.zero());
        let Neighbours {
            after,
            before,
            between,
        } = self.single.get(grapheme).copied().unwrap_or(none);
        let mut end = after;
        end.subtract(between);
        let mut start = before;
        start.subtract(between);
        let mut alone = total;
        alone.subtract(after);
        alone.subtract(start);
        [
            (Place::Alone, alone),
            (Place::End, end),
            (Place::Start, start),
            (Place::Middle, between),
        ]
    }

    /// Lo mismo de una pareja: cómo cae cada una y cuántas veces.
    pub fn split_pair(
        &self,
        pair: (&str, &str),
        in_run: [bool; 2],
        total: Amount,
    ) -> [((Place, Place), Amount); 2] {
        let zero = total.zero();
        // Dentro de una racha las dos se pulsan igual, abra o cierre.
        if self.any && in_run == [true, true] {
            let inside = (Place::Middle, Place::Middle);
            return [(inside, total), ((Place::Alone, Place::Alone), zero)];
        }
        let found = self.pairs.get(&pair).copied().unwrap_or(zero);
        let mut rest = total;
        rest.subtract(found);
        let how = match in_run {
            [true, false] => (Place::End, Place::Alone),
            [false, true] => (Place::Alone, Place::Start),
            _ => (Place::Alone, Place::Alone),
        };
        [(how, found), ((Place::Alone, Place::Alone), rest)]
    }
}
