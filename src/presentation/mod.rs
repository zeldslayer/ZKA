//! Cómo se nombra y se escribe cada cifra, en español e inglés: lo comparten la
//! consola y la ventana.

mod lang;
mod names;
pub mod number;
mod writer;

pub use lang::Lang;
pub use names::{finger_name, named, reason, shift_name};
pub use writer::Writer;
