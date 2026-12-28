//! `stats`: patrones de un objetivo.

use std::io::{BufWriter, Write};

use zka_core::statistics::Pattern;

use crate::args::Args;
use crate::fail::Failure;
use crate::project::Project;
use crate::query::Query;
use crate::source::{Distribution, Raw, Source, Stat};
use crate::table;
use crate::text::{self, Lang};

pub fn show(project: &Project, target: &str, args: &Args, lang: Lang) -> Result<(), Failure> {
    let query = Query::read(args, "share", lang)?;
    let source = Source::load(project, target)?;
    let distribution = source.distribution(query.family, lang)?;
    let rows = matching(&query, &distribution);
    let shown = query.page(&rows);
    let family = text::family(query.family);
    // Con millones de filas, una escritura por línea sería lenta.
    let mut out = BufWriter::new(std::io::stdout().lock());
    if query.plain {
        let header = [
            "family",
            "pattern",
            "count",
            "windows",
            "share_percent",
            "per_100_graphemes",
        ];
        let windows = number(distribution.windows, "");
        let header = header.map(str::to_owned).to_vec();
        let lines = shown.iter().map(|&(pattern, raw)| {
            let stat = distribution.stat(raw);
            vec![
                family.clone(),
                table::plain(pattern),
                number(stat.count, ""),
                windows.clone(),
                query.format.percent(stat.share),
                query.format.percent(stat.per_grapheme),
            ]
        });
        table::tabbed(&mut out, std::iter::once(header).chain(lines))?;
        return Ok(());
    }
    let windows = number(distribution.windows, "—");
    let (distinct, shown_rows, matched) = (distribution.len(), shown.len(), rows.len());
    let label = &source.label;
    let title = lang.pick(
        format!(
            "{label} · {family} · ventanas {windows} · patrones distintos {distinct} · \
             mostrados {shown_rows} de {matched}"
        ),
        format!(
            "{label} · {family} · windows {windows} · distinct patterns {distinct} · \
             shown {shown_rows} of {matched}"
        ),
    );
    writeln!(out, "{title}")?;
    let header = lang.pick(
        ["patrón", "conteo", "%", "por 100 grafemas"],
        ["pattern", "count", "%", "per 100 graphemes"],
    );
    let header = header.map(str::to_owned).to_vec();
    let lines = shown
        .iter()
        .map(|&(pattern, raw)| human(pattern, &distribution.stat(raw), &query));
    table::aligned(&mut out, std::iter::once(header).chain(lines))?;
    Ok(())
}

/// Los patrones que cumplen los filtros, en orden.
fn matching<'a>(query: &'a Query, distribution: &'a Distribution) -> Vec<(&'a Pattern, Raw)> {
    let mut rows: Vec<(&Pattern, Raw)> = Vec::new();
    match &query.pattern {
        // Uno solo, observado o no; sin ventanas, ninguno.
        Some(wanted) => {
            let found = distribution.get(wanted).or(distribution.zero);
            rows.extend(found.map(|raw| (wanted, raw)));
        }
        None => {
            rows.reserve(distribution.len());
            rows.extend(distribution.iter());
        }
    }
    rows.retain(|(pattern, _)| query.accepts(pattern));
    query.sort(&mut rows, Raw::order);
    rows
}

fn number(value: Option<u64>, unknown: &str) -> String {
    value.map_or_else(|| unknown.to_owned(), |value| value.to_string())
}

fn human(pattern: &Pattern, stat: &Stat, query: &Query) -> Vec<String> {
    let format = query.format;
    vec![
        table::readable(pattern, query.family),
        number(stat.count, "—"),
        format.percent(stat.share),
        format.percent(stat.per_grapheme),
    ]
}
