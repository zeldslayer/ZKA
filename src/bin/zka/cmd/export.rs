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
    let kind = Kind::read(file, args, lang)?;
    // Con `;`, para un Excel de coma decimal.
    query.format.separator = if kind == Kind::Csv(';') { ',' } else { '.' };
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
        record(out, kind, header)?;
        for family in &families {
            query.family = *family;
            let distribution = source.distribution(*family, lang)?;
            let name = text::family(*family);
            for (pattern, raw) in matching(&query, &distribution) {
                let pattern = format!("«{}»", table::plain(pattern));
                let [count, windows, share, per] = figures(&distribution, raw, query.format);
                record(out, kind, [&name, &pattern, &count, &windows, &share, &per])?;
            }
        }
        Ok(())
    })?;
    notice(&source, &families, file, lang);
    Ok(())
}

/// Qué se escribe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Separado por ese carácter, `,` o `;`.
    Csv(char),
    Tsv,
}

impl Kind {
    /// El de `--format` o, si no se da, el de la extensión; y con `--delimiter`,
    /// que solo es del CSV.
    fn read(file: &Path, args: &Args, lang: Lang) -> Result<Self, Failure> {
        let extension = file.extension().and_then(|e| e.to_str()).unwrap_or("");
        let name = match args.text("--format", lang)? {
            Some(name) => name.to_owned(),
            None => extension.to_ascii_lowercase(),
        };
        let delimiter = match args.text("--delimiter", lang)? {
            None => None,
            Some("comma") => Some(','),
            Some("semicolon") => Some(';'),
            Some(_) => return Err(text::invalid("--delimiter", lang)),
        };
        let kind = match name.as_str() {
            "csv" => Self::Csv(delimiter.unwrap_or(',')),
            "tsv" => Self::Tsv,
            _ if args.flag("--format") => return Err(text::invalid("--format", lang)),
            _ => {
                return Err(Failure::usage(lang.pick(
                    "no se sabe qué formato es por la extensión; indica --format csv|tsv",
                    "the extension does not tell the format; use --format csv|tsv",
                )))
            }
        };
        if delimiter.is_some() && !matches!(kind, Self::Csv(_)) {
            return Err(Failure::usage(lang.pick(
                "--delimiter solo vale para CSV",
                "--delimiter is only for CSV",
            )));
        }
        Ok(kind)
    }
}

/// Una línea; en CSV, con comillas donde las pide RFC 4180. TSV no tiene.
fn record<const N: usize>(out: &mut impl Write, kind: Kind, fields: [&str; N]) -> io::Result<()> {
    let delimiter = match kind {
        Kind::Csv(delimiter) => delimiter,
        Kind::Tsv => '\t',
    };
    for (at, field) in fields.into_iter().enumerate() {
        if at > 0 {
            write!(out, "{delimiter}")?;
        }
        let quoted = matches!(kind, Kind::Csv(_)) && field.contains([delimiter, '"', '\r', '\n']);
        if quoted {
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
