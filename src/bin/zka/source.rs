//! Un objetivo cargado y lo que sabe de una familia.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use zka_core::composite::{Composite, FamilyRates, PatternRates};
use zka_core::corpus::Profile;
use zka_core::external::{ExternalProfile, Table, Values};
use zka_core::profile::CorpusProfile;
use zka_core::statistics::{Family, FamilyCounts, Pattern};

use crate::fail::{Failure, MISSING};
use crate::number::{self, Format, Value};
use crate::project::Project;
use crate::table;
use crate::text::{self, Lang};

/// Un corpus, un compuesto o una estadística externa cargados.
pub struct Source {
    /// Como se escribe en las órdenes, con su versión.
    pub label: String,
    pub data: Data,
}

pub enum Data {
    Corpus(Box<CorpusProfile>),
    Composite(Composite),
    External(ExternalProfile),
}

/// Un patrón en una familia.
#[derive(Debug, Clone, Copy)]
pub struct Stat {
    /// Sin conteo en las mezclas ni en los porcentajes externos.
    pub count: Option<u64>,
    /// `None` si no está disponible, como lo ausente de una tabla externa.
    pub share: Option<Value>,
    pub per_grapheme: Option<Value>,
}

/// El 1 % de una tabla externa: sus porcentajes van en unidades de 10⁻¹⁸.
const PERCENT_DECIMALS: u32 = 18;

/// Lo que se guarda de cada fila mientras se ordena, que es poco: puede haber
/// millones.
#[derive(Debug, Clone, Copy)]
pub enum Raw {
    Count(u64),
    /// El valor de una tabla externa: su conteo o su porcentaje.
    Listed(u128),
    /// Lo que no trae una tabla externa que no es completa.
    Unknown,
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
            (Self::Listed(one), Self::Listed(other)) => one.cmp(other),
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
    listed: Option<&'a Table>,
    /// Los decimales que usa una tabla de porcentajes.
    decimals: Option<u32>,
    mixed: BTreeMap<Pattern, PatternRates>,
    /// Lo que vale un patrón no listado; `None` sin ventanas.
    pub zero: Option<Raw>,
}

impl Distribution<'_> {
    /// La cuota como cociente de enteros tan pequeños como se pueda, si lo
    /// tiene: la de un conteo tal cual, y la de un porcentaje con los decimales
    /// que usa su tabla. Las de una mezcla no lo tienen.
    pub fn fraction(&self, stat: Stat) -> Option<(u128, u128)> {
        let Some(Value::Exact(value, whole)) = stat.share else {
            return None;
        };
        match self.decimals {
            Some(decimals) => {
                let unit = 10u128.pow(PERCENT_DECIMALS - decimals);
                Some((value / unit, 100 * 10u128.pow(decimals)))
            }
            None => stat.count.map(|_| (value, whole)),
        }
    }

    /// Cuántos patrones distintos se observaron.
    pub fn len(&self) -> usize {
        let listed = self.listed.map(Table::len);
        let counted = self.counted.map(BTreeMap::len);
        listed.or(counted).unwrap_or(self.mixed.len())
    }

    /// Los observados; sin ventanas no hay ninguno.
    pub fn iter(&self) -> impl Iterator<Item = (&Pattern, Raw)> {
        let counted = self.counted.into_iter().flatten();
        let listed = self.listed.into_iter().flat_map(Table::rows);
        let mixed = self.mixed.iter();
        let mixed = mixed.map(|(p, r)| (p, Raw::rates(r.share, r.per_grapheme)));
        counted
            .map(|(p, &count)| (p, Raw::Count(count)))
            .chain(listed.map(|(p, &value)| (p, Raw::Listed(value))))
            .chain(mixed)
    }

    pub fn get(&self, pattern: &Pattern) -> Option<Raw> {
        let counted = || Some(Raw::Count(*self.counted?.get(pattern)?));
        let listed = || Some(Raw::Listed(*self.listed?.rows().get(pattern)?));
        let mixed = self.mixed.get(pattern);
        mixed
            .map(|r| Raw::rates(r.share, r.per_grapheme))
            .or_else(counted)
            .or_else(listed)
    }

    pub fn stat(&self, raw: Raw) -> Stat {
        match raw {
            Raw::Count(count) => {
                // Con un conteo que enseñar hay ventanas.
                let windows = self.windows.unwrap_or_default();
                Stat {
                    count: Some(count),
                    share: Some(Value::Exact(count.into(), windows.into())),
                    per_grapheme: Some(Value::Exact(count.into(), self.graphemes.into())),
                }
            }
            Raw::Listed(value) => {
                let counts = |table: &&Table| matches!(table.values(), Values::Counts { .. });
                let denominator = self.listed.and_then(Table::denominator);
                let share = denominator.map(|whole| Value::Exact(value, whole));
                // Sin grafemas, «por 100» solo se sabe en los sueltos.
                let single = |table: &Table| table.family() == Family::Unigrams;
                Stat {
                    count: self.listed.filter(counts).map(|_| value as u64),
                    share,
                    per_grapheme: share.filter(|_| self.listed.is_some_and(single)),
                }
            }
            Raw::Unknown => Stat {
                count: None,
                share: None,
                per_grapheme: None,
            },
            Raw::Rates {
                share,
                per_grapheme,
                ..
            } => Stat {
                count: None,
                share: Some(Value::Float(share)),
                per_grapheme: Some(Value::Float(per_grapheme)),
            },
        }
    }
}

/// Qué parte del total lista una tabla externa; se dice siempre que se muestran
/// sus porcentajes.
pub fn coverage(table: &Table, format: Format, lang: Lang) -> String {
    let what = lang.pick("cobertura", "coverage");
    let found = match table.coverage() {
        Some((listed, whole)) => {
            let percent = format.percent(Value::Exact(listed, whole));
            lang.pick(format!("{percent} %"), format!("{percent}%"))
        }
        None if table.of_listed() => lang
            .pick(
                "desconocida (los porcentajes son de lo listado)",
                "unknown (percentages are of what is listed)",
            )
            .to_owned(),
        None => lang.pick("no disponible", "not available").to_owned(),
    };
    format!("{what}: {found}")
}

impl Source {
    /// Las familias que se pueden pedir, en su orden.
    pub fn families(&self) -> Vec<Family> {
        match &self.data {
            Data::Corpus(profile) => profile.configuration().families.clone(),
            Data::Composite(composite) => {
                let members = composite.members().iter();
                let counted =
                    members.flat_map(|member| &member.component().profile.configuration().families);
                let counted: BTreeSet<Family> = counted.copied().collect();
                counted
                    .into_iter()
                    .filter(|family| composite.lacking(*family).is_empty())
                    .collect()
            }
            Data::External(profile) => profile.tables().iter().map(Table::family).collect(),
        }
    }

    /// Lo que hay que decir junto a las cifras de esa familia de una tabla
    /// externa; nada de un corpus o un compuesto.
    pub fn external_note(&self, family: Family, format: Format, lang: Lang) -> Option<String> {
        let Data::External(profile) = &self.data else {
            return None;
        };
        let what = lang.pick("estadística externa", "external statistics");
        let coverage = coverage(profile.table(family)?, format, lang);
        Some(format!("{what} · {coverage}"))
    }

    pub fn load(project: &Project, written: &str) -> Result<Self, Failure> {
        if written.starts_with("external:") {
            let (store, entry) = project.external(written)?;
            let label = format!("external:{}@{}", entry.name, entry.version);
            return Ok(Self {
                label: table::visible(&label),
                data: Data::External(store.load_external(&entry.name, entry.version)?),
            });
        }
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
            // Una tabla ajena no dice con qué reglas se hizo.
            Data::External(_) => Vec::new(),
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
            Data::External(profile) => {
                let found = profile.table(family);
                return found
                    .map(listed)
                    .ok_or_else(|| missing(vec![self.label.clone()]));
            }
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
        listed: None,
        decimals: None,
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
        listed: None,
        decimals: None,
        zero: (family.windows_per_grapheme > 0.0).then(|| Raw::rates(0.0, 0.0)),
        mixed: family.patterns,
    }
}

/// La distribución de una tabla externa.
fn listed(table: &Table) -> Distribution<'_> {
    // Las ventanas solo se conocen con conteos: el total dicho, o la suma de
    // una tabla completa.
    let windows = match table.values() {
        Values::Counts { total } => total.or_else(|| {
            let sum = table.complete().then(|| table.denominator().unwrap_or(0));
            sum.and_then(|sum| u64::try_from(sum).ok())
        }),
        Values::Percentages => None,
    };
    let decimals = (table.values() == Values::Percentages).then(|| {
        table.rows().values().fold(0, |mut decimals, units| {
            while units % 10u128.pow(PERCENT_DECIMALS - decimals) != 0 {
                decimals += 1;
            }
            decimals
        })
    });
    Distribution {
        windows,
        graphemes: 0,
        counted: None,
        listed: Some(table),
        decimals,
        mixed: BTreeMap::new(),
        zero: Some(if table.complete() {
            Raw::Listed(0)
        } else {
            Raw::Unknown
        }),
    }
}
