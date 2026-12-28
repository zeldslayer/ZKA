//! `compose`: mezclas y sumas de corpus.

use unicode_normalization::UnicodeNormalization;
use zka_core::composite::{Component, Composite, Processing, Reference};
use zka_core::representativeness::Thresholds;
use zka_core::store::StoreError;

use crate::args::Args;
use crate::cmd::corpus::{name_is_free, summary};
use crate::fail::{Failure, Owner, INVALID};
use crate::note;
use crate::project::{missing, Project};
use crate::table;
use crate::target::{check_new_name, Target};
use crate::text::{self, Lang};

pub fn mix(
    project: &Project,
    name: &str,
    weighted: &[&str],
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let weighted = weighted
        .iter()
        .map(|written| weight(written, lang))
        .collect::<Result<Vec<_>, _>>()?;
    check_name(project, name, args, lang)?;
    let components = weighted
        .into_iter()
        .map(|(corpus, weight)| Ok((component(project, corpus)?, weight)))
        .collect::<Result<Vec<_>, Failure>>()?;
    let processing = if args.flag("--allow-different-rules") {
        Processing::MayDiffer
    } else {
        Processing::MustMatch
    };
    publish(
        project,
        name,
        &Composite::mix(components, processing)?,
        lang,
    )
}

pub fn sum(
    project: &Project,
    name: &str,
    corpora: &[&str],
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    check_name(project, name, args, lang)?;
    let components = corpora
        .iter()
        .map(|corpus| component(project, corpus))
        .collect::<Result<Vec<_>, _>>()?;
    publish(project, name, &Composite::sum(components)?, lang)
}

/// `CORPUS=PESO`: el peso va tras el último `=`, con punto o coma.
fn weight(written: &str, lang: Lang) -> Result<(&str, f64), Failure> {
    let parts = written.rsplit_once('=');
    let parsed = parts
        .and_then(|(corpus, weight)| Some((corpus, weight.replace(',', ".").parse::<f64>().ok()?)));
    parsed.ok_or_else(|| {
        let what = lang.pick("se esperaba CORPUS=PESO", "expected CORPUS=WEIGHT");
        Failure::usage(format!("{what}: {written}"))
    })
}

fn check_name(project: &Project, name: &str, args: &Args, lang: Lang) -> Result<(), Failure> {
    check_new_name(name, lang)?;
    let normalized: String = name.nfc().collect();
    let composites = project.open()?.list_composites()?;
    let used = composites.iter().any(|c| c.name == normalized);
    name_is_free(used, name, args, lang)
}

fn component(project: &Project, written: &str) -> Result<Component, Failure> {
    if written.starts_with("external:") {
        let why = project.lang().pick(
            "una estadística externa no se puede componer: hacen falta los grafemas por \
             documento, y una tabla no los trae",
            "external statistics cannot be composed: it takes the graphemes per document, \
             and a table does not have them",
        );
        return Err(Failure::new(INVALID, format!("{why}: {written}")));
    }
    let (store, entry) = project.corpus(written)?;
    Ok(Component {
        profile: store.load(&entry.corpus, entry.version)?,
        reference: Reference {
            corpus: entry.corpus,
            version: entry.version,
        },
    })
}

fn publish(
    project: &Project,
    name: &str,
    composite: &Composite,
    lang: Lang,
) -> Result<(), Failure> {
    let version = project.open()?.publish_composite(name, composite)?;
    let name: String = name.nfc().collect();
    let graphemes = composite.counts().map(|counts| counts.graphemes());
    summary(&name, version, composite.documents(), graphemes, lang);
    let warning = lang.pick("aviso", "warning");
    for found in composite.warnings(&Thresholds::default()) {
        note(&format!(
            "{warning}: {}",
            text::composite_warning(&found, lang)
        ));
    }
    Ok(())
}

pub fn list(project: &Project, lang: Lang) -> Result<(), Failure> {
    let entries = project.open()?.list_composites()?;
    let header = lang.pick(
        ["nombre", "versión", "modo", "componentes"],
        ["name", "version", "mode", "components"],
    );
    let mut rows = vec![header.map(str::to_owned).to_vec()];
    for entry in entries {
        let mode = if entry.mixed {
            lang.pick("mezcla", "mix")
        } else {
            lang.pick("suma", "sum")
        };
        let components: Vec<String> = entry
            .components
            .iter()
            .map(|(reference, weight)| {
                let weight = weight.map(|w| format!("={}", text::weight(w, lang)));
                text::reference(reference) + &weight.unwrap_or_default()
            })
            .collect();
        let components = components.join(", ");
        rows.push(vec![
            table::visible(&entry.name),
            entry.version.to_string(),
            mode.to_owned(),
            components,
        ]);
    }
    Ok(table::aligned(
        &mut std::io::stdout().lock(),
        rows.into_iter(),
    )?)
}

pub fn rename(project: &Project, name: &str, new: &str, lang: Lang) -> Result<(), Failure> {
    check_new_name(new, lang)?;
    let mut store = project.open()?;
    match store.rename_composite(name, new) {
        Err(StoreError::UnknownProfile) => Err(missing(&store, Owner::Composite, name, name)?),
        renamed => Ok(renamed?),
    }
}

pub fn delete(project: &Project, written: &str, args: &Args, lang: Lang) -> Result<(), Failure> {
    let version = Target::parse(written).version;
    let version = version.ok_or_else(|| text::needs_version(written, lang))?;
    let (mut store, entry) = project.composite(written)?;
    if !args.flag("--yes") {
        let components: Vec<_> = entry
            .components
            .iter()
            .map(|(r, _)| text::reference(r))
            .collect();
        let what = lang.pick("compuesto de", "composite of");
        let content = format!("{what} {}", components.join(", "));
        let reference = format!("{}@{version}", entry.name);
        return Err(text::unconfirmed(&reference, &content, lang));
    }
    Ok(store.delete_composite(&entry.name, version)?)
}
