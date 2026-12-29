//! Lo que se escribe en una orden convertido en un objetivo cargado.

use zka_core::explore::{Distribution, Kind, NotCounted, Source};
use zka_core::presentation::notes;
use zka_core::statistics::Family;

use crate::fail::{Failure, MISSING};
use crate::project::Project;
use crate::text::Lang;

pub fn load(project: &Project, written: &str) -> Result<Source, Failure> {
    let (store, kind, name, version) = if written.starts_with("external:") {
        let (store, entry) = project.external(written)?;
        (store, Kind::External, entry.name, entry.version)
    } else if written.starts_with("compose:") {
        let (store, entry) = project.composite(written)?;
        (store, Kind::Composite, entry.name, entry.version)
    } else {
        let (store, entry) = project.corpus(written)?;
        (store, Kind::Corpus, entry.corpus, entry.version)
    };
    Ok(Source::load(&store, kind, &name, version)?)
}

pub fn distribution(
    source: &Source,
    family: Family,
    lang: Lang,
) -> Result<Distribution<'_>, Failure> {
    let found = source.distribution(family);
    found.map_err(|missing| not_counted(&missing, lang))
}

pub fn not_counted(missing: &NotCounted, lang: Lang) -> Failure {
    Failure::new(MISSING, notes::not_counted(missing, lang))
}
