//! Lo que un objetivo sabe de una familia.

use std::collections::BTreeMap;

use zka_core::statistics::{Family, Pattern};

use crate::fail::{Failure, MISSING};
use crate::number::Value;
use crate::project::Project;
use crate::text::{self, Lang};

/// Un corpus cargado.
pub struct Source {
    /// Nombre y versión.
    pub label: String,
    profile: zka_core::profile::CorpusProfile,
}

/// Un patrón en una familia.
#[derive(Debug, Clone, Copy)]
pub struct Stat {
    /// Sin conteo en las mezclas.
    pub count: Option<u64>,
    pub share: Value,
    pub per_grapheme: Value,
}

pub struct Distribution {
    pub windows: Option<u64>,
    /// Los observados; sin ventanas no hay ninguno.
    pub patterns: BTreeMap<Pattern, Stat>,
    /// Lo que vale un patrón no observado; `None` sin ventanas.
    pub zero: Option<Stat>,
}

impl Source {
    pub fn load(project: &Project, written: &str) -> Result<Self, Failure> {
        let (store, entry) = project.corpus(written)?;
        Ok(Self {
            label: format!("{}@{}", entry.corpus, entry.version),
            profile: store.load(&entry.corpus, entry.version)?,
        })
    }

    pub fn distribution(&self, family: Family, lang: Lang) -> Result<Distribution, Failure> {
        let counts = self.profile.counts();
        let counted = counts.family(family).ok_or_else(|| {
            let what = lang.pick("familia no contada", "family not counted");
            let message = format!("{what}: {} ({})", text::family(family), self.label);
            Failure::new(MISSING, message)
        })?;
        let windows = counted.windows();
        let stat = |count: u64| Stat {
            count: Some(count),
            share: Value::Exact(count.into(), windows.into()),
            per_grapheme: Value::Exact(count.into(), counts.graphemes().into()),
        };
        let patterns = counted.patterns().iter();
        Ok(Distribution {
            windows: Some(windows),
            patterns: patterns
                .map(|(p, &count)| (p.clone(), stat(count)))
                .collect(),
            zero: (windows > 0).then(|| stat(0)),
        })
    }
}
