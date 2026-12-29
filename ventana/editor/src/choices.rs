//! Lo que se ha elegido para importar: cada elección recibe un número, y lo que
//! pide el formulario son números. Las rutas no salen de aquí, y se importa
//! exactamente lo que se eligió, aunque después se haya elegido otra cosa.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{ImportInto, ImportProject, ImportRequest, Problem, Unit};

/// En qué proyecto pide importar el formulario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Destination {
    /// El abierto.
    Open,
    /// Uno nuevo.
    New,
    /// Otro que ya existe.
    Existing,
}

/// Lo que pide el formulario: todo menos las rutas.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportForm {
    /// Dónde.
    pub destination: Destination,
    /// El número del proyecto elegido; con el abierto no hace falta.
    pub project: Option<u64>,
    /// El número de los archivos o la carpeta elegidos.
    pub sources: u64,
    /// Convertir el proyecto si es de una versión anterior.
    pub migrate: bool,
    /// Qué es un documento.
    pub unit: Unit,
    /// En qué corpus.
    pub into: ImportInto,
    /// `auto` o el nombre de una codificación.
    pub encoding: String,
    /// Sustituir lo que no vale.
    pub replace_invalid: bool,
}

/// Lo elegido hasta ahora.
#[derive(Debug, Default)]
pub struct Choices {
    kept: Vec<Vec<PathBuf>>,
}

impl Choices {
    /// Guarda una elección y da su número; lo ya elegido conserva el suyo.
    pub fn keep(&mut self, paths: Vec<PathBuf>) -> u64 {
        let at = self.kept.iter().position(|it| *it == paths);
        let at = at.unwrap_or_else(|| {
            self.kept.push(paths);
            self.kept.len() - 1
        });
        at as u64 + 1
    }

    fn paths(&self, number: u64) -> Result<&[PathBuf], Problem> {
        let at = number.checked_sub(1).and_then(|at| at.try_into().ok());
        let found = at.and_then(|at: usize| self.kept.get(at));
        found
            .map(Vec::as_slice)
            .ok_or_else(|| Problem::refused("eso ya no está elegido: hay que elegirlo otra vez"))
    }

    /// El archivo elegido con ese número.
    pub fn file(&self, number: u64) -> Result<&Path, Problem> {
        match self.paths(number)? {
            [file] => Ok(file),
            _ => Err(Problem::refused("eso no es un archivo")),
        }
    }

    /// Lo que hay que importar y el número del proyecto en que se hará, que con
    /// `open`, el abierto, se le da ahora.
    pub fn request(
        &mut self,
        form: ImportForm,
        open: Option<&Path>,
    ) -> Result<(ImportRequest, u64), Problem> {
        let sources = self.paths(form.sources)?.to_vec();
        let chosen = || {
            let number = form
                .project
                .ok_or_else(|| Problem::refused("hay que elegir el archivo del proyecto"))?;
            Ok::<_, Problem>((number, self.file(number)?.to_owned()))
        };
        let (number, project) = match form.destination {
            Destination::New => chosen().map(|(n, path)| (n, ImportProject::New(path)))?,
            Destination::Existing => {
                chosen().map(|(n, path)| (n, ImportProject::Existing(path)))?
            }
            Destination::Open => {
                let open =
                    open.ok_or_else(|| Problem::refused("no hay ningún proyecto abierto"))?;
                (self.keep(vec![open.to_owned()]), ImportProject::Open)
            }
        };
        let request = ImportRequest {
            project,
            migrate: form.migrate,
            sources,
            unit: Some(form.unit),
            into: form.into,
            encoding: form.encoding,
            replace_invalid: form.replace_invalid,
        };
        Ok((request, number))
    }
}
