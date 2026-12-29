//! `stats`: patrones de un objetivo.

use std::io::{BufWriter, Write};

use zka_core::explore::Stat;
use zka_core::presentation::notes;
use zka_core::presentation::table::figures;
use zka_core::statistics::{Family, Pattern};

use crate::args::Args;
use crate::fail::Failure;
use crate::note;
use crate::number::{Format, Value};
use crate::project::Project;
use crate::query::Request;
use crate::source;
use crate::table;
use crate::text::{self, Lang};

pub fn show(project: &Project, target: &str, args: &Args, lang: Lang) -> Result<(), Failure> {
    let request = Request::read(args, "share", lang)?;
    let query = &request.rows;
    let source = source::load(project, target)?;
    let distribution = source::distribution(&source, query.family, lang)?;
    let rows = query.rows(&distribution);
    let shown = query.page(&rows);
    let family = text::family(query.family);
    let label = &source.label;
    let external = || notes::external_note(&source, query.family, request.format, lang);
    // Con millones de filas, una escritura por línea sería lenta.
    let mut out = BufWriter::new(std::io::stdout().lock());
    if request.plain {
        if let Some(found) = external() {
            note(&format!("{label}: {found}"));
        }
        let header = [
            "family",
            "pattern",
            "count",
            "windows",
            "share_percent",
            "per_100_graphemes",
        ];
        let header = header.map(str::to_owned).to_vec();
        let lines = shown.iter().map(|&(pattern, raw)| {
            let mut line = vec![family.clone(), table::plain(pattern)];
            line.extend(figures(&distribution, raw, request.format));
            line
        });
        table::tabbed(&mut out, std::iter::once(header).chain(lines))?;
        return Ok(());
    }
    let windows = number(distribution.windows, "—");
    let (distinct, shown_rows, matched) = (distribution.len(), shown.len(), rows.len());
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
    if let Some(note) = external() {
        writeln!(out, "{note}")?;
    }
    let header = lang.pick(
        ["patrón", "conteo", "%", "por 100 grafemas"],
        ["pattern", "count", "%", "per 100 graphemes"],
    );
    let header = header.map(str::to_owned).to_vec();
    let lines = shown.iter().map(|&(pattern, raw)| {
        let stat = distribution.stat(raw);
        human(pattern, &stat, query.family, request.format)
    });
    table::aligned(&mut out, std::iter::once(header).chain(lines))?;
    Ok(())
}

/// El porcentaje, o `unknown` si no está disponible.
fn percent(value: Option<Value>, format: Format, unknown: &str) -> String {
    value.map_or_else(|| unknown.to_owned(), |value| format.percent(value))
}

fn number(value: Option<u64>, unknown: &str) -> String {
    value.map_or_else(|| unknown.to_owned(), |value| value.to_string())
}

fn human(pattern: &Pattern, stat: &Stat, family: Family, format: Format) -> Vec<String> {
    vec![
        table::readable(pattern, family),
        number(stat.count, "—"),
        percent(stat.share, format, "—"),
        percent(stat.per_grapheme, format, "—"),
    ]
}
