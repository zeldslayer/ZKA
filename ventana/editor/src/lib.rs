//! La sesión de edición de la ventana: el teclado abierto, su historia, lo
//! guardado, los archivos y el cálculo. No conoce la ventana.

use std::path::PathBuf;

use zka_core::keyboard::{Keyboard, Slot, MAX_BYTES};

use open::Saved;

mod edit;
mod export;
mod files;
mod open;
mod problem;
mod repeats;
mod view;
mod words;

pub use edit::Edit;
pub use export::Export;
pub use open::Origin;
pub use problem::{Problem, ProblemKind};
pub use repeats::{KeyRepeat, Place, Repeat};
pub use view::{FingerView, KeyView, LegendKind, View};
pub use zka_core::keyboard::{Finger, Function, Level};

/// Algo que conviene saber de lo que se ha hecho.
pub type Notice = String;

/// El teclado abierto.
struct Document {
    keyboard: Keyboard,
    /// Lo último guardado o, si nada, lo que se abrió.
    saved: Keyboard,
    past: Vec<Keyboard>,
    future: Vec<Keyboard>,
    file: Option<Saved>,
    /// El KLE del que se importó.
    source: Option<PathBuf>,
}

impl Document {
    fn new(keyboard: Keyboard, file: Option<Saved>, source: Option<PathBuf>) -> Self {
        Self {
            saved: keyboard.clone(),
            keyboard,
            past: Vec::new(),
            future: Vec::new(),
            file,
            source,
        }
    }
}

/// Todo lo que necesita la ventana.
pub struct Session {
    home: PathBuf,
    document: Option<Document>,
}

impl Session {
    /// Una sesión sin nada abierto. `home` es la carpeta del programa.
    pub fn new(home: PathBuf) -> Self {
        Self {
            home,
            document: None,
        }
    }

    /// Abre un teclado en lugar del que hubiera, con sus cambios sin guardar:
    /// preguntar antes es cosa de la ventana.
    pub fn open(&mut self, origin: Origin) -> Result<Vec<Notice>, Problem> {
        let opened = open::open(origin)?;
        self.document = Some(Document::new(opened.keyboard, opened.file, opened.source));
        Ok(opened.notices)
    }

    /// Guarda en su archivo. Si cambió por fuera, solo con `over_changes`.
    pub fn save(&mut self, over_changes: bool) -> Result<(), Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        let Some(file) = &document.file else {
            return Err(Problem::new(
                ProblemKind::NeedsPath,
                "el teclado no tiene archivo todavía: hay que elegir dónde guardarlo",
            ));
        };
        let now = files::read(&file.path, MAX_BYTES);
        if !over_changes && !now.is_ok_and(|now| now == file.disk) {
            let message = format!(
                "el archivo ha cambiado desde que se abrió: {}",
                files::shown(&file.path)
            );
            return Err(Problem::new(ProblemKind::Changed, message));
        }
        // A través de un enlace, el archivo al que lleva.
        let path = file.path.canonicalize().unwrap_or(file.path.clone());
        self.write(path, file.path.clone(), true)
    }

    /// Guarda en `path`, que desde ahora es su archivo.
    pub fn save_as(&mut self, path: PathBuf, overwrite: bool) -> Result<(), Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        if document
            .source
            .as_ref()
            .is_some_and(|source| files::same_file(source, &path))
        {
            return Err(Problem::refused(format!(
                "el destino es el archivo de KLE que se importó: {}",
                files::shown(&path)
            )));
        }
        self.write(path.clone(), path, overwrite)
    }

    /// El dibujo de una capa, para verlo o hacer con él un PNG.
    pub fn svg(&self, layer: Option<&str>, fingers: bool) -> Result<String, Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        export::drawn(&document.keyboard, layer, fingers)
    }

    /// Escribe en `path` lo que se pide y dice lo que se pierde.
    pub fn export(
        &self,
        path: PathBuf,
        export: Export,
        overwrite: bool,
    ) -> Result<Vec<Notice>, Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        let own = document.file.as_ref().map(|file| &file.path);
        if own
            .into_iter()
            .chain(document.source.as_ref())
            .any(|own| files::same_file(own, &path))
        {
            return Err(Problem::refused(format!(
                "el destino es el propio teclado: {}",
                files::shown(&path)
            )));
        }
        let (bytes, notices) = export::exported(&document.keyboard, export)?;
        files::publish_file(&path, &bytes, overwrite, None)?;
        Ok(notices)
    }

    fn write(&mut self, to: PathBuf, name: PathBuf, overwrite: bool) -> Result<(), Problem> {
        let document = self.document.as_mut().ok_or_else(nothing_open)?;
        let written = document.keyboard.to_json();
        // Con muchas capas, los límites del modelo no bastan para releerlo.
        if written.len() > MAX_BYTES {
            return Err(Problem::refused(
                "el teclado pasaría de 4 MiB y no se podría volver a leer",
            ));
        }
        files::publish_file(&to, written.as_bytes(), overwrite, None)?;
        document.saved = document.keyboard.clone();
        document.file = Some(Saved {
            path: name,
            disk: written.into_bytes(),
        });
        Ok(())
    }

    /// Hace un cambio. Si no se puede, no queda rastro.
    pub fn edit(&mut self, edit: Edit) -> Result<(), Problem> {
        let document = self.document.as_mut().ok_or_else(nothing_open)?;
        let changed = edit.applied(&document.keyboard)?;
        if changed != document.keyboard {
            let before = std::mem::replace(&mut document.keyboard, changed);
            document.past.push(before);
            document.future.clear();
        }
        Ok(())
    }

    /// Deshace el último cambio; falso si no hay ninguno.
    pub fn undo(&mut self) -> bool {
        self.step(|document| (&mut document.past, &mut document.future))
    }

    /// Rehace lo deshecho; falso si no hay nada.
    pub fn redo(&mut self) -> bool {
        self.step(|document| (&mut document.future, &mut document.past))
    }

    fn step(
        &mut self,
        stacks: impl Fn(&mut Document) -> (&mut Vec<Keyboard>, &mut Vec<Keyboard>),
    ) -> bool {
        let Some(document) = self.document.as_mut() else {
            return false;
        };
        let Some(found) = stacks(document).0.pop() else {
            return false;
        };
        let before = std::mem::replace(&mut document.keyboard, found);
        stacks(document).1.push(before);
        true
    }

    /// El teclado en una capa y un nivel; vacío si no hay ninguno abierto.
    pub fn view(&self, layer: Option<&str>, level: Level) -> View {
        let Some(document) = self.document.as_ref() else {
            return View::default();
        };
        let keyboard = &document.keyboard;
        let layer = edit::layer_of(layer);
        let slot = Slot { layer, level };
        let repeated = repeats::repeats(keyboard, &document.saved, |_| None);
        View {
            name: keyboard.name().to_owned(),
            path: document.file.as_ref().map(|file| files::shown(&file.path)),
            bounds: keyboard.bounds(1.0),
            layers: keyboard.layers().into_iter().map(str::to_owned).collect(),
            layer: layer.map(str::to_owned),
            level: view::level_name(level),
            keys: keyboard
                .keys()
                .iter()
                .map(|key| KeyView {
                    repeated: repeats::marked(&repeated, &key.id),
                    ..view::key_view(keyboard, key, slot)
                })
                .collect(),
            repeated,
            dirty: document.keyboard != document.saved,
            can_undo: !document.past.is_empty(),
            can_redo: !document.future.is_empty(),
        }
    }
}


fn nothing_open() -> Problem {
    Problem::refused("no hay ningún teclado abierto")
}
