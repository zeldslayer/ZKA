//! Un objetivo cargado y lo que sabe de una familia.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use crate::composite::{Composite, FamilyRates, PatternRates};
use crate::corpus::Profile;
use crate::external::{ExternalProfile, Table, Values};
use crate::presentation::foreign::{reference, visible};
use crate::presentation::number::{self, Value};
use crate::presentation::Text;
use crate::profile::CorpusProfile;
use crate::statistics::{Family, FamilyCounts, Pattern};
use crate::store::{Store, StoreError};

use super::listing::Listing;

/// Qué clase de cosa con nombre se carga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Un corpus.
    Corpus,
    /// Un compuesto: mezcla o suma.
    Composite,
    /// Una tabla de frecuencias ajena.
    External,
}

/// A un objetivo, o a alguno de sus componentes, le falta esa familia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotCounted {
    /// La familia pedida.
    pub family: Family,
    /// A quién le falta, con su versión y ya escrito a la vista.
    pub lacking: Vec<String>,
}

/// Un corpus, un compuesto o una estadística externa cargados.
pub struct Source {
    /// Como se escribe en las órdenes, con su versión.
    pub label: String,
    /// Lo cargado.
    pub data: Data,
}

/// Lo que se ha cargado del almacén.
pub enum Data {
    /// Un corpus.
    Corpus(Box<CorpusProfile>),
    /// Un compuesto.
    Composite(Composite),
    /// Una tabla ajena.
    External(ExternalProfile),
}

/// Un patrón en una familia.
#[derive(Debug, Clone, Copy)]
pub struct Stat {
    /// Sin conteo en las mezclas ni en los porcentajes externos.
    pub count: Option<u64>,
    /// `None` si no está disponible, como lo ausente de una tabla externa.
    pub share: Option<Value>,
    /// Cuántas veces por grafema de texto; `None` si no se sabe.
    pub per_grapheme: Option<Value>,
}

/// El 1 % de una tabla externa: sus porcentajes van en unidades de 10⁻¹⁸.
const PERCENT_DECIMALS: u32 = 18;

/// Cómo se leen los valores de una tabla externa.
#[derive(Debug, Clone, Copy)]
struct Scale {
    counts: bool,
    denominator: Option<u128>,
    /// Es la de grafemas sueltos.
    single: bool,
}

/// Lo que se guarda de cada fila mientras se ordena, que es poco: puede haber
/// millones.
#[derive(Debug, Clone, Copy)]
pub enum Raw {
    /// El conteo de un corpus o de una suma.
    Count(u64),
    /// El valor de una tabla externa: su conteo o su porcentaje.
    Listed(u128),
    /// Lo que no trae una tabla externa que no es completa.
    Unknown,
    /// Las tasas de una mezcla.
    Rates {
        /// La cuota de la familia.
        share: f64,
        /// Por grafema de texto.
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
    /// Las ventanas de la familia; `None` si no se saben.
    pub windows: Option<u64>,
    graphemes: u64,
    counted: Option<&'a BTreeMap<Pattern, u64>>,
    listed: Option<&'a Table>,
    /// Lo que las cifras necesitan de esa tabla.
    scale: Option<Scale>,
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

    /// Una copia propia, ordenada por patrón y con acceso por posición, que no
    /// depende de lo cargado.
    pub fn listing(&self) -> Listing {
        let mut rows = Vec::with_capacity(self.len());
        rows.extend(self.iter().map(|(pattern, raw)| (pattern.clone(), raw)));
        let figures = Distribution {
            windows: self.windows,
            graphemes: self.graphemes,
            counted: None,
            listed: None,
            scale: self.scale,
            decimals: self.decimals,
            mixed: BTreeMap::new(),
            zero: self.zero,
        };
        Listing::new(figures, rows)
    }

    /// Cuántos patrones distintos se observaron.
    pub fn len(&self) -> usize {
        let listed = self.listed.map(Table::len);
        let counted = self.counted.map(BTreeMap::len);
        listed.or(counted).unwrap_or(self.mixed.len())
    }

    /// No se observó ningún patrón.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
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

    /// Lo observado de un patrón; `None` si no está.
    pub fn get(&self, pattern: &Pattern) -> Option<Raw> {
        let counted = || Some(Raw::Count(*self.counted?.get(pattern)?));
        let listed = || Some(Raw::Listed(*self.listed?.rows().get(pattern)?));
        let mixed = self.mixed.get(pattern);
        mixed
            .map(|r| Raw::rates(r.share, r.per_grapheme))
            .or_else(counted)
            .or_else(listed)
    }

    /// Las cifras de una fila de esta distribución.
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
                let denominator = self.scale.and_then(|scale| scale.denominator);
                let share = denominator.map(|whole| Value::Exact(value, whole));
                // Sin grafemas, «por 100» solo se sabe en los sueltos.
                let single = self.scale.is_some_and(|scale| scale.single);
                Stat {
                    count: self.scale.filter(|s| s.counts).map(|_| value as u64),
                    share,
                    per_grapheme: share.filter(|_| single),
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

    /// Carga del almacén ya abierto la versión pedida, por su nombre exacto.
    pub fn load(store: &Store, kind: Kind, name: &str, version: u32) -> Result<Self, StoreError> {
        let (label, data) = match kind {
            Kind::External => (
                format!("external:{name}@{version}"),
                Data::External(store.load_external(name, version)?),
            ),
            Kind::Composite => (
                format!("compose:{name}@{version}"),
                Data::Composite(store.load_composite(name, version)?),
            ),
            Kind::Corpus => (
                format!("{name}@{version}"),
                Data::Corpus(Box::new(store.load(name, version)?)),
            ),
        };
        Ok(Self {
            label: visible(&label),
            data,
        })
    }

    /// Las reglas con que se procesó lo que interviene.
    pub fn rules(&self) -> Vec<&Profile> {
        match &self.data {
            Data::Corpus(profile) => Text::Corpus(profile).rules(),
            Data::Composite(composite) => Text::Composite(composite).rules(),
            // Una tabla ajena no dice con qué reglas se hizo.
            Data::External(_) => Vec::new(),
        }
    }

    /// Una familia del objetivo, o a quién le falta.
    pub fn distribution(&self, family: Family) -> Result<Distribution<'_>, NotCounted> {
        let missing = |lacking: Vec<String>| NotCounted { family, lacking };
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
                    return Err(missing(lacking.into_iter().map(reference).collect()));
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
        scale: None,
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
        scale: None,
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
        scale: Some(Scale {
            counts: matches!(table.values(), Values::Counts { .. }),
            denominator: table.denominator(),
            single: table.family() == Family::Unigrams,
        }),
        decimals,
        mixed: BTreeMap::new(),
        zero: Some(if table.complete() {
            Raw::Listed(0)
        } else {
            Raw::Unknown
        }),
    }
}
