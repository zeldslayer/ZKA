//! `stats compare`: los porcentajes de dos objetivos y su diferencia B−A.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::io::Write;

use zka_core::statistics::Pattern;

use crate::args::Args;
use crate::fail::Failure;
use crate::note;
use crate::number::{Format, Value};
use crate::project::Project;
use crate::query::{self, Query};
use crate::source::{Distribution, Source};
use crate::table;
use crate::text::{self, Lang};

/// B−A: cuánto y hacia dónde.
#[derive(Debug, Clone, Copy)]
struct Difference {
    size: Value,
    negative: bool,
}

#[derive(Debug, Clone, Copy)]
struct Row {
    a: Option<Value>,
    b: Option<Value>,
    difference: Option<Difference>,
}

pub fn compare(
    project: &Project,
    targets: (&str, &str),
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let query = Query::read(args, "difference", lang)?;
    let a = Source::load(project, targets.0)?;
    let b = Source::load(project, targets.1)?;
    let first = a.distribution(query.family, lang)?;
    let second = b.distribution(query.family, lang)?;
    let rows = matching(&query, &first, &second);
    let rules = a.rules().into_iter().chain(b.rules()).collect::<Vec<_>>();
    if rules.windows(2).any(|pair| pair[0] != pair[1]) {
        let warning = lang.pick(
            "aviso: las reglas de procesamiento no son las mismas",
            "warning: the processing rules are not the same",
        );
        note(warning);
    }
    let shown = query.page(&rows);
    let family = text::family(query.family);
    let mut out = std::io::stdout().lock();
    if query.plain {
        let header = [
            "family",
            "pattern",
            "share_percent_a",
            "share_percent_b",
            "difference_points",
        ];
        let mut table = vec![header.map(str::to_owned).to_vec()];
        table.extend(shown.iter().map(|(pattern, row)| {
            let mut cells = vec![family.clone(), table::plain(pattern)];
            cells.extend(cells_of(row, query.format, ""));
            cells
        }));
        return Ok(table::tabbed(&mut out, &table)?);
    }
    let (shown_rows, matched) = (shown.len(), rows.len());
    let (a, b) = (&a.label, &b.label);
    let title = lang.pick(
        format!("A: {a} · B: {b} · {family} · mostrados {shown_rows} de {matched}"),
        format!("A: {a} · B: {b} · {family} · shown {shown_rows} of {matched}"),
    );
    writeln!(out, "{title}")?;
    let header = lang.pick(
        ["patrón", "% en A", "% en B", "diferencia B−A (puntos)"],
        ["pattern", "% in A", "% in B", "difference B−A (points)"],
    );
    let mut table = vec![header.map(str::to_owned).to_vec()];
    table.extend(shown.iter().map(|(pattern, row)| {
        let mut cells = vec![table::readable(pattern, query.family)];
        cells.extend(cells_of(row, query.format, "—"));
        cells
    }));
    Ok(table::aligned(&mut out, &table)?)
}

/// La unión de los patrones que cumplen los filtros, en orden.
fn matching(query: &Query, a: &Distribution, b: &Distribution) -> Vec<(Pattern, Row)> {
    let patterns: BTreeSet<&Pattern> = match &query.pattern {
        // Sin ventanas en ninguno no hay nada que mostrar.
        Some(wanted) => (a.zero.is_some() || b.zero.is_some())
            .then_some(wanted)
            .into_iter()
            .collect(),
        None => a.patterns.keys().chain(b.patterns.keys()).collect(),
    };
    let mut rows: Vec<(Pattern, Row)> = patterns
        .into_iter()
        .filter(|pattern| query.accepts(pattern))
        .map(|pattern| {
            // Ausente donde hay ventanas es cero; sin ventanas, desconocido.
            let stat = |side: &Distribution| side.patterns.get(pattern).copied().or(side.zero);
            let (first, second) = (stat(a), stat(b));
            let exact =
                first.and_then(|s| s.count).is_some() && second.and_then(|s| s.count).is_some();
            let (first, second) = (first.map(|s| s.share), second.map(|s| s.share));
            let difference = first.zip(second).map(|(a, b)| difference(a, b, exact));
            let row = Row {
                a: first,
                b: second,
                difference,
            };
            (pattern.clone(), row)
        })
        .collect();
    query.sort(&mut rows, |one, other| {
        match (one.difference, other.difference) {
            (Some(one), Some(other)) => by_size(&one.size, &other.size),
            _ => Ordering::Equal,
        }
    });
    rows
}

/// Las diferencias exactas se comparan como son; las de mezcla, redondeadas a
/// 1e-14.
fn by_size(one: &Value, other: &Value) -> Ordering {
    match (*one, *other) {
        (Value::Float(one), Value::Float(other)) => {
            (one * 1e14).round().total_cmp(&(other * 1e14).round())
        }
        _ => query::ascending(one, other),
    }
}

/// Con conteos en los dos lados, B−A = (C_B·T_A − C_A·T_B) / (T_A·T_B), en
/// enteros: los productos de dos conteos de 64 bits caben en 128.
fn difference(a: Value, b: Value, exact: bool) -> Difference {
    match (a, b) {
        (Value::Exact(a, windows_a), Value::Exact(b, windows_b)) if exact => {
            let (a, b) = (a * windows_b, b * windows_a);
            Difference {
                size: Value::Exact(a.abs_diff(b), windows_a * windows_b),
                negative: b < a,
            }
        }
        _ => {
            let (a, b) = (a.approximate(), b.approximate());
            let mut difference = b - a;
            // Lo que no se distingue del ruido de las tasas es cero.
            if difference.abs() <= 1e-13 * a.max(b) {
                difference = 0.0;
            }
            Difference {
                size: Value::Float(difference.abs()),
                negative: difference < 0.0,
            }
        }
    }
}

/// Las tres columnas de números.
fn cells_of(row: &Row, format: Format, unknown: &str) -> [String; 3] {
    let percent = |value: Option<Value>| match value {
        Some(value) => format.percent(value),
        None => unknown.to_owned(),
    };
    let difference = match row.difference {
        None => unknown.to_owned(),
        Some(difference) => {
            let size = format.percent(difference.size);
            let sign = match difference.negative {
                _ if size == "0" => "",
                true => "-",
                false => "+",
            };
            format!("{sign}{size}")
        }
    };
    [percent(row.a), percent(row.b), difference]
}
