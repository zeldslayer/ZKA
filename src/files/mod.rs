//! Archivos, igual en la consola y en la ventana: escribir uno entero o nada
//! sin pisar un proyecto, y leer los que se importan.

mod input;
mod write;

pub use input::{add, expand, line_of, ExpandError, ReadFailure, Reading};
pub use write::{
    followed, not_the_project, protect, read, same_file, with_suffix, write, write_unless,
    Destination, Draft, Links, WriteError, SIDECARS, SQLITE_HEADER,
};
