//! Un objetivo cargado y lo que sabe de una familia.

use std::collections::BTreeMap;

use zka_core::composite::{Composite, FamilyRates};
use zka_core::corpus::Profile;
use zka_core::profile::CorpusProfile;
use zka_core::statistics::{Family, FamilyCounts, Pattern};

use crate::fail::{Failure, MISSING};
use crate::number::Value;
use crate::project::Project;
use crate::table;
use crate::text::{self, Lang};

/// Un corpus o un compuesto cargado.
pub struct Source {
    /// Como se escribe en las órdenes, con su versión.
    pub label: String,
    pub data: Data,
}

pub enum Data {
    Corpus(Box<CorpusProfile>),
    Composite(Composite),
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
        if written.starts_with("compose:") {
            let (store, entry) = project.composite(written)?;
            return Ok(Self {
                label: table::visible(&format!("compose:{}@{}", entry.name, entry.version)),
                data: Data::Composite(store.load_composite(&entry.name, entry.version)?),
            });
        }
        let (store, entry) = project.corpus(written)?;
        let profile = store.load(&entry.corpus, entry.version)?;
        Ok(Self {
            label: table::visible(&format!("{}@{}", entry.corpus, entry.version)),
            data: Data::Corpus(Box::new(profile)),
        })
    }

    /// Las reglas con que se procesó lo que interviene.
    pub fn rules(&self) -> Vec<&Profile> {
        match &self.data {
            Data::Corpus(profile) => vec![&profile.configuration().processing],
            Data::Composite(composite) => composite
                .members()
                .iter()
                .filter(|member| match member.given() {
                    Some(weight) => weight > 0.0,
                    None => member.component().profile.counts().graphemes() > 0,
                })
                .map(|member| &member.component().profile.configuration().processing)
                .collect(),
        }
    }

    pub fn distribution(&self, family: Family, lang: Lang) -> Result<Distribution, Failure> {
        let missing = |lacking: Vec<String>| {
            let what = lang.pick("familia no contada", "family not counted");
            let message = format!("{what}: {} ({})", text::family(family), lacking.join(", "));
            Failure::new(MISSING, message)
        };
        let counts = match &self.data {
            Data::Corpus(profile) => profile.counts(),
            Data::Composite(composite) => {
                let lacking = composite.lacking(family);
                if !lacking.is_empty() {
                    return Err(missing(lacking.into_iter().map(text::reference).collect()));
                }
                match composite.counts() {
                    Some(counts) => counts,
                    None => {
                        let rates = composite.family(family);
                        return rates
                            .map(mixed)
                            .map_err(|_| missing(vec![self.label.clone()]));
                    }
                }
            }
        };
        let counted = counts.family(family);
        let counted = counted.ok_or_else(|| missing(vec![self.label.clone()]))?;
        Ok(exact(counted, counts.graphemes()))
    }
}

/// La distribución de unos conteos.
fn exact(counted: &FamilyCounts, graphemes: u64) -> Distribution {
    let windows = counted.windows();
    let stat = |count: u64| Stat {
        count: Some(count),
        share: Value::Exact(count.into(), windows.into()),
        per_grapheme: Value::Exact(count.into(), graphemes.into()),
    };
    let patterns = counted.patterns().iter();
    Distribution {
        windows: Some(windows),
        patterns: patterns
            .map(|(p, &count)| (p.clone(), stat(count)))
            .collect(),
        zero: (windows > 0).then(|| stat(0)),
    }
}

/// La distribución de una mezcla: tasas sin conteos.
fn mixed(family: FamilyRates) -> Distribution {
    let stat = |share, per_grapheme| Stat {
        count: None,
        share: Value::Float(share),
        per_grapheme: Value::Float(per_grapheme),
    };
    let patterns = family.patterns.into_iter();
    Distribution {
        windows: None,
        patterns: patterns
            .map(|(pattern, rates)| (pattern, stat(rates.share, rates.per_grapheme)))
            .collect(),
        zero: (family.windows_per_grapheme > 0.0).then(|| stat(0.0, 0.0)),
    }
}
