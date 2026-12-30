//! Cómo se nombra y se escribe cada cifra, en español e inglés: lo comparten la
//! consola y la ventana.

mod analysis;
mod effort;
mod errors;
pub mod foreign;
mod lang;
mod names;
pub mod notes;
pub mod number;
pub mod report;
pub mod rules;
pub mod table;
mod warnings;
mod writer;

pub use analysis::{
    lsb_sentence, sections, sections_while, travel_sentence, Analyzed, Section, Text,
};
pub use effort::{
    damage_sentence, effort_help, effort_sentence, factory_name, factory_origin, formula_name,
    pair_kind_name, profile_name, set_error, store_error,
};
pub use errors::{keyboard_error, profile_read_error, read_error, refusal_words};
pub use lang::Lang;
pub use names::{finger_name, named, reason};
pub use warnings::{idle_labels, unrested, warnings};
pub use writer::Writer;
