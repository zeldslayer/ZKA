//! Núcleo de referencia de Zeldslayer Keyboard Analyzer (unidad U1).
//!
//! El flujo es [`corpus::process`] y después [`statistics::count`]. Este núcleo
//! prioriza la corrección verificable sobre el rendimiento (Q8).

pub mod corpus;
pub mod import;
pub mod statistics;
