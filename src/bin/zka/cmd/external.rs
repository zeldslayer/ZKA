//! `stats import`, `list`, `rename` y `delete`: la estadística externa.

use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use unicode_normalization::UnicodeNormalization;
use zka_core::external::{read_with_header, ExternalProfile, Kind, Read, ReadOptions};
use zka_core::presentation::notes::coverage;
use zka_core::store::StoreError;

use crate::args::Args;
use crate::cmd::corpus::name_is_free;
use crate::cmd::import::encoding;
use crate::fail::{Failure, Owner};
use crate::number::Format;
use crate::project::{missing, Project};
use crate::table;
use crate::target::{check_new_name, Target};
use crate::text::{self, Lang};
use crate::{confirm, note};

/// Las de `stats import`.
pub const OPTIONS: &[&str] = &[
    "--add",
    "--complete",
    "--delimiter",
    "--encoding",
    "--family",
    "--new-version",
    "--pattern-column",
    "--source",
    "--total",
    "--value-column",
    "--values",
];

/// Cómo leer el archivo, según las opciones.
fn reading(args: &Args, lang: Lang) -> Result<ReadOptions, Failure> {
    let values = match args.text("--values", lang)? {
        None => None,
        Some("counts") => Some(Kind::Counts),
        Some("percent") => Some(Kind::Percentages),
        Some(_) => return Err(text::invalid("--values", lang)),
    };
    let family = match args.text("--family", lang)? {
        None => None,
        Some(name) => {
            Some(zka_core::explore::family(name).ok_or_else(|| text::invalid("--family", lang))?)
        }
    };
    let total = match args.text("--total", lang)? {
        None => None,
        Some(number) => Some(number.parse().map_err(|_| text::invalid("--total", lang))?),
    };
    let delimiter = match args.text("--delimiter", lang)? {
        None => None,
        Some("tab") => Some('\t'),
        Some("semicolon") => Some(';'),
        Some("comma") => Some(','),
        Some(_) => return Err(text::invalid("--delimiter", lang)),
    };
    let column = |name| Ok::<_, Failure>(args.text(name, lang)?.map(str::to_owned));
    Ok(ReadOptions {
        family,
        values,
        total,
        complete: args.flag("--complete"),
        pattern_column: column("--pattern-column")?,
        value_column: column("--value-column")?,
        delimiter,
        encoding: encoding(args, lang)?,
        ..ReadOptions::default()
    })
}

pub fn import(
    project: &Project,
    name: &str,
    file: &Path,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let options = reading(args, lang)?;
    let add = args.flag("--add");
    if add && args.flag("--new-version") {
        return Err(Failure::usage(lang.pick(
            "--add y --new-version no van juntas",
            "--add and --new-version do not go together",
        )));
    }
    check_new_name(name, lang)?;
    let name: String = name.nfc().collect();
    if !add {
        let used = project.externals()?.iter().any(|e| e.name == name);
        name_is_free(used, &name, args, lang)?;
    }
    // Uno de más basta para saber que no cabe.
    let mut bytes = Vec::new();
    File::open(file)
        .and_then(|found| found.take(options.max_bytes + 1).read_to_end(&mut bytes))
        .map_err(|error| Failure::read(file, error))?;
    let Read { tables, header } =
        read_with_header(&bytes, &options).map_err(|error| Failure::Table {
            path: file.to_owned(),
            error,
        })?;
    let listed: Vec<String> = tables
        .iter()
        .filter(|table| table.of_listed())
        .map(|table| text::family(table.family()))
        .collect();
    let source = args.text("--source", lang)?.map(str::to_owned);
    let (version, published) = if add {
        let mut store = project.open()?;
        let version = match store.extend_external(&name, tables, source) {
            Err(StoreError::UnknownProfile) => {
                return Err(missing(&store, Owner::External, &name, &name)?)
            }
            extended => extended?,
        };
        (version, store.load_external(&name, version)?)
    } else {
        // Las tablas leídas ya son de familias distintas.
        let profile = ExternalProfile::new(source, tables)
            .map_err(|error| Failure::usage(error.to_string()))?;
        let publish = |store: &mut zka_core::store::Store| store.publish_external(&name, &profile);
        (project.publish(lang, publish)?, profile)
    };
    let families: Vec<String> = published
        .tables()
        .iter()
        .map(|table| {
            let patterns = lang.pick("patrones", "patterns");
            format!(
                "{} ({patterns}: {})",
                text::family(table.family()),
                table.len()
            )
        })
        .collect();
    let shown = format!("external:{name}@{version} · {}", families.join(" · "));
    confirm(&shown, lang);
    if let Some(header) = header {
        let what = lang.pick("encabezado", "header");
        let fields: Vec<String> = header.iter().map(|field| table::cited(field)).collect();
        note(&format!("{what}: {}", fields.join(" | ")));
    }
    let warning = lang.pick("aviso", "warning");
    if published.source().is_none() {
        let what = lang.pick(
            "sin --source no queda la procedencia (autor, dirección, licencia)",
            "without --source the origin is not recorded (author, address, licence)",
        );
        note(&format!("{warning}: {what}"));
    }
    let format = Format {
        decimals: 8,
        separator: lang.pick(',', '.'),
    };
    for table in published.tables() {
        let family = text::family(table.family());
        if listed.contains(&family) {
            let coverage = coverage(table, format, lang);
            note(&format!("{warning}: {family} · {coverage}"));
        }
    }
    Ok(())
}

pub fn list(project: &Project, lang: Lang) -> Result<(), Failure> {
    let entries = project.open()?.list_external()?;
    let header = lang.pick(
        ["nombre", "versión", "familia", "patrones", "valores"],
        ["name", "version", "family", "patterns", "values"],
    );
    let mut rows = vec![header.map(str::to_owned).to_vec()];
    for entry in entries {
        for table in entry.tables {
            let values = match table.percentages {
                true => lang.pick("porcentajes", "percentages"),
                false => lang.pick("conteos", "counts"),
            };
            rows.push(vec![
                table::visible(&entry.name),
                entry.version.to_string(),
                text::family(table.family),
                table.patterns.to_string(),
                values.to_owned(),
            ]);
        }
    }
    Ok(table::aligned(
        &mut std::io::stdout().lock(),
        rows.into_iter(),
    )?)
}

pub fn rename(project: &Project, name: &str, new: &str, lang: Lang) -> Result<(), Failure> {
    let name = name.strip_prefix("external:").unwrap_or(name);
    check_new_name(new, lang)?;
    let mut store = project.open()?;
    match store.rename_external(name, new) {
        Err(StoreError::UnknownProfile) => Err(missing(&store, Owner::External, name, name)?),
        renamed => Ok(renamed?),
    }
}

pub fn delete(project: &Project, written: &str, args: &Args, lang: Lang) -> Result<(), Failure> {
    let bare = written.strip_prefix("external:").unwrap_or(written);
    let version = Target::parse(bare).version;
    let version = version.ok_or_else(|| text::needs_version(written, lang))?;
    let (mut store, entry) = project.external(written)?;
    if !args.flag("--yes") {
        let tables: Vec<String> = entry
            .tables
            .iter()
            .map(|table| format!("{}: {}", text::family(table.family), table.patterns))
            .collect();
        let what = lang.pick("patrones", "patterns");
        let content = format!("{what} {}", tables.join(", "));
        let reference = format!("external:{}@{version}", entry.name);
        return Err(text::unconfirmed(&reference, &content, lang));
    }
    Ok(store.delete_external(&entry.name, version)?)
}
