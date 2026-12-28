//! Estadística externa (Q52): tablas ajenas de frecuencias, con conteos o
//! porcentajes. No es un corpus: no tiene documentos, particiones ni
//! incertidumbre, y lo que la tabla no trae es «no disponible», no cero. Su
//! contrato está en `docs/U7.md`.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use crate::statistics::{Family, Pattern};

mod read;

pub use read::{read, read_with_header, Kind, Problem, Read, ReadError, ReadOptions};

/// Decimales que admite un porcentaje.
const DECIMALS: u32 = 18;
/// Un 1 % en unidades de 10⁻¹⁸.
const ONE_PERCENT: u128 = 10u128.pow(DECIMALS);
/// El 100 % en las mismas unidades: el denominador de un porcentaje.
const WHOLE: u128 = 100 * ONE_PERCENT;

/// Qué dan las filas de una tabla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Values {
    /// Conteos enteros.
    Counts {
        /// El denominador que declara quien importa; si no, la suma.
        total: Option<u64>,
    },
    /// Porcentajes de 0 a 100.
    Percentages,
}

/// Un porcentaje de 0 a 100 como decimal exacto, de hasta 18 decimales.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percent {
    /// En unidades de 10⁻¹⁸.
    units: u128,
    /// Decimales con que se escribió, de los que sale su redondeo posible.
    written: u32,
}

/// No es un decimal de 0 a 100, sin signo ni exponente, con punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PercentError {
    /// No tiene la forma de un decimal.
    NotANumber,
    /// Es mayor que 100.
    Above100,
    /// Tiene más de 18 decimales.
    TooManyDecimals,
}

impl FromStr for Percent {
    type Err = PercentError;

    fn from_str(text: &str) -> Result<Self, PercentError> {
        let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        let (whole, fraction) = match text.split_once('.') {
            Some((whole, fraction)) if digits(fraction) => (whole, fraction),
            Some(_) => return Err(PercentError::NotANumber),
            None => (text, ""),
        };
        if !digits(whole) {
            return Err(PercentError::NotANumber);
        }
        let written = u32::try_from(fraction.len()).unwrap_or(u32::MAX);
        if written > DECIMALS {
            return Err(PercentError::TooManyDecimals);
        }
        let whole: u128 = whole.parse().map_err(|_| PercentError::Above100)?;
        let fraction = format!("{fraction:0<18}")
            .parse::<u128>()
            .map_err(|_| PercentError::NotANumber)?;
        let units = whole
            .checked_mul(ONE_PERCENT)
            .and_then(|whole| whole.checked_add(fraction))
            .filter(|units| *units <= WHOLE)
            .ok_or(PercentError::Above100)?;
        Ok(Self { units, written })
    }
}

/// La forma canónica: la más corta, con punto y sin ceros de sobra.
impl fmt::Display for Percent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.units / ONE_PERCENT)?;
        let fraction = format!("{:018}", self.units % ONE_PERCENT);
        match fraction.trim_end_matches('0') {
            "" => Ok(()),
            fraction => write!(f, ".{fraction}"),
        }
    }
}

/// Por qué unas filas no forman una tabla, o unas tablas un perfil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TableError {
    /// El patrón no tiene los grafemas de su familia.
    WrongLength {
        /// Los de la familia.
        expected: usize,
        /// Los del patrón.
        found: usize,
    },
    /// Algún elemento del patrón no es un solo grafema en NFC.
    NotAGrapheme,
    /// El patrón ya estaba.
    Repeated,
    /// El total declarado es menor que la suma de los conteos.
    TotalBelowSum {
        /// El declarado.
        total: u64,
    },
    /// Una tabla completa declara un total que no es la suma.
    TotalNotSum {
        /// El declarado.
        total: u64,
        /// La suma de los conteos.
        sum: u64,
    },
    /// La suma de los conteos no cabe en 64 bits.
    Overflow,
    /// Los porcentajes suman más de 100 y del redondeo posible.
    SumOver100,
    /// Un valor de la otra clase que la tabla.
    WrongKind,
    /// La tabla no tiene filas, o el perfil no tiene tablas.
    NoRows,
    /// Dos tablas de la misma familia.
    RepeatedFamily(Family),
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongLength { expected, found } => {
                write!(f, "el patrón tiene {found} grafemas y no {expected}")
            }
            Self::NotAGrapheme => f.write_str("un elemento del patrón no es un grafema en NFC"),
            Self::Repeated => f.write_str("patrón repetido"),
            Self::TotalBelowSum { total } => {
                write!(f, "el total {total} es menor que la suma de los conteos")
            }
            Self::TotalNotSum { total, sum } => write!(
                f,
                "la tabla es completa y el total {total} no es la suma, {sum}"
            ),
            Self::Overflow => f.write_str("la suma de los conteos no cabe en 64 bits"),
            Self::SumOver100 => f.write_str("los porcentajes suman más de 100"),
            Self::WrongKind => f.write_str("un valor no es de la clase de la tabla"),
            Self::NoRows => f.write_str("no hay ninguna fila"),
            Self::RepeatedFamily(_) => f.write_str("hay dos tablas de la misma familia"),
        }
    }
}

impl std::error::Error for TableError {}

/// Las frecuencias de los patrones de una familia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    family: Family,
    values: Values,
    complete: bool,
    /// Conteos, o porcentajes en unidades de 10⁻¹⁸.
    rows: BTreeMap<Pattern, u128>,
    sum: u128,
}

impl Table {
    /// La familia de sus patrones.
    pub fn family(&self) -> Family {
        self.family
    }

    /// Qué dan sus filas.
    pub fn values(&self) -> Values {
        self.values
    }

    /// Quien importó declaró que un patrón ausente vale 0.
    pub fn complete(&self) -> bool {
        self.complete
    }

    /// Patrones listados.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// No tiene filas, lo que ninguna tabla formada cumple.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Los patrones en orden, con su conteo o su porcentaje en unidades de
    /// 10⁻¹⁸.
    pub fn rows(&self) -> &BTreeMap<Pattern, u128> {
        &self.rows
    }

    /// El porcentaje de una fila, en su forma canónica.
    pub fn percent_of(units: u128) -> Percent {
        // Los decimales de la forma canónica: de ellos sale el redondeo.
        let (mut written, mut rest) = (DECIMALS, units % ONE_PERCENT);
        while written > 0 && rest % 10 == 0 {
            written -= 1;
            rest /= 10;
        }
        Percent { units, written }
    }

    /// Entre qué se divide el valor de una fila; `None` si es cero.
    pub fn denominator(&self) -> Option<u128> {
        let denominator = match self.values {
            Values::Counts { total } => total.map_or(self.sum, u128::from),
            Values::Percentages => WHOLE,
        };
        Some(denominator).filter(|denominator| *denominator > 0)
    }

    /// La fracción de un patrón; `None` si no está disponible.
    pub fn fraction(&self, pattern: &Pattern) -> Option<(u128, u128)> {
        let value = self.rows.get(pattern).copied();
        let value = value.or_else(|| self.complete.then_some(0))?;
        Some((value, self.denominator()?))
    }

    /// Qué parte del total es lo listado; `None` si no se sabe.
    pub fn coverage(&self) -> Option<(u128, u128)> {
        if self.of_listed() {
            return None;
        }
        Some((self.sum, self.denominator()?))
    }

    /// Sus fracciones son de lo listado, porque no se sabe cuánto falta.
    pub fn of_listed(&self) -> bool {
        matches!(self.values, Values::Counts { total: None }) && !self.complete
    }
}

/// Una tabla fila a fila, para que un fallo se pueda situar.
#[derive(Debug)]
pub struct TableBuilder {
    family: Family,
    values: Values,
    rows: BTreeMap<Pattern, u128>,
    sum: u128,
    /// Suma, por fila, de la unidad de su último decimal.
    slack: u128,
}

impl TableBuilder {
    /// Una tabla sin filas.
    pub fn new(family: Family, values: Values) -> Self {
        Self {
            family,
            values,
            rows: BTreeMap::new(),
            sum: 0,
            slack: 0,
        }
    }

    /// Añade el conteo de un patrón.
    pub fn count(&mut self, pattern: Pattern, count: u64) -> Result<(), TableError> {
        let Values::Counts { total } = self.values else {
            return Err(TableError::WrongKind);
        };
        self.check(&pattern)?;
        let sum = self.sum + u128::from(count);
        if let Some(total) = total.filter(|total| sum > u128::from(*total)) {
            return Err(TableError::TotalBelowSum { total });
        }
        if sum > u128::from(u64::MAX) {
            return Err(TableError::Overflow);
        }
        self.sum = sum;
        self.rows.insert(pattern, count.into());
        Ok(())
    }

    /// Añade el porcentaje de un patrón.
    pub fn percent(&mut self, pattern: Pattern, percent: Percent) -> Result<(), TableError> {
        if self.values != Values::Percentages {
            return Err(TableError::WrongKind);
        }
        self.check(&pattern)?;
        // Cada valor es como mucho 10²⁰: no desborda con las filas que caben.
        self.sum = self.sum.saturating_add(percent.units);
        let unit = 10u128.pow(DECIMALS - percent.written);
        self.slack = self.slack.saturating_add(unit);
        self.rows.insert(pattern, percent.units);
        Ok(())
    }

    fn check(&self, pattern: &Pattern) -> Result<(), TableError> {
        let expected = self.family.pattern_length();
        if pattern.len() != expected {
            let found = pattern.len();
            return Err(TableError::WrongLength { expected, found });
        }
        let one = |grapheme: &String| {
            grapheme.graphemes(true).count() == 1 && grapheme.nfc().eq(grapheme.chars())
        };
        if !pattern.iter().all(one) {
            return Err(TableError::NotAGrapheme);
        }
        if self.rows.contains_key(pattern) {
            return Err(TableError::Repeated);
        }
        Ok(())
    }

    /// La tabla, si sus sumas se sostienen.
    pub fn finish(self, complete: bool) -> Result<Table, TableError> {
        if self.rows.is_empty() {
            return Err(TableError::NoRows);
        }
        match self.values {
            Values::Counts { total: Some(total) } if complete => {
                // La suma ya cabe y no pasa del total.
                let sum = self.sum as u64;
                if sum != total {
                    return Err(TableError::TotalNotSum { total, sum });
                }
            }
            Values::Counts { .. } => {}
            Values::Percentages => {
                // Media unidad del último decimal por fila; todo por dos, para
                // que quede en enteros también con 18 decimales.
                if self.sum.saturating_mul(2) > (2 * WHOLE).saturating_add(self.slack) {
                    return Err(TableError::SumOver100);
                }
            }
        }
        Ok(Table {
            family: self.family,
            values: self.values,
            complete,
            rows: self.rows,
            sum: self.sum,
        })
    }
}

/// Una estadística externa: su procedencia y una tabla por familia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalProfile {
    source: Option<String>,
    /// Por familia, en orden.
    tables: Vec<Table>,
}

impl ExternalProfile {
    /// Forma el perfil. Una procedencia vacía es ninguna.
    pub fn new(source: Option<String>, mut tables: Vec<Table>) -> Result<Self, TableError> {
        if tables.is_empty() {
            return Err(TableError::NoRows);
        }
        tables.sort_by_key(Table::family);
        let repeated = tables
            .windows(2)
            .find(|pair| pair[0].family == pair[1].family);
        if let Some(pair) = repeated {
            return Err(TableError::RepeatedFamily(pair[0].family));
        }
        let source = source.filter(|source| !source.is_empty());
        Ok(Self { source, tables })
    }

    /// Autor, dirección o licencia, si se dijo.
    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
    }

    /// Las tablas, por familia.
    pub fn tables(&self) -> &[Table] {
        &self.tables
    }

    /// La de esa familia.
    pub fn table(&self, family: Family) -> Option<&Table> {
        self.tables.iter().find(|table| table.family == family)
    }
}
