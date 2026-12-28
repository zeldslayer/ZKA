//! `stats compare`: los porcentajes de dos objetivos y su diferencia B−A.

use std::cmp::Ordering;
use std::io::{BufWriter, Write};

use zka_core::statistics::Pattern;

use crate::args::Args;
use crate::fail::Failure;
use crate::note;
use crate::number::{Format, Value};
use crate::project::Project;
use crate::query::Query;
use crate::source::{Distribution, Raw, Source};
use crate::table;
use crate::text::{self, Lang};

/// B−A: cuánto y hacia dónde.
#[derive(Debug, Clone, Copy)]
struct Difference {
    size: Value,
    negative: bool,
}

/// Un patrón en A y en B; `None` donde no hay ventanas.
type Row = [Option<Raw>; 2];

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
    let mut out = BufWriter::new(std::io::stdout().lock());
    let cells = |row: &Row, unknown| cells_of(shares(&first, &second, row), query.format, unknown);
    let external = |source: &Source| {
        let found = source.external_note(query.family, query.format, lang)?;
        Some(format!("{}: {found}", source.label))
    };
    let external: Vec<String> = [&a, &b].into_iter().filter_map(external).collect();
    if query.plain {
        for found in &external {
            note(found);
        }
        let header = [
            "family",
            "pattern",
            "share_percent_a",
            "share_percent_b",
            "difference_points",
        ];
        let header = header.map(str::to_owned).to_vec();
        let lines = shown.iter().map(|(pattern, row)| {
            let mut line = vec![family.clone(), table::plain(pattern)];
            line.extend(cells(row, ""));
            line
        });
        return Ok(table::tabbed(
            &mut out,
            std::iter::once(header).chain(lines),
        )?);
    }
    let (shown_rows, matched) = (shown.len(), rows.len());
    let (a, b) = (&a.label, &b.label);
    let title = lang.pick(
        format!("A: {a} · B: {b} · {family} · mostrados {shown_rows} de {matched}"),
        format!("A: {a} · B: {b} · {family} · shown {shown_rows} of {matched}"),
    );
    writeln!(out, "{title}")?;
    for found in &external {
        writeln!(out, "{found}")?;
    }
    let header = lang.pick(
        ["patrón", "% en A", "% en B", "diferencia B−A (puntos)"],
        ["pattern", "% in A", "% in B", "difference B−A (points)"],
    );
    let header = header.map(str::to_owned).to_vec();
    let lines = shown.iter().map(|(pattern, row)| {
        let mut line = vec![table::readable(pattern, query.family)];
        line.extend(cells(row, "—"));
        line
    });
    Ok(table::aligned(
        &mut out,
        std::iter::once(header).chain(lines),
    )?)
}

/// Las cuotas de una fila en A y en B y su diferencia.
fn shares(
    a: &Distribution,
    b: &Distribution,
    row: &Row,
) -> (Option<Value>, Option<Value>, Option<Difference>) {
    let [first, second] = *row;
    let (first, second) = (first.map(|r| a.stat(r)), second.map(|r| b.stat(r)));
    let counted = first.and_then(|s| s.count).is_some() && second.and_then(|s| s.count).is_some();
    let (first, second) = (first.and_then(|s| s.share), second.and_then(|s| s.share));
    let difference = first.zip(second).map(|(a, b)| difference(a, b, counted));
    (first, second, difference)
}

/// La unión de los patrones que cumplen los filtros, en orden.
fn matching<'a>(
    query: &'a Query,
    a: &'a Distribution,
    b: &'a Distribution,
) -> Vec<(&'a Pattern, Row)> {
    // Ausente donde hay ventanas es cero; sin ventanas, desconocido.
    let row = |pattern: &'a Pattern| {
        let found = |side: &Distribution| side.get(pattern).or(side.zero);
        (pattern, [found(a), found(b)])
    };
    let mut rows: Vec<(&Pattern, Row)> = match &query.pattern {
        // Sin ventanas en ninguno no hay nada que mostrar.
        Some(wanted) => (a.zero.is_some() || b.zero.is_some())
            .then(|| row(wanted))
            .into_iter()
            .collect(),
        None => {
            let only_b = b.iter().filter(|(pattern, _)| a.get(pattern).is_none());
            let all = a.iter().chain(only_b);
            all.map(|(pattern, _)| row(pattern)).collect()
        }
    };
    rows.retain(|(pattern, _)| query.accepts(pattern));
    query.sort(&mut rows, |one, other| {
        match (shares(a, b, one).2, shares(a, b, other).2) {
            (Some(one), Some(other)) => by_size(&one.size, &other.size),
            (one, other) => one.is_some().cmp(&other.is_some()),
        }
    });
    // Sin diferencia van al final en los dos sentidos; el resto no se mueve.
    if !query.by_pattern {
        rows.sort_by_key(|(_, row)| shares(a, b, row).2.is_none());
    }
    rows
}

/// Las diferencias exactas se comparan como son; las de mezcla, redondeadas a
/// 1e-14.
fn by_size(one: &Value, other: &Value) -> Ordering {
    match (*one, *other) {
        (Value::Float(one), Value::Float(other)) => {
            (one * 1e14).round().total_cmp(&(other * 1e14).round())
        }
        (Value::Exact(one, _), Value::Exact(other, _)) => one.cmp(&other),
        _ => one.approximate().total_cmp(&other.approximate()),
    }
}

/// Con conteos en los dos lados, B−A = (C_B·T_A − C_A·T_B) / (T_A·T_B), en
/// enteros: los productos de dos conteos de 64 bits caben en 128.
fn difference(a: Value, b: Value, counted: bool) -> Difference {
    match (a, b) {
        // Sobre el mismo total, como dos tablas de porcentajes, se restan.
        (Value::Exact(a, whole), Value::Exact(b, other)) if whole == other => Difference {
            size: Value::Exact(a.abs_diff(b), whole),
            negative: b < a,
        },
        (Value::Exact(a, windows_a), Value::Exact(b, windows_b)) if counted => {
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
fn cells_of(
    (a, b, difference): (Option<Value>, Option<Value>, Option<Difference>),
    format: Format,
    unknown: &str,
) -> [String; 3] {
    let percent = |value: Option<Value>| match value {
        Some(value) => format.percent(value),
        None => unknown.to_owned(),
    };
    let difference = match difference {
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
    [percent(a), percent(b), difference]
}
