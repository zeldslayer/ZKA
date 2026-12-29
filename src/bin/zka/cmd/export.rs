//! `stats export`: las cifras de `stats show` en un archivo.

use std::path::Path;

use zka_core::explore::{Query, Source};
use zka_core::presentation::table::{ExportError, Layout};
use zka_core::presentation::{notes, report, table};
use zka_core::statistics::Family;

use crate::args::Args;
use crate::fail::{Failure, MISSING};
use crate::note;
use crate::output::{self, Destination};
use crate::project::Project;
use crate::query::{self, Request};
use crate::source;
use crate::text::{self, Lang};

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
    let mut request = Request::read_for_export(args, limit, lang)?;
    if kind == Kind::Html && args.value("--decimals").is_none() {
        request.format.decimals = 2;
    }
    // En un CSV con `;` se puede pedir el decimal y, si no, es la coma; en los
    // demás CSV y en TSV es el punto. El informe escribe las cifras como `stats show`.
    let asked = args.flag("--decimal-separator");
    match kind {
        Kind::Html => {}
        Kind::Csv(';') if asked => {}
        Kind::Csv(';') => request.format.separator = ',',
        Kind::Tsv if asked => {
            return Err(Failure::usage(lang.pick(
                "--decimal-separator no vale para TSV",
                "--decimal-separator is not for TSV",
            )))
        }
        Kind::Csv(_) if asked && request.format.separator == ',' => {
            return Err(Failure::usage(lang.pick(
                "la coma decimal necesita --delimiter semicolon",
                "a decimal comma needs --delimiter semicolon",
            )))
        }
        Kind::Csv(_) | Kind::Tsv => request.format.separator = '.',
    }
    let source = source::load(project, target)?;
    let query = &request.rows;
    let format = request.format;
    let families = families(&source, query, args, lang)?;
    let literal = args.flag("--literal");
    let destination = Destination {
        path: file,
        overwrite: args.flag("--overwrite"),
        keep: Some(&project.path),
    };
    // Las filas de un informe.
    let mut reported = 0;
    output::write(destination, lang, |out| {
        let written = match kind {
            Kind::Html => report::write(out, &source, &families, query, format, lang)
                .map(|rows| reported = rows),
            Kind::Csv(delimiter) => {
                let layout = Layout::Csv(delimiter);
                table::write(out, &source, &families, query, format, layout, literal)
            }
            Kind::Tsv => {
                let layout = Layout::Tsv;
                table::write(out, &source, &families, query, format, layout, literal)
            }
        };
        written.map_err(|error| match error {
            ExportError::Io(error) => error.into(),
            ExportError::NotCounted(missing) => source::not_counted(&missing, lang),
        })
    })?;
    let shown = file.display().to_string();
    note(&notes::exported(&source, &families, &shown, lang));
    if kind != Kind::Html {
        for family in &families {
            if let Some(found) = notes::external_note(&source, *family, format, lang) {
                note(&format!(
                    "{} {}: {found}",
                    source.label,
                    text::family(*family)
                ));
            }
        }
    }
    if let Some(warning) = notes::large_report(reported, lang).filter(|_| query.limit == 0) {
        note(&warning);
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
