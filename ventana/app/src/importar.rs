//! Lo que la ventana recuerda para importar: lo elegido, cuyas rutas nunca salen
//! de aquí.

use std::path::{Path, PathBuf};

use zka_editor::Choices;

#[derive(Default)]
pub struct Memory {
    /// Archivos, carpetas y proyectos elegidos para importar, por su número.
    pub choices: Choices,
    open: Option<PathBuf>,
    /// El que se ha rechazado por haber quedado a medias: el que se recupera.
    pub interrupted: Option<PathBuf>,
}

impl Memory {
    pub fn open(&self) -> Option<&Path> {
        self.open.as_deref()
    }

    pub fn opened(&mut self, project: PathBuf) {
        self.open = Some(project);
    }

    pub fn closed(&mut self) {
        self.open = None;
    }
}
