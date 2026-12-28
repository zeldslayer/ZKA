//! `profile export` y `profile import`: corpus, compuestos y estadística externa
//! de un proyecto a otro por un archivo de intercambio.

use std::fs::File;
use std::path::Path;

use zka_core::exchange::{Document, ReadLimits};
use zka_core::store::{Arrival, Imported, Selection};

use crate::args::Args;
use crate::cmd::corpus::summary;
use crate::fail::Failure;
use crate::output::{self, Destination};
use crate::project::Project;
use crate::settings;
use crate::table;
use crate::target::check_new_name;
use crate::text::Lang;
use crate::{confirm, note};

pub fn export(
    project: &Project,
    target: &str,
    destination: &Path,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let fingerprints = args.flag("--with-fingerprints");
    let document = if target.starts_with("external:") {
        if fingerprints {
            return Err(Failure::usage(lang.pick(
                "--with-fingerprints no vale con external:, que no tiene documentos",
                "--with-fingerprints is not for external:, which has no documents",
            )));
        }
        let (store, entry) = project.external(target)?;
        store.export(
            Selection::External(&entry.name, entry.version),
            fingerprints,
        )?
    } else if target.starts_with("compose:") {
        let (store, entry) = project.composite(target)?;
        store.export(
            Selection::Composite(&entry.name, entry.version),
            fingerprints,
        )?
    } else {
        let (store, entry) = project.corpus(target)?;
        store.export(
            Selection::Corpus(&entry.corpus, entry.version),
            fingerprints,
        )?
    };
    let written = Destination {
        path: destination,
        overwrite: args.flag("--overwrite"),
        keep: Some(&project.path),
    };
    output::write(written, lang, |out| Ok(document.write(out)?))?;
    let what = lang.pick("exportado", "exported");
    confirm(&format!("{what}: {}", destination.display()), lang);
    contents(destination, &document, lang);
    Ok(())
}

/// Qué hay en el archivo y qué puede revelar (Q35.7).
fn contents(destination: &Path, document: &Document, lang: Lang) {
    let privacy = lang.pick(
        "los n-gramas pueden revelar partes de los textos",
        "n-grams can reveal parts of the texts",
    );
    let path = destination.display();
    let warning = lang.pick("aviso", "warning");
    if document.external().is_some() {
        let holds = lang.pick(
            "contiene el nombre, la procedencia y las tablas de n-gramas con sus valores",
            "holds the name, the source and the n-gram tables with their values",
        );
        note(&format!("{warning}: {path} {holds}; {privacy}"));
        return;
    }
    let kept = document.corpora().any(|component| {
        component.profile.documents() > 0 && component.profile.manifest().is_some()
    });
    let fingerprints = if kept {
        lang.pick(
            "con huellas de documentos, que permiten saber si un documento está",
            "with fingerprints of the documents, which tell whether a document is in it",
        )
    } else {
        lang.pick("sin huellas de documentos", "without document fingerprints")
    };
    let holds = lang.pick(
        "contiene nombres, reglas, grafemas, conteos de n-gramas y de documentos",
        "holds names, rules, graphemes, n-gram and document counts",
    );
    note(&format!(
        "{warning}: {path} {holds}, {fingerprints}; {privacy}"
    ));
}

pub fn import(project: &Project, source: &Path, args: &Args, lang: Lang) -> Result<(), Failure> {
    let failed = |error| Failure::Exchange {
        path: source.to_owned(),
        error,
    };
    let given = args.text("--name", lang)?;
    let limits = ReadLimits {
        max_patterns: settings::max_patterns(args, lang)?,
        ..ReadLimits::default()
    };
    let file = File::open(source).map_err(|error| Failure::read(source, error))?;
    let document = Document::read(file, &limits).map_err(failed)?;
    check_names(&document, given, lang)?;
    let arrival = Arrival {
        name: given,
        new_version: args.flag("--new-version"),
    };
    let imported = project.publish(lang, |store| store.import(&document, &arrival))?;
    report(&document, &imported, lang);
    Ok(())
}

/// Los nombres que se van a usar tienen que poder escribirse como objetivos.
fn check_names(document: &Document, given: Option<&str>, lang: Lang) -> Result<(), Failure> {
    if let Some(name) = given {
        check_new_name(name, lang)?;
    }
    if let Some((name, _)) = document.composite() {
        check_new_name(given.unwrap_or(name), lang)?;
    }
    if let Some((name, _, _)) = document.external() {
        check_new_name(given.unwrap_or(name), lang)?;
    }
    let renamed = given.is_some() && document.composite().is_none();
    for component in document.corpora().filter(|_| !renamed) {
        check_new_name(&component.reference.corpus, lang)?;
    }
    Ok(())
}

/// En qué versión ha quedado cada cosa.
fn report(document: &Document, imported: &Imported, lang: Lang) {
    let reused = lang.pick("ya estaba, idéntico", "already there, identical");
    for (published, component) in imported.corpora.iter().zip(document.corpora()) {
        let (name, version) = (&published.name, published.version);
        if published.reused {
            confirm(&format!("{name}@{version}: {reused}"), lang);
        } else {
            let profile = &component.profile;
            let graphemes = profile.counts().graphemes();
            summary(
                name,
                version,
                Some(profile.documents()),
                Some(graphemes),
                lang,
            );
        }
    }
    if let Some(published) = &imported.external {
        let shown = format!("external:{}@{}", published.name, published.version);
        let shown = table::visible(&shown);
        if published.reused {
            confirm(&format!("{shown}: {reused}"), lang);
        } else {
            confirm(&shown, lang);
        }
    }
    if let Some(published) = &imported.composite {
        let shown = format!("compose:{}@{}", published.name, published.version);
        let shown = table::visible(&shown);
        if published.reused {
            confirm(&format!("{shown}: {reused}"), lang);
        } else {
            confirm(&shown, lang);
        }
    }
}
