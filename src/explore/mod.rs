//! Explorar un texto guardado: una familia de un corpus, un compuesto o una
//! tabla externa, que se filtra, se ordena y se compara con sus cifras exactas.

mod compare;
mod listing;
mod query;
mod source;

pub use compare::{same_rules, shares, Difference, Row, Shares};
pub use listing::{By, Listing, Selected};
pub use query::{graphemes, Query};
pub use source::{Data, Distribution, Kind, NotCounted, Raw, Source, Stat};
