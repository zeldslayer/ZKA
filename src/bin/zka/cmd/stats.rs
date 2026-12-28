//! `stats`: patrones de un objetivo.

use std::io::Write;

use zka_core::statistics::Pattern;

use crate::args::Args;
use crate::fail::Failure;
use crate::number::Format;
use crate::project::Project;
use crate::query::{self, Query};
use crate::source::{Distribution, Source, Stat};
use crate::table;
use crate::text::{self, Lang};

pub fn show(project: &Project, target: &str, args: &Args, lang: Lang) -> Result<(), Failure> {
    let query = Query::read(args, "share", lang)?;
    let source = Source::load(project, target)?;
    let distribution = source.distribution(query.family, lang)?;
    let rows = matching(&query, &distribution);
    let shown = query.page(&rows);
    let family = text::family(query.family);
    let mut out = std::io::stdout().lock();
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
        let mut table = vec![header.map(str::to_owned).to_vec()];
        table.extend(shown.iter().map(|(pattern, stat)| {
            vec![
                family.clone(),
                plain(pattern),
                number(stat.count, ""),
                windows.clone(),
                query.format.percent(stat.share),
                query.format.percent(stat.per_grapheme),
            ]
        }));
        table::tabbed(&mut out, &table)?;
        return Ok(());
    }
    let windows = number(distribution.windows, "—");
    let (distinct, shown_rows, matched) = (distribution.patterns.len(), shown.len(), rows.len());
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
    let mut table = vec![header.map(str::to_owned).to_vec()];
    table.extend(
        shown
            .iter()
            .map(|(pattern, stat)| human(pattern, stat, query.format)),
    );
    table::aligned(&mut out, &table)?;
    Ok(())
}

/// Los patrones que cumplen los filtros, en orden.
fn matching(query: &Query, distribution: &Distribution) -> Vec<(Pattern, Stat)> {
    let mut rows: Vec<(Pattern, Stat)> = match &query.pattern {
        // Uno solo, observado o no; sin ventanas, ninguno.
        Some(wanted) => {
            let found = distribution.patterns.get(wanted).copied();
            let found = found.or(distribution.zero);
            found
                .map(|stat| (wanted.clone(), stat))
                .into_iter()
                .collect()
        }
        None => {
            let patterns = distribution.patterns.iter();
            patterns.map(|(p, stat)| (p.clone(), *stat)).collect()
        }
    };
    rows.retain(|(pattern, _)| query.accepts(pattern));
    query.sort(&mut rows, |one, other| {
        query::ascending(&one.share, &other.share)
    });
    rows
}

fn number(value: Option<u64>, unknown: &str) -> String {
    value.map_or_else(|| unknown.to_owned(), |value| value.to_string())
}

fn plain(pattern: &Pattern) -> String {
    let grapheme = |grapheme: &String| grapheme.replace(' ', "\\u{20}");
    pattern.iter().map(grapheme).collect::<Vec<_>>().join(" ")
}

fn human(pattern: &Pattern, stat: &Stat, format: Format) -> Vec<String> {
    vec![
        pattern.concat(),
        number(stat.count, "—"),
        format.percent(stat.share),
        format.percent(stat.per_grapheme),
    ]
}
