//! `stats compare`: los porcentajes de dos objetivos y su diferencia B−A.

use std::io::{BufWriter, Write};

use zka_core::explore::{same_rules, shares, Row, Source};
use zka_core::presentation::notes;
use zka_core::presentation::table::compared;
use zka_core::statistics::Pattern;

use crate::args::Args;
use crate::fail::Failure;
use crate::note;
use crate::project::Project;
use crate::query::Request;
use crate::source;
use crate::table;
use crate::text::{self, Lang};

pub fn compare(
    project: &Project,
    targets: (&str, &str),
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let request = Request::read(args, "difference", lang)?;
    let query = &request.rows;
    let a = source::load(project, targets.0)?;
    let b = source::load(project, targets.1)?;
    let first = source::distribution(&a, query.family, lang)?;
    let second = source::distribution(&b, query.family, lang)?;
    let rows = query.compared(&first, &second);
    if !same_rules(&a, &b) {
        note(notes::different_rules(lang));
    }
    let shown = query.page(&rows);
    let approximate = |(_, row): &(&Pattern, Row)| {
        let difference = shares(&first, &second, row).difference;
        difference.is_some_and(|difference| difference.approximate)
    };
    if shown.iter().any(approximate) {
        note(notes::approximate_difference(lang));
    }
    let family = text::family(query.family);
    let mut out = BufWriter::new(std::io::stdout().lock());
    let cells =
        |row: &Row, unknown| compared(shares(&first, &second, row), request.format, unknown);
    let external = |source: &Source| {
        let found = notes::external_note(source, query.family, request.format, lang)?;
        Some(format!("{}: {found}", source.label))
    };
    let external: Vec<String> = [&a, &b].into_iter().filter_map(external).collect();
    if request.plain {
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
