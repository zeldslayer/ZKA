//! `corpus`: crear y gestionar corpus.

use std::path::Path;

use zka_core::import::Limits;
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;

use crate::fail::Failure;

const LIMITS: Limits = Limits {
    max_grapheme_bytes: 65_536,
    max_entries: 20_000_000,
};

fn families() -> Vec<Family> {
    let skip = std::num::NonZeroUsize::MIN;
    vec![
        Family::Unigrams,
        Family::Bigrams,
        Family::Trigrams,
        Family::Skipgrams(skip),
    ]
}

pub fn text(project: &Path, name: &str, text: &str) -> Result<(), Failure> {
    let configuration = Configuration {
        processing: Default::default(),
        families: families(),
    };
    let profile = ProfileBuilder::new(configuration, PartitionCount::default(), LIMITS)
        .add_text(&[text])?
        .finish();
    let mut store = Store::create(project)?;
    store.publish(name, &profile)?;
    Ok(())
}
