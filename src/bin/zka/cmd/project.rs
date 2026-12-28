//! `project`: el archivo donde se guarda todo.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

use zka_core::store::StoreError;

use crate::confirm;
use crate::fail::Failure;
use crate::project::Project;
use crate::table;
use crate::text::Lang;

pub fn init(project: &Project, lang: Lang) -> Result<(), Failure> {
    project.create(|_| Ok(()))?;
    let what = lang.pick("proyecto creado", "project created");
    confirm(&format!("{what}: {}", project.path.display()), lang);
    Ok(())
}

pub fn info(project: &Project, lang: Lang) -> Result<(), Failure> {
    let store = project.open()?;
    let versions = store.list()?;
    let corpora: BTreeSet<&str> = versions.iter().map(|v| v.corpus.as_str()).collect();
    let composites = store.list_composites()?;
    let names: BTreeSet<&str> = composites.iter().map(|c| c.name.as_str()).collect();
    let externals = store.list_external()?;
    let outside: BTreeSet<&str> = externals.iter().map(|e| e.name.as_str()).collect();
    let mut out = std::io::stdout().lock();
    let path = lang.pick("proyecto", "project");
    let location = table::visible(&project.path.display().to_string());
    writeln!(out, "{path}: {location}")?;
    writeln!(out, "corpus: {}", corpora.len())?;
    let versioned = lang.pick("versiones de corpus", "corpus versions");
    writeln!(out, "{versioned}: {}", versions.len())?;
    let composed = lang.pick("compuestos", "composites");
    writeln!(out, "{composed}: {}", names.len())?;
    let external = lang.pick("estadísticas externas", "external statistics");
    writeln!(out, "{external}: {}", outside.len())?;
    let versioned = lang.pick(
        "versiones de estadística externa",
        "external statistics versions",
    );
    writeln!(out, "{versioned}: {}", externals.len())?;
    Ok(())
}

pub fn verify(project: &Project, lang: Lang) -> Result<(), Failure> {
    project.open()?.verify()?;
    let text = lang.pick(
        "proyecto comprobado: sin daños",
        "project verified: no damage",
    );
    Ok(writeln!(std::io::stdout(), "{text}")?)
}

pub fn backup(project: &Project, destination: &Path, lang: Lang) -> Result<(), Failure> {
    let store = project.open()?;
    crate::output::not_the_project(destination, &project.path, lang)?;
    let copied = store.back_up(destination);
    copied.map_err(|error| match error {
        StoreError::AlreadyExists | StoreError::Storage(_) => Failure::Project {
            path: destination.to_owned(),
            error,
        },
        other => other.into(),
    })?;
    let what = lang.pick("copia creada", "backup created");
    confirm(&format!("{what}: {}", destination.display()), lang);
    Ok(())
}
