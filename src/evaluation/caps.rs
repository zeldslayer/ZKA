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

/// Cómo cae una mayúscula respecto a sus vecinas. Son índices de [`Entry`].
pub(super) const ALONE: usize = 0;
const AFTER: usize = 1;
const BEFORE: usize = 2;
const BETWEEN: usize = 3;

/// Las rutas de un grafema: la suya y, si Bloq Mayús lo escribe, la que tiene
/// al final, al principio y en medio de una racha.
pub(super) struct Entry {
    pub lone: Option<Route>,
    pub run: Option<[Route; 3]>,
}

impl Entry {
    pub fn route(&self, how: usize) -> Option<&Route> {
        match how {
            ALONE => self.lone.as_ref(),
            _ => Some(&self.run.as_ref()?[how - 1]),
        }
    }

    /// Las de una minúscula que Bloq Mayús convierte en esta mayúscula.
    pub fn run_of(lower: &Route, caps: usize) -> [Route; 3] {
        [
            lower.clone().followed_by(caps),
            lower.clone().preceded_by(caps),
            lower.clone(),
        ]
    }
}

/// Lo que las rachas cambian en las cuentas.
#[derive(Default)]
pub(super) struct Runs<'a> {
    /// Hay alguna racha.
    pub any: bool,
    /// No se puede saber: faltan los patrones para contarlas.
    pub unknown: bool,
    /// Por mayúscula: tras otra, antes de otra y entre dos.
    single: HashMap<&'a str, [Amount; 3]>,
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
        for (pattern, count) in two.rows() {
            let (x, y) = (pattern[0].as_str(), pattern[1].as_str());
            if in_run(x) && in_run(y) {
                runs.any = true;
                runs.single.entry(x).or_insert([zero; 3])[1].add(count);
                runs.single.entry(y).or_insert([zero; 3])[0].add(count);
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
                [true, true, true] => runs.single.entry(y).or_insert([zero; 3])[2].add(count),
                [true, true, false] => runs.pairs.entry((y, z)).or_insert(zero).add(count),
                [false, true, true] => runs.pairs.entry((x, y)).or_insert(zero).add(count),
                _ => {}
            }
        }
        runs
    }

    /// Las apariciones de un grafema según cómo cae: sola, al final, al
    /// principio y en medio de una racha.
    pub fn split(&self, grapheme: &str, total: Amount) -> [(usize, Amount); 4] {
        let zero = total.zero();
        let [after, before, between] = self.single.get(grapheme).copied().unwrap_or([zero; 3]);
        let mut end = after;
        end.subtract(between);
        let mut start = before;
        start.subtract(between);
        let mut alone = total;
        alone.subtract(after);
        alone.subtract(start);
        [
            (ALONE, alone),
            (AFTER, end),
            (BEFORE, start),
            (BETWEEN, between),
        ]
    }

    /// Lo mismo de una pareja: cómo cae cada una y cuántas veces.
    pub fn split_pair(
        &self,
        pair: (&str, &str),
        in_run: [bool; 2],
        total: Amount,
    ) -> [((usize, usize), Amount); 2] {
        let zero = total.zero();
        // Dentro de una racha las dos se pulsan igual, abra o cierre.
        if self.any && in_run == [true, true] {
            return [((BETWEEN, BETWEEN), total), ((ALONE, ALONE), zero)];
        }
        let found = self.pairs.get(&pair).copied().unwrap_or(zero);
        let mut rest = total;
        rest.subtract(found);
        let how = match in_run {
            [true, false] => (AFTER, ALONE),
            [false, true] => (ALONE, BEFORE),
            _ => (ALONE, ALONE),
        };
        [(how, found), ((ALONE, ALONE), rest)]
    }
}
