//! Las opciones de estadística: familia, filtros, orden y formato.

use std::cmp::Ordering;
use std::num::NonZeroUsize;

use zka_core::corpus::{process, Document, Profile};
use zka_core::import::is_invisible;
use zka_core::statistics::{Family, Pattern};

use crate::args::Args;
use crate::fail::Failure;
use crate::number::Format;
use crate::table;
use crate::text::{self, Lang};

pub struct Query {
    pub family: Family,
    /// El patrón entero que se busca.
    pub pattern: Option<Pattern>,
    contains: Option<String>,
    /// Solo patrones con algún carácter invisible.
    invisible: bool,
    /// Se ordena por patrón y no por el valor.
    pub by_pattern: bool,
    ascending: bool,
    /// Filas que se muestran como mucho; 0 es todas.
    limit: usize,
    offset: usize,
    pub plain: bool,
    pub format: Format,
}

/// Opciones que entiende [`Query::read`].
pub const OPTIONS: &[&str] = &[
    "--ascending",
    "--contains",
    "--decimal-separator",
    "--decimals",
    "--family",
    "--invisible",
    "--limit",
    "--offset",
    "--pattern",
    "--plain",
    "--sort",
];

impl Query {
    /// `value_sort` es como se llama el orden por valor, que es el de partida.
    pub fn read(args: &Args, value_sort: &str, lang: Lang) -> Result<Self, Failure> {
        // La tabulada es para otro programa: entera salvo que se pida menos.
        let limit = if args.flag("--plain") { 0 } else { 20 };
        Self::parse(args, value_sort, limit, false, lang)
    }

    /// Las de `stats export`: sin `--family` se piden todas las contadas, así
    /// que `--pattern` puede ser de la longitud de cualquiera.
    pub fn read_for_export(args: &Args, limit: usize, lang: Lang) -> Result<Self, Failure> {
        let every_family = args.value("--family").is_none();
        Self::parse(args, "share", limit, every_family, lang)
    }

    fn parse(
        args: &Args,
        value_sort: &str,
        limit: usize,
        any_length: bool,
        lang: Lang,
    ) -> Result<Self, Failure> {
        let family = match args.text("--family", lang)? {
            None => Family::Unigrams,
            Some(name) => family(name).ok_or_else(|| text::invalid("--family", lang))?,
        };
        let pattern = match args.text("--pattern", lang)? {
            None => None,
            Some(written) => Some(
                graphemes(written)
                    .filter(|pattern| match any_length {
                        true => (1..=3).contains(&pattern.len()),
                        false => pattern.len() == family.pattern_length(),
                    })
                    .ok_or_else(|| text::invalid("--pattern", lang))?,
            ),
        };
        let contains = match args.text("--contains", lang)? {
            None => None,
            Some(written) => match graphemes(written).as_deref() {
                Some([one]) => Some(one.clone()),
                _ => return Err(text::invalid("--contains", lang)),
            },
        };
        let by_pattern = match args.text("--sort", lang)? {
            None => false,
            Some("pattern") => true,
            Some(sort) if sort == value_sort => false,
            Some(_) => return Err(text::invalid("--sort", lang)),
        };
        let number = |name, default| match args.text(name, lang)? {
            None => Ok(default),
            Some(value) => value.parse().map_err(|_| text::invalid(name, lang)),
        };
        let plain = args.flag("--plain");
        let mut format = format(args, lang)?;
        if plain {
            format.separator = '.';
        }
        Ok(Self {
            family,
            pattern,
            contains,
            invisible: args.flag("--invisible"),
            by_pattern,
            ascending: args.flag("--ascending"),
            limit: number("--limit", limit)?,
            offset: number("--offset", 0)?,
            plain,
            format,
        })
    }

    /// Cómo quedan ordenadas las filas, para decirlo.
    pub fn order_sentence(&self, lang: Lang) -> &'static str {
        match (self.by_pattern, self.ascending) {
            (true, _) => lang.pick("Orden: por patrón.", "Order: by pattern."),
            (false, false) => lang.pick(
                "Orden: de mayor a menor porcentaje.",
                "Order: from the highest share to the lowest.",
            ),
            (false, true) => lang.pick(
                "Orden: de menor a mayor porcentaje.",
                "Order: from the lowest share to the highest.",
            ),
        }
    }

    /// Qué dejan fuera los filtros y `--offset`; `None` si nada.
    pub fn selection_sentence(&self, lang: Lang) -> Option<String> {
        let show = |pattern: &Pattern| table::readable(pattern, Family::Unigrams);
        let mut left = Vec::new();
        if let Some(pattern) = &self.pattern {
            let what = lang.pick("solo el patrón", "only the pattern");
            left.push(format!("{what} {}", show(pattern)));
        }
        if let Some(grapheme) = &self.contains {
            let what = lang.pick("solo patrones que contienen", "only patterns containing");
            left.push(format!("{what} {}", show(&vec![grapheme.clone()])));
        }
        if self.invisible {
            left.push(
                lang.pick(
                    "solo patrones con algún carácter invisible",
                    "only patterns with an invisible character",
                )
                .to_owned(),
            );
        }
        if self.offset > 0 {
            let offset = self.offset;
            left.push(lang.pick(
                format!("se omiten las primeras {offset} filas"),
                format!("the first {offset} rows are skipped"),
            ));
        }
        let what = lang.pick("Selección", "Selection");
        (!left.is_empty()).then(|| format!("{what}: {}.", left.join("; ")))
    }

    /// El patrón pasa los filtros de contenido.
    pub fn accepts(&self, pattern: &Pattern) -> bool {
        let contains = self.contains.as_ref();
        let visible = || !pattern.iter().any(|g| g.chars().any(is_invisible));
        contains.is_none_or(|wanted| pattern.contains(wanted)) && !(self.invisible && visible())
    }

    /// Ordena por valor, de mayor a menor salvo `--ascending`, y los empates por
    /// patrón. Por patrón, siempre ascendente.
    pub fn sort<T>(&self, rows: &mut [(&Pattern, T)], value: impl Fn(&T, &T) -> Ordering) {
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

    /// Se piden todas las filas, con `--limit 0`.
    pub fn unlimited(&self) -> bool {
        self.limit == 0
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

fn format(args: &Args, lang: Lang) -> Result<Format, Failure> {
    let decimals = match args.text("--decimals", lang)? {
        None => 8,
        Some(value) => value
            .parse()
            .ok()
            .filter(|decimals| *decimals <= 8)
            .ok_or_else(|| text::invalid("--decimals", lang))?,
    };
    let separator = match args.text("--decimal-separator", lang)? {
        None => lang.pick(',', '.'),
        Some("comma") => ',',
        Some("point") => '.',
        Some(_) => return Err(text::invalid("--decimal-separator", lang)),
    };
    Ok(Format {
        decimals,
        separator,
    })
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

/// Las cifras de `U+0020`.
fn code_digits(word: &str) -> Option<&str> {
    let digits = word.strip_prefix("U+")?;
    let hex = (4..=6).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_hexdigit());
    hex.then_some(digits)
}

/// El argumento en NFC y dividido en grafemas; escrito entero como `U+0071
/// U+0020`, son puntos de código. `None` si alguno no es un carácter.
fn graphemes(written: &str) -> Option<Pattern> {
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
