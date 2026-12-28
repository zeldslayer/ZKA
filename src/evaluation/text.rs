//! Lo que se dice del texto, con cualquier teclado: las mayúsculas seguidas y
//! un grafema que empiece demasiadas líneas.

use crate::statistics::Pattern;

use super::amount::{Amount, Fraction};
use super::measure::Tables;

/// Las mayúsculas del texto; `None` en lo que no se puede saber.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capitals {
    /// Todas.
    pub total: Option<Amount>,
    /// Las que van en rachas de dos o más.
    pub in_runs: Option<Amount>,
    /// Cuántas rachas son.
    pub runs: Option<Amount>,
}

/// Con qué empiezan las líneas (Q97).
#[derive(Debug, Clone, PartialEq)]
pub enum Starts {
    /// Faltan los pares, o es una mezcla, que no tiene conteos.
    Unavailable,
    /// El texto no tiene saltos de línea.
    NoLineBreaks,
    /// Menos de cien líneas, sin contar las vacías: no se mira.
    Few,
    /// Ningún grafema empieza el 40 % o más.
    Spread,
    /// Un grafema empieza el 40 % o más.
    Dominant {
        /// El grafema.
        grapheme: String,
        /// Las líneas que empieza, sobre las que se miran.
        part: Fraction,
    },
}

/// Las líneas a partir de las que se mira, y la parte que ha de reunir un
/// grafema, en quintos. El umbral es provisional.
const ENOUGH: u128 = 100;
const FIFTHS: u128 = 2;

/// Es un carácter cuya minúscula es otro, uno solo; y esa minúscula.
pub(super) fn lower_of_capital(grapheme: &str) -> Option<String> {
    let only = |mut chars: std::str::Chars| chars.next().filter(|_| chars.next().is_none());
    let upper = only(grapheme.chars())?;
    let mut lower = upper.to_lowercase();
    let lower = lower.next().filter(|_| lower.len() == 0)?;
    (lower != upper).then(|| lower.to_string())
}

pub(super) fn capitals(tables: &Tables) -> Capitals {
    let capital = |grapheme: &String| lower_of_capital(grapheme).is_some();
    // Las apariciones de los patrones que son todo mayúsculas.
    let all = |table: &Option<super::frequencies::Table>| {
        let table = table.as_ref()?;
        let mut found = tables.zero;
        let mut any = false;
        for (pattern, count) in table.rows() {
            if pattern.iter().all(capital) {
                found.add(count);
                any = true;
            }
        }
        Some((found, any))
    };
    let total = all(&tables.one).map(|(total, _)| total);
    // Una racha de k letras tiene k-1 parejas y k-2 tríos.
    let runs = total.and_then(|_| match all(&tables.two)? {
        (_, false) => Some((tables.zero, tables.zero)),
        (pairs, true) => {
            let (triples, _) = all(&tables.three)?;
            let mut in_runs = pairs.times(2);
            in_runs.subtract(triples);
            let mut runs = pairs;
            runs.subtract(triples);
            Some((in_runs, runs))
        }
    });
    Capitals {
        total,
        in_runs: runs.map(|found| found.0),
        runs: runs.map(|found| found.1),
    }
}

pub(super) fn starts(tables: &Tables) -> Starts {
    const BREAK: &str = "\n";
    let breaks = |table: &super::frequencies::Table| table.rows().any(|(p, _)| p[0] == BREAK);
    if tables.one.as_ref().is_some_and(|one| !breaks(one)) {
        return Starts::NoLineBreaks;
    }
    let Some(two) = &tables.two else {
        return Starts::Unavailable;
    };
    if tables.zero.count().is_none() {
        return Starts::Unavailable;
    }
    let mut total = 0;
    let mut most: Option<(&String, u128)> = None;
    // Una línea vacía no es un inicio: dos saltos seguidos no cuentan.
    let line_start = |pattern: &Pattern| pattern[0] == BREAK && pattern[1] != BREAK;
    for (pattern, count) in two.rows().filter(|(pattern, _)| line_start(pattern)) {
        let count = count.count().unwrap_or_default();
        total += count;
        if most.is_none_or(|(_, kept)| count > kept) {
            most = Some((&pattern[1], count));
        }
    }
    match most {
        _ if total < ENOUGH => Starts::Few,
        Some((grapheme, count)) if count * 5 >= total * FIFTHS => Starts::Dominant {
            grapheme: grapheme.clone(),
            part: Fraction::new(Amount::Count(count), Amount::Count(total)),
        },
        _ => Starts::Spread,
    }
}
