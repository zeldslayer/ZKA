//! La sesión de edición de la ventana: el teclado abierto, su historia, lo
//! guardado, los archivos y el cálculo. No conoce la ventana.

use std::path::PathBuf;

use zka_core::keyboard::{Fingering, Keyboard, Letters, Preset, Slot};

mod problem;
mod view;
mod words;

pub use problem::{Problem, ProblemKind};
pub use view::{FingerView, KeyView, LegendKind, View};
pub use zka_core::keyboard::Level;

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
        self.document = Some(Document { keyboard });
        Ok(Vec::new())
    }

    /// El teclado en una capa y un nivel; vacío si no hay ninguno abierto.
    pub fn view(&self, layer: Option<&str>, level: Level) -> View {
        let keyboard = &self.document.as_ref().expect("abierto").keyboard;
        let slot = Slot { layer, level };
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
                .map(|key| view::key_view(keyboard, key, slot))
                .collect(),
            dirty: false,
            can_undo: false,
            can_redo: false,
        }
    }
}

fn error_words(error: &zka_core::keyboard::KeyboardError) -> String {
    zka_core::presentation::keyboard_error(error, words::LANG)
}
