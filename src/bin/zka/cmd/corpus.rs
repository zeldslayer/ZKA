//! `corpus`: crear y gestionar corpus.

use std::ffi::OsString;
use std::io::Write;

use unicode_normalization::UnicodeNormalization;
use zka_core::profile::{CorpusProfile, ProfileBuilder};
use zka_core::representativeness::Thresholds;

use crate::args::Args;
use crate::cmd::import;
use crate::fail::{Failure, CONFLICT};
use crate::note;
use crate::project::Project;
use crate::settings;
use crate::table;
use crate::target::Target;
use crate::text::{self, Lang};

/// Un nombre ya usado exige pedir una versión nueva.
pub fn name_is_free(used: bool, name: &str, args: &Args, lang: Lang) -> Result<(), Failure> {
    if !used || args.flag("--new-version") {
        return Ok(());
    }
    let text = lang.pick(
        "ese nombre ya está en uso; para otra versión, --new-version",
        "that name is already in use; for another version, --new-version",
    );
    Err(Failure::new(CONFLICT, format!("{text}: {name}")))
}

fn check_name(project: &Project, name: &str, args: &Args, lang: Lang) -> Result<(), Failure> {
    let normalized: String = name.nfc().collect();
    let used = project.corpora()?.iter().any(|e| e.corpus == normalized);
    name_is_free(used, name, args, lang)
}

pub fn import(
    project: &Project,
    name: &str,
    paths: &[OsString],
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    check_name(project, name, args, lang)?;
    let builder = settings::builder(args, lang)?;
    let profile = import::add(builder, paths, args, lang)?;
    publish(project, name, &created(profile, args), lang)
}

pub fn text(
    project: &Project,
    name: &str,
    text: &str,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    check_name(project, name, args, lang)?;
    let builder = settings::builder(args, lang)?;
    let profile = builder.add_text(&[text])?.finish();
    publish(project, name, &created(profile, args), lang)
}

/// El perfil recién contado, sin huellas si se pidió.
fn created(profile: CorpusProfile, args: &Args) -> CorpusProfile {
    if args.flag("--no-fingerprints") {
        profile.without_fingerprints()
    } else {
        profile
    }
}

/// Publica el perfil y dice qué quedó guardado.
fn publish(
    project: &Project,
    name: &str,
    profile: &CorpusProfile,
    lang: Lang,
) -> Result<(), Failure> {
    let version = project.publish(lang, |store| store.publish(name, profile))?;
    let name: String = name.nfc().collect();
    let documents = profile.documents();
    let graphemes = profile.counts().graphemes();
    summary(&name, version, Some(documents), Some(graphemes), lang)?;
    let warning = lang.pick("aviso", "warning");
    let found = profile.warnings(&Thresholds::default());
    let found = found.iter().map(|found| text::warning(found, lang));
    for found in found.chain(text::observations(profile.observations(), lang)) {
        note(&format!("{warning}: {found}"));
    }
    Ok(())
}

/// Nombre, versión, documentos y grafemas de lo publicado.
pub fn summary(
    name: &str,
    version: u32,
    documents: Option<u64>,
    graphemes: Option<u64>,
    lang: Lang,
) -> Result<(), Failure> {
    let number = |n: Option<u64>| n.map_or("—".to_owned(), |n| n.to_string());
    let documents = number(documents);
    let graphemes = number(graphemes);
    let what = lang.pick(["documentos", "grafemas"], ["documents", "graphemes"]);
    Ok(writeln!(
        std::io::stdout(),
        "{name}@{version} · {}: {documents} · {}: {graphemes}",
        what[0],
        what[1]
    )?)
}

pub fn list(project: &Project, lang: Lang) -> Result<(), Failure> {
    let entries = project.open()?.list()?;
    let header = lang.pick(
        ["nombre", "versión", "documentos", "grafemas"],
        ["name", "version", "documents", "graphemes"],
    );
    let mut rows = vec![header.map(str::to_owned).to_vec()];
    rows.extend(entries.into_iter().map(|entry| {
        vec![
            entry.corpus,
            entry.version.to_string(),
            entry.documents.to_string(),
            entry.graphemes.to_string(),
        ]
    }));
    Ok(table::aligned(&mut std::io::stdout().lock(), &rows)?)
}

pub fn rename(project: &Project, name: &str, new: &str) -> Result<(), Failure> {
    Ok(project.open()?.rename(name, new)?)
}

pub fn delete(project: &Project, written: &str, args: &Args, lang: Lang) -> Result<(), Failure> {
    let version = Target::parse(written).version;
    let version = version.ok_or_else(|| text::needs_version(written, lang))?;
    let (mut store, entry) = project.corpus(written)?;
    if !args.flag("--yes") {
        let (documents, graphemes) = (entry.documents, entry.graphemes);
        return Err(text::unconfirmed(
            &format!("{}@{version}", entry.corpus),
            &lang.pick(
                format!("documentos: {documents}, grafemas: {graphemes}"),
                format!("documents: {documents}, graphemes: {graphemes}"),
            ),
            lang,
        ));
    }
    Ok(store.delete(&entry.corpus, version)?)
}

/// Publica una versión nueva con más documentos que la indicada o la última.
pub fn add(
    project: &Project,
    written: &str,
    paths: &[OsString],
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let (store, entry) = project.corpus(written)?;
    let base = store.load(&entry.corpus, entry.version)?;
    drop(store);
    let builder = ProfileBuilder::extending(&base, settings::limits(args, lang)?);
    let profile = import::add(builder, paths, args, lang)?;
    publish(project, &entry.corpus, &profile, lang)
}

pub fn strip_fingerprints(project: &Project, written: &str, lang: Lang) -> Result<(), Failure> {
    let (store, entry) = project.corpus(written)?;
    let base = store.load(&entry.corpus, entry.version)?;
    drop(store);
    publish(project, &entry.corpus, &base.without_fingerprints(), lang)
}
