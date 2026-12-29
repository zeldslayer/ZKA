//! Lo que la ventana recuerda para importar: las rutas elegidas, que nunca salen
//! de aquí, y qué proyecto está abierto, para saber si al acabar se pasa al
//! importado.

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
    /// Cuántos proyectos se han abierto.
    opened: u64,
    /// El de la importación sin acabar y cuántos había abiertos al empezarla.
    pending: Option<(PathBuf, u64)>,
}

impl Memory {
    pub fn open(&self) -> Option<&Path> {
        self.open.as_deref()
    }

    pub fn opened(&mut self, project: PathBuf) {
        self.open = Some(project);
        self.opened += 1;
    }

    pub fn closed(&mut self) {
        self.open = None;
    }

    /// Ha empezado a importarse en `project`.
    pub fn started(&mut self, project: Option<PathBuf>) {
        self.pending = project.map(|project| (project, self.opened));
    }

    /// Al que hay que pasar ahora que ha acabado bien, una sola vez: ninguno si
    /// entretanto se ha abierto otro, como hace la sesión.
    pub fn finished(&mut self) -> Option<PathBuf> {
        let (project, opened) = self.pending.take()?;
        (opened == self.opened).then_some(project)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_it_finishes_the_window_moves_to_that_project_only_once() {
        let mut memory = Memory::default();
        memory.started(Some("p.zka".into()));
        assert_eq!(memory.finished(), Some("p.zka".into()));
        assert_eq!(memory.finished(), None);
    }

    #[test]
    fn another_project_opened_meanwhile_stays() {
        let mut memory = Memory::default();
        memory.started(Some("p.zka".into()));
        memory.opened("otro.zka".into());
        assert_eq!(memory.finished(), None);
        assert_eq!(memory.open(), Some(Path::new("otro.zka")));
    }
}
