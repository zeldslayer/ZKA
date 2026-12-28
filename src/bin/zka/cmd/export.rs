//! `stats export`: las cifras de `stats show` en un archivo.

use std::io::{self, Write};
use std::path::Path;

use zka_core::statistics::{Family, Pattern};

use crate::args::Args;
use crate::cmd::report;
use crate::cmd::stats::{figures, matching};
use crate::fail::{Failure, MISSING};
use crate::note;
use crate::output::{self, Destination};
use crate::project::Project;
use crate::query::{self, Query};
use crate::source::Source;
use crate::table;
use crate::text::{self, Lang};

/// Más filas en un informe quizá no se abran en un móvil.
const LARGEST_FOR_A_PHONE: usize = 10_000;

/// Las de `stats show`, salvo `--plain`, y las del archivo.
pub fn options() -> Vec<&'static str> {
    let shown = query::OPTIONS.iter().copied();
    let file = ["--delimiter", "--format", "--literal", "--overwrite"];
    shown.filter(|o| *o != "--plain").chain(file).collect()
}

pub fn export(
    project: &Project,
    target: &str,
    file: &Path,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let kind = Kind::read(file, args, lang)?;
    if kind == Kind::Html && args.flag("--literal") {
        return Err(Failure::usage(lang.pick(
            "--literal solo vale para CSV y TSV",
            "--literal is only for CSV and TSV",
        )));
    }
    // La tabla es entera salvo que se pida menos; el informe, para leer, no.
    let limit = if kind == Kind::Html { 100 } else { 0 };
    let mut query = Query::read_for_export(args, limit, lang)?;
    if kind == Kind::Html && args.value("--decimals").is_none() {
        query.format.decimals = 2;
    }
    // En un CSV con `;` se puede pedir el decimal y, si no, es la coma; en los
    // demás CSV y en TSV es el punto. El informe escribe las cifras como `stats show`.
    let asked = args.flag("--decimal-separator");
    match kind {
        Kind::Html => {}
        Kind::Csv(';') if asked => {}
        Kind::Csv(';') => query.format.separator = ',',
        Kind::Tsv if asked => {
            return Err(Failure::usage(lang.pick(
                "--decimal-separator no vale para TSV",
                "--decimal-separator is not for TSV",
            )))
        }
        Kind::Csv(_) if asked && query.format.separator == ',' => {
            return Err(Failure::usage(lang.pick(
                "la coma decimal necesita --delimiter semicolon",
                "a decimal comma needs --delimiter semicolon",
            )))
        }
        Kind::Csv(_) | Kind::Tsv => query.format.separator = '.',
    }
    let source = Source::load(project, target)?;
    let families = families(&source, &query, args, lang)?;
    let literal = args.flag("--literal");
    let destination = Destination {
        path: file,
        overwrite: args.flag("--overwrite"),
        keep: Some(&project.path),
    };
    // Las filas de un informe.
    let mut reported = 0;
    output::write(destination, lang, |out| {
        if kind == Kind::Html {
            reported = report::write(out, &source, &families, &mut query, lang)?;
            return Ok(());
        }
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
            let rows = matching(&query, &distribution);
            for &(pattern, raw) in query.page(&rows) {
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
    if kind != Kind::Html {
        for family in &families {
            if let Some(found) = source.external_note(*family, query.format, lang) {
                note(&format!(
                    "{} {}: {found}",
                    source.label,
                    text::family(*family)
                ));
            }
        }
    }
    if query.unlimited() && reported > LARGEST_FOR_A_PHONE {
        note(&lang.pick(
            format!("aviso: el informe tiene {reported} filas y quizá no se abra en un móvil"),
            format!("warning: the report has {reported} rows and a phone may not open it"),
        ));
    }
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
    Html,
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
            "html" => Self::Html,
            _ if args.flag("--format") => return Err(text::invalid("--format", lang)),
            _ => {
                return Err(Failure::usage(lang.pick(
                    "no se sabe qué formato es por la extensión; indica --format csv|tsv|html",
                    "the extension does not tell the format; use --format csv|tsv|html",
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

/// Las familias que se escriben: la de `--family` o todas las contadas; con
/// `--pattern`, las de su longitud.
fn families(
    source: &Source,
    query: &Query,
    args: &Args,
    lang: Lang,
) -> Result<Vec<Family>, Failure> {
    if args.value("--family").is_some() {
        return Ok(vec![query.family]);
    }
    let mut families = source.families();
    if let Some(pattern) = &query.pattern {
        families.retain(|family| family.pattern_length() == pattern.len());
    }
    if families.is_empty() {
        let what = lang.pick(
            "ninguna familia contada que exportar",
            "no counted family to export",
        );
        return Err(Failure::new(MISSING, format!("{what}: {}", source.label)));
    }
    Ok(families)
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
                Kind::Csv(_) | Kind::Html => grapheme.to_owned(),
            }
        })
        .collect()
}

/// Una línea; en CSV, con comillas donde las pide RFC 4180. TSV no tiene.
fn record(out: &mut impl Write, kind: Kind, fields: &[&str]) -> io::Result<()> {
    let delimiter = match kind {
        Kind::Csv(delimiter) => delimiter,
        Kind::Tsv | Kind::Html => '\t',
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
