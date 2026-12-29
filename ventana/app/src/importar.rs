//! Lo que la ventana recuerda para importar: las rutas elegidas, que nunca salen
//! de aquí.

use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Memory {
    /// Archivos o carpeta elegidos.
    pub sources: Vec<PathBuf>,
    /// El archivo elegido para un proyecto nuevo.
    pub new_project: Option<PathBuf>,
    /// El de otro proyecto que ya existe.
    pub existing: Option<PathBuf>,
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
