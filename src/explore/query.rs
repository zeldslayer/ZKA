//! Qué filas se piden de una familia: filtros, orden y tramo.

use std::cmp::Ordering;
use std::num::NonZeroUsize;

use crate::corpus::{process, Document, Profile};
use crate::import::is_invisible;
use crate::statistics::{Family, Pattern};

use super::source::{Distribution, Raw};

/// Una consulta. Se crea con [`Query::new`] y se cambian sus campos.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Query {
    /// La familia.
    pub family: Family,
    /// El patrón entero que se busca.
    pub pattern: Option<Pattern>,
    /// Solo patrones que contienen ese grafema.
    pub contains: Option<String>,
    /// Solo patrones con esos grafemas, seguidos.
    pub within: Option<Pattern>,
    /// Solo patrones con algún carácter invisible.
    pub invisible: bool,
    /// Se ordena por patrón y no por el valor.
    pub by_pattern: bool,
    /// Por valor, de menor a mayor.
    pub ascending: bool,
    /// Filas que se muestran como mucho; 0 es todas.
    pub limit: usize,
    /// Filas que se saltan antes.
    pub offset: usize,
}

impl Query {
    /// Todas las filas de la familia, de mayor a menor porcentaje.
    pub fn new(family: Family) -> Self {
        Self {
            family,
            pattern: None,
            contains: None,
            within: None,
            invisible: false,
            by_pattern: false,
            ascending: false,
            limit: 0,
            offset: 0,
        }
    }

    /// Los patrones que cumplen los filtros, en orden.
    pub fn rows<'a>(&'a self, distribution: &'a Distribution) -> Vec<(&'a Pattern, Raw)> {
        let mut rows: Vec<(&Pattern, Raw)> = Vec::new();
        match &self.pattern {
            // Uno solo, observado o no; sin ventanas, ninguno.
            Some(wanted) => {
                let found = distribution.get(wanted).or(distribution.zero);
                rows.extend(found.map(|raw| (wanted, raw)));
            }
            None => {
                rows.reserve(distribution.len());
                rows.extend(distribution.iter());
            }
        }
        rows.retain(|(pattern, _)| self.accepts(pattern));
        self.sort(&mut rows, Raw::order);
        rows
    }

    /// El patrón pasa los filtros de contenido.
    pub(super) fn accepts(&self, pattern: &Pattern) -> bool {
        let contains = self.contains.as_ref();
        let visible = || !pattern.iter().any(|g| g.chars().any(is_invisible));
        let within = |wanted: &Pattern| {
            let size = wanted.len().max(1);
            wanted.is_empty()
                || pattern
                    .windows(size)
                    .any(|found| found == wanted.as_slice())
        };
        contains.is_none_or(|wanted| pattern.contains(wanted))
            && self.within.as_ref().is_none_or(within)
            && !(self.invisible && visible())
    }

    /// Ordena por valor, de mayor a menor salvo `--ascending`, y los empates por
    /// patrón. Por patrón, siempre ascendente.
    pub(super) fn sort<T>(&self, rows: &mut [(&Pattern, T)], value: impl Fn(&T, &T) -> Ordering) {
        // Los patrones son distintos: el orden es total y no hace falta que sea
        // estable, que pediría más memoria.
        rows.sort_unstable_by(|one, other| {
            let order = match (self.by_pattern, self.ascending) {
                (true, _) => Ordering::Equal,
                (false, true) => value(&one.1, &other.1),
                (false, false) => value(&other.1, &one.1),
            };
            order.then_with(|| one.0.cmp(other.0))
        });
    }

    /// Las filas pedidas de las que hay.
    pub fn page<'a, T>(&self, rows: &'a [T]) -> &'a [T] {
        let rest = rows.get(self.offset..).unwrap_or_default();
        match self.limit {
            0 => rest,
            limit => &rest[..limit.min(rest.len())],
        }
    }
}

/// `n1`, `n2`, `n3` o `sD`.
pub fn family(name: &str) -> Option<Family> {
    match name {
        "n1" => Some(Family::Unigrams),
        "n2" => Some(Family::Bigrams),
        "n3" => Some(Family::Trigrams),
        _ => {
            let between = name.strip_prefix('s')?;
            let digits = between.bytes().all(|byte| byte.is_ascii_digit());
            let between: NonZeroUsize = digits.then(|| between.parse().ok())??;
            Some(Family::Skipgrams(between))
        }
    }
}

/// Un nombre nuevo que, escrito en una orden, se leería como otra cosa: acaba en
/// `@` y cifras o empieza por `compose:`, `corpus:` o `external:`.
pub fn reads_as_target(name: &str) -> bool {
    let prefixes = ["compose:", "corpus:", "external:"];
    let prefixed = prefixes.iter().any(|prefix| name.starts_with(prefix));
    let versioned = name.rsplit_once('@').is_some_and(|(_, version)| {
        !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_digit())
    });
    prefixed || versioned
}

/// Las cifras de `U+0020`.
fn code_digits(word: &str) -> Option<&str> {
    let digits = word.strip_prefix("U+")?;
    let hex = (4..=6).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_hexdigit());
    hex.then_some(digits)
}

/// El argumento en NFC y dividido en grafemas; escrito entero como `U+0071
/// U+0020`, son puntos de código. `None` si alguno no es un carácter.
pub fn graphemes(written: &str) -> Option<Pattern> {
    let codes: Option<Vec<&str>> = written.split(' ').map(code_digits).collect();
    let literal = match codes {
        None => written.to_owned(),
        Some(codes) => codes
            .into_iter()
            .map(|digits| char::from_u32(u32::from_str_radix(digits, 16).ok()?))
            .collect::<Option<String>>()?,
    };
    let corpus = process(&[Document::from_segments([literal])], &Profile::default());
    Some(corpus.documents()[0].concat())
}
