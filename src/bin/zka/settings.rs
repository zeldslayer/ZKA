//! Con qué se cuenta un corpus nuevo: reglas, familias, particiones y límites.

use std::num::NonZeroUsize;

use zka_core::corpus::{Action, Profile, ProfileError};
use zka_core::import::Limits;
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;

use crate::args::Args;
use crate::fail::Failure;
use crate::query;
use crate::text::{self, Lang};

/// Las opciones que dicen cómo se cuenta un corpus nuevo, además de
/// `--max-patterns`, que también vale al añadir.
pub const OPTIONS: &[&str] = &[
    "--boundary",
    "--families",
    "--max-patterns",
    "--no-fingerprints",
    "--partitions",
    "--remove",
];

/// El valor de `--max-patterns`, 20.000.000 si no se da.
pub fn max_patterns(args: &Args, lang: Lang) -> Result<usize, Failure> {
    match args.text("--max-patterns", lang)? {
        None => Ok(20_000_000),
        Some(number) => number
            .parse()
            .map_err(|_| text::invalid("--max-patterns", lang)),
    }
}

pub fn limits(args: &Args, lang: Lang) -> Result<Limits, Failure> {
    Ok(Limits {
        max_grapheme_bytes: 65_536,
        max_entries: max_patterns(args, lang)?,
    })
}

/// Un corpus vacío con lo que digan las opciones.
pub fn builder(args: &Args, lang: Lang) -> Result<ProfileBuilder, Failure> {
    let configuration = Configuration {
        processing: processing(args, lang)?,
        families: families(args, lang)?,
    };
    let partitions = match args.text("--partitions", lang)? {
        None => PartitionCount::default(),
        Some(number) => number
            .parse()
            .ok()
            .and_then(PartitionCount::new)
            .ok_or_else(|| text::invalid("--partitions", lang))?,
    };
    let limits = limits(args, lang)?;
    Ok(ProfileBuilder::new(configuration, partitions, limits))
}

fn families(args: &Args, lang: Lang) -> Result<Vec<Family>, Failure> {
    let Some(names) = args.text("--families", lang)? else {
        let skip = Family::Skipgrams(NonZeroUsize::MIN);
        return Ok(vec![
            Family::Unigrams,
            Family::Bigrams,
            Family::Trigrams,
            skip,
        ]);
    };
    let family = |name| query::family(name).ok_or_else(|| text::invalid("--families", lang));
    names.split([',', '+']).map(family).collect()
}

/// Las reglas de `--remove` y `--boundary`, que se pueden repetir.
fn processing(args: &Args, lang: Lang) -> Result<Profile, Failure> {
    let mut rules = Vec::new();
    for (option, action) in [
        ("--remove", Action::Remove),
        ("--boundary", Action::Boundary),
    ] {
        for value in args.values(option) {
            let grapheme = value.to_str().ok_or_else(|| text::invalid(option, lang))?;
            rules.push((grapheme, action));
        }
    }
    Profile::new(rules).map_err(|error| {
        Failure::usage(match error {
            ProfileError::NotASingleGrapheme(key) => {
                let what = lang.pick("la regla no es un solo grafema", "not a single grapheme");
                format!("{what}: \"{key}\"")
            }
            ProfileError::ConflictingRules(key) => {
                let what = lang.pick("reglas contradictorias para", "conflicting rules for");
                format!("{what}: \"{key}\"")
            }
        })
    })
}
