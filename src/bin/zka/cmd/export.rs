//! `stats export`: las cifras de `stats show` en un archivo.

use std::io::{self, Write};
use std::path::Path;

use crate::args::Args;
use crate::cmd::stats::{figures, matching};
use crate::fail::Failure;
use crate::note;
use crate::project::Project;
use crate::query::Query;
use crate::safe_write;
use crate::source::Source;
use crate::table;
use crate::text::{self, Lang};

pub fn export(
    project: &Project,
    target: &str,
    file: &Path,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let mut query = Query::read(args, "share", lang)?;
    let delimiter = match args.text("--delimiter", lang)? {
        None | Some("comma") => ',',
        Some("semicolon") => ';',
        Some(_) => return Err(text::invalid("--delimiter", lang)),
    };
    // Con `;`, para un Excel de coma decimal.
    query.format.separator = if delimiter == ';' { ',' } else { '.' };
    let source = Source::load(project, target)?;
    let families = match args.value("--family") {
        Some(_) => vec![query.family],
        None => source.families(),
    };
    safe_write::write(file, args.flag("--overwrite"), lang, |out| {
        write!(out, "\u{feff}")?;
        let header = [
            "family",
            "pattern",
            "count",
            "windows",
            "share_percent",
            "per_100_graphemes",
        ];
        record(out, delimiter, header)?;
        for family in &families {
            query.family = *family;
            let distribution = source.distribution(*family, lang)?;
            let name = text::family(*family);
            for (pattern, raw) in matching(&query, &distribution) {
                let pattern = format!("«{}»", table::plain(pattern));
                let [count, windows, share, per] = figures(&distribution, raw, query.format);
                record(out, delimiter, [&name, &pattern, &count, &windows, &share, &per])?;
            }
        }
        Ok(())
    })?;
    notice(&source, &families, file, lang);
    Ok(())
}

/// Una línea, con comillas donde las pide RFC 4180.
fn record<const N: usize>(
    out: &mut impl Write,
    delimiter: char,
    fields: [&str; N],
) -> io::Result<()> {
    for (at, field) in fields.into_iter().enumerate() {
        if at > 0 {
            write!(out, "{delimiter}")?;
        }
        if field.contains([delimiter, '"', '\r', '\n']) {
            write!(out, "\"{}\"", field.replace('"', "\"\""))?;
        } else {
            out.write_all(field.as_bytes())?;
        }
    }
    out.write_all(b"\r\n")
}

/// Qué se ha escrito y el riesgo de repartirlo.
fn notice(source: &Source, families: &[zka_core::statistics::Family], file: &Path, lang: Lang) {
    let names: Vec<String> = families.iter().map(|f| text::family(*f)).collect();
    let (names, label, file) = (names.join(", "), &source.label, file.display());
    note(&lang.pick(
        format!(
            "escrito {file}: frecuencias de patrones de {label} ({names}). Los n-gramas \
             pueden revelar partes de los textos."
        ),
        format!(
            "wrote {file}: pattern frequencies of {label} ({names}). N-grams can reveal \
             parts of the texts."
        ),
    ));
}
