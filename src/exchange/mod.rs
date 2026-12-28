//! Intercambio de corpus y compuestos entre proyectos: el formato
//! `ZKA-EXCHANGE`, un JSON que no lleva textos, rutas ni fechas. Su contrato
//! está en `docs/U7.md`.

use std::io::{self, Write};

use crate::composite::Component;

mod wire;

/// Un corpus o un compuesto con sus componentes, tal como viajan de un proyecto
/// a otro. Solo se obtiene de un almacén o leyendo un intercambio, así que lo
/// que contiene ya está comprobado.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// Por nombre y versión.
    pub(crate) corpora: Vec<Exchanged>,
}

/// Un corpus y la versión del programa que lo publicó.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Exchanged {
    pub(crate) component: Component,
    pub(crate) program: String,
}

impl Document {
    /// Escribe el intercambio por partes, sin formar antes el texto entero.
    pub fn write(&self, out: impl Write) -> io::Result<()> {
        wire::write(self, out)
    }
}
