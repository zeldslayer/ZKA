//! Las opciones de estadística: familia, filtros, orden y formato.

use std::num::NonZeroUsize;

use zka_core::explore::{graphemes, Query};
use zka_core::statistics::Family;

use crate::args::Args;
use crate::fail::Failure;
use crate::number::Format;
use crate::text::{self, Lang};

/// Las filas pedidas y cómo se escriben.
pub struct Request {
    pub rows: Query,
    pub plain: bool,
    pub format: Format,
}

/// Opciones que entiende [`Request::read`].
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

impl Request {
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
        let mut rows = Query::new(family);
        rows.pattern = pattern;
        rows.contains = contains;
        rows.invisible = args.flag("--invisible");
        rows.by_pattern = by_pattern;
        rows.ascending = args.flag("--ascending");
        rows.limit = number("--limit", limit)?;
        rows.offset = number("--offset", 0)?;
        Ok(Self {
            rows,
            plain,
            format,
        })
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
