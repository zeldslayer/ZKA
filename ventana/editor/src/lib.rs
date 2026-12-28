//! La sesión de edición de la ventana: el teclado abierto, su historia, lo
//! guardado, los archivos y el cálculo. No conoce la ventana.

use std::path::PathBuf;

use zka_core::keyboard::{Keyboard, Slot};
use zka_core::keyboard::{Fingering, Letters, Preset};

mod edit;
mod problem;
mod repeats;
mod view;
mod words;

pub use edit::Edit;
pub use problem::{Problem, ProblemKind};
pub use repeats::{KeyRepeat, Place, Repeat};
pub use view::{FingerView, KeyView, LegendKind, View};
pub use zka_core::keyboard::{Finger, Function, Level};

/// Algo que conviene saber de lo que se ha hecho.
pub type Notice = String;

/// De dónde sale un teclado.
#[derive(Debug, Clone, PartialEq)]
pub enum Origin {
    /// Uno de fábrica.
    Preset {
        /// Cuál.
        preset: Preset,
        /// Con qué letras.
        letters: Letters,
        /// Con qué dedos.
        fingering: Fingering,
    },
    /// Un teclado de ZKA o un archivo de KLE.
    File(PathBuf),
}

/// El teclado abierto.
struct Document {
    keyboard: Keyboard,
    /// Lo último guardado o, si nada, lo que se abrió.
    saved: Keyboard,
    past: Vec<Keyboard>,
    future: Vec<Keyboard>,
}

impl Document {
    fn new(keyboard: Keyboard) -> Self {
        Self {
            saved: keyboard.clone(),
            keyboard,
            past: Vec::new(),
            future: Vec::new(),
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

    /// Abre un teclado en lugar del que hubiera.
    pub fn open(&mut self, origin: Origin) -> Result<Vec<Notice>, Problem> {
        let Origin::Preset {
            preset,
            letters,
            fingering,
        } = origin
        else {
            todo!("archivos")
        };
        let (keyboard, _) = preset
            .build(letters, fingering)
            .map_err(|error| Problem::refused(error_words(&error)))?;
        self.document = Some(Document::new(keyboard));
        Ok(Vec::new())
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
        let document = self.document.as_ref().expect("abierto");
        let keyboard = &document.keyboard;
        let layer = edit::layer_of(layer);
        let slot = Slot { layer, level };
        let repeated = repeats::repeats(keyboard, &document.saved, |_| None);
        View {
            name: keyboard.name().to_owned(),
            path: None,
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

fn error_words(error: &zka_core::keyboard::KeyboardError) -> String {
    zka_core::presentation::keyboard_error(error, words::LANG)
}

fn nothing_open() -> Problem {
    Problem::refused("no hay ningún teclado abierto")
}
