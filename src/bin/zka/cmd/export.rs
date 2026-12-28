//! `stats export`: las cifras de `stats show` en un archivo.

use std::io::Write;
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
    query.format.separator = '.';
    let source = Source::load(project, target)?;
    let families = match args.value("--family") {
        Some(_) => vec![query.family],
        None => source.families(),
    };
    safe_write::write(file, args.flag("--overwrite"), lang, |out| {
        write!(out, "\u{feff}")?;
        write!(
            out,
            "family,pattern,count,windows,share_percent,per_100_graphemes\r\n"
        )?;
        for family in &families {
            query.family = *family;
            let distribution = source.distribution(*family, lang)?;
            let name = text::family(*family);
            for (pattern, raw) in matching(&query, &distribution) {
                let pattern = format!("«{}»", table::plain(pattern));
                let [count, windows, share, per] = figures(&distribution, raw, query.format);
                write!(out, "{name},{pattern},{count},{windows},{share},{per}\r\n")?;
            }
        }
        Ok(())
    })?;
    notice(&source, &families, file, lang);
    Ok(())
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
