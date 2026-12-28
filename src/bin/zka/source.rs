//! Un objetivo cargado y lo que sabe de una familia.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use zka_core::composite::{Composite, FamilyRates, PatternRates};
use zka_core::corpus::Profile;
use zka_core::profile::CorpusProfile;
use zka_core::statistics::{Family, FamilyCounts, Pattern};

use crate::fail::{Failure, MISSING};
use crate::number::{self, Value};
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

/// Lo que se guarda de cada fila mientras se ordena, que es poco: puede haber
/// millones.
#[derive(Debug, Clone, Copy)]
pub enum Raw {
    Count(u64),
    Rates {
        share: f64,
        per_grapheme: f64,
        /// La cuota con las cifras con que se ordena.
        order: f64,
    },
}

impl Raw {
    fn rates(share: f64, per_grapheme: f64) -> Self {
        let order = number::significant(share);
        Self::Rates {
            share,
            per_grapheme,
            order,
        }
    }

    /// Orden por cuota de la familia de dos filas de una misma distribución.
    pub fn order(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Count(one), Self::Count(other)) => one.cmp(other),
            (Self::Rates { order: one, .. }, Self::Rates { order: other, .. }) => {
                one.total_cmp(other)
            }
            _ => Ordering::Equal,
        }
    }
}

/// Una familia de un objetivo. Los patrones no se copian: los conteos son los
/// del objetivo cargado y las tasas de una mezcla, las que da la biblioteca.
pub struct Distribution<'a> {
    pub windows: Option<u64>,
    graphemes: u64,
    counted: Option<&'a BTreeMap<Pattern, u64>>,
    mixed: BTreeMap<Pattern, PatternRates>,
    /// Lo que vale un patrón no observado; `None` sin ventanas.
    pub zero: Option<Raw>,
}

impl Distribution<'_> {
    /// Cuántos patrones distintos se observaron.
    pub fn len(&self) -> usize {
        self.counted.map_or(self.mixed.len(), BTreeMap::len)
    }

    /// Los observados; sin ventanas no hay ninguno.
    pub fn iter(&self) -> impl Iterator<Item = (&Pattern, Raw)> {
        let counted = self.counted.into_iter().flatten();
        let mixed = self.mixed.iter();
        let mixed = mixed.map(|(p, r)| (p, Raw::rates(r.share, r.per_grapheme)));
        counted
            .map(|(p, &count)| (p, Raw::Count(count)))
            .chain(mixed)
    }

    pub fn get(&self, pattern: &Pattern) -> Option<Raw> {
        let counted = || Some(Raw::Count(*self.counted?.get(pattern)?));
        let mixed = self.mixed.get(pattern);
        mixed
            .map(|r| Raw::rates(r.share, r.per_grapheme))
            .or_else(counted)
    }

    pub fn stat(&self, raw: Raw) -> Stat {
        match raw {
            Raw::Count(count) => {
                // Con un conteo que enseñar hay ventanas.
                let windows = self.windows.unwrap_or_default();
                Stat {
                    count: Some(count),
                    share: Value::Exact(count.into(), windows.into()),
                    per_grapheme: Value::Exact(count.into(), self.graphemes.into()),
                }
            }
            Raw::Rates {
                share,
                per_grapheme,
                ..
            } => Stat {
                count: None,
                share: Value::Float(share),
                per_grapheme: Value::Float(per_grapheme),
            },
        }
    }
}

impl Source {
    /// Las familias que se pueden pedir, en su orden.
    pub fn families(&self) -> Vec<Family> {
        match &self.data {
            Data::Corpus(profile) => profile.configuration().families.clone(),
            Data::Composite(composite) => {
                let members = composite.members().iter();
                let counted = members.flat_map(|member| {
                    &member.component().profile.configuration().families
                });
                let counted: BTreeSet<Family> = counted.copied().collect();
                counted
                    .into_iter()
                    .filter(|family| composite.lacking(*family).is_empty())
                    .collect()
            }
        }
    }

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

    pub fn distribution(&self, family: Family, lang: Lang) -> Result<Distribution<'_>, Failure> {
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
fn exact(counted: &FamilyCounts, graphemes: u64) -> Distribution<'_> {
    let windows = counted.windows();
    Distribution {
        windows: Some(windows),
        graphemes,
        counted: Some(counted.patterns()),
        mixed: BTreeMap::new(),
        zero: (windows > 0).then_some(Raw::Count(0)),
    }
}

/// La distribución de una mezcla: tasas sin conteos.
fn mixed(family: FamilyRates) -> Distribution<'static> {
    Distribution {
        windows: None,
        graphemes: 0,
        counted: None,
        zero: (family.windows_per_grapheme > 0.0).then(|| Raw::rates(0.0, 0.0)),
        mixed: family.patterns,
    }
}
