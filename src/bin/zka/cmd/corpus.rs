//! `corpus`: crear y gestionar corpus.

use std::ffi::OsString;
use std::io::Write;
use std::num::NonZeroUsize;

use unicode_normalization::UnicodeNormalization;
use zka_core::import::Limits;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::representativeness::Thresholds;
use zka_core::statistics::Family;
use zka_core::store::StoreError;

use crate::args::Args;
use crate::cmd::import;
use crate::fail::{Failure, CONFLICT};
use crate::note;
use crate::project::Project;
use crate::table;
use crate::target::Target;
use crate::text::{self, Lang};

const LIMITS: Limits = Limits {
    max_grapheme_bytes: 65_536,
    max_entries: 20_000_000,
};

fn families() -> Vec<Family> {
    vec![
        Family::Unigrams,
        Family::Bigrams,
        Family::Trigrams,
        Family::Skipgrams(NonZeroUsize::MIN),
    ]
}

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
    let profile = import::add(builder(), paths, args, lang)?;
    publish(project, name, &profile, lang)
}

/// Un corpus nuevo, vacío.
fn builder() -> ProfileBuilder {
    let configuration = Configuration {
        processing: Default::default(),
        families: families(),
    };
    ProfileBuilder::new(configuration, PartitionCount::default(), LIMITS)
}

pub fn text(
    project: &Project,
    name: &str,
    text: &str,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    check_name(project, name, args, lang)?;
    let profile = builder().add_text(&[text])?.finish();
    publish(project, name, &profile, lang)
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
    let wanted = Target::parse(written);
    let version = wanted
        .version
        .ok_or_else(|| text::needs_version(written, lang))?;
    let mut store = project.open()?;
    let entries = store.list()?;
    let found = wanted.pick(&entries, |e| (&e.corpus, e.version));
    let entry = found.ok_or(StoreError::UnknownProfile)?;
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
