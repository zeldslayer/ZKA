//! `stats export`: las cifras de `stats show` en un archivo.

use std::io::{self, Write};
use std::path::Path;

use zka_core::statistics::{Family, Pattern};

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
    let literal = args.flag("--literal");
    safe_write::write(file, args.flag("--overwrite"), lang, |out| {
        write!(out, "\u{feff}")?;
        let written: &[&str] = if literal {
            &["grapheme_1", "grapheme_2", "grapheme_3"]
        } else {
            &["pattern"]
        };
        let figured = ["count", "windows", "share_percent", "per_100_graphemes"];
        record(out, kind, &[&["family"], written, &figured[..]].concat())?;
        for family in &families {
            query.family = *family;
            let distribution = source.distribution(*family, lang)?;
            let name = text::family(*family);
            for (pattern, raw) in matching(&query, &distribution) {
                let cells = figures(&distribution, raw, query.format);
                let written = columns(pattern, kind, literal);
                let row: Vec<&str> = std::iter::once(&name)
                    .chain(&written)
                    .chain(&cells)
                    .map(String::as_str)
                    .collect();
                record(out, kind, &row)?;
            }
        }
        Ok(())
    })?;
    notice(&source, &families, file, lang);
    if literal {
        note(lang.pick(
            "aviso: con --literal el archivo no debe abrirse directamente en una hoja de cálculo",
            "warning: with --literal, do not open the file directly in a spreadsheet",
        ));
    }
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

/// Las columnas del patrón. Protegido va entre `«` y `»`, con la notación de
/// `--plain`: nada lo toma por fórmula, número o fecha y se puede deshacer.
/// Literal va un grafema por columna.
fn columns(pattern: &Pattern, kind: Kind, literal: bool) -> Vec<String> {
    if !literal {
        return vec![format!("«{}»", table::plain(pattern))];
    }
    (0..3)
        .map(|at| {
            let grapheme = pattern.get(at).map_or("", String::as_str);
            match kind {
                // Sin comillas, lo que rompería la línea se escribe aparte.
                Kind::Tsv => grapheme
                    .replace('\\', "\\\\")
                    .replace('\t', "\\t")
                    .replace('\n', "\\n")
                    .replace('\r', "\\r"),
                Kind::Csv(_) => grapheme.to_owned(),
            }
        })
        .collect()
}

/// Una línea; en CSV, con comillas donde las pide RFC 4180. TSV no tiene.
fn record(out: &mut impl Write, kind: Kind, fields: &[&str]) -> io::Result<()> {
    let delimiter = match kind {
        Kind::Csv(delimiter) => delimiter,
        Kind::Tsv => '\t',
    };
    for (at, field) in fields.iter().enumerate() {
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
fn notice(source: &Source, families: &[Family], file: &Path, lang: Lang) {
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
