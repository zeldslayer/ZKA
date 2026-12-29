//! Archivos, igual en la consola y en la ventana: escribir uno entero o nada
//! sin pisar un proyecto, y leer los que se importan.

mod input;
mod write;

pub use input::{
    add, expand, line_of, ExpandError, ReadFailure, Reading, DEFAULT_FAMILIES, DEFAULT_LIMITS,
};
pub use write::{
    followed, not_the_project, protect, read, same_file, with_suffix, write, write_unless,
    Destination, Draft, Links, WriteError, SIDECARS, SQLITE_HEADER,
};
