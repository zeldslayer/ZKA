//! Lo que se pide al crear un teclado: forma, tamaño, distribución y dedos.

use super::{Fingering, Item, Keyboard, KeyboardError, Legend, Letters, Preset, Size};

/// Un teclado por construir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recipe {
    /// La forma.
    pub shape: Preset,
    /// El tamaño.
    pub size: Size,
    /// La distribución.
    pub letters: Letters,
    /// Los dedos.
    pub fingering: Fingering,
}

impl Recipe {
    /// Una forma con lo que lleva si no se pide otra cosa.
    pub fn of(shape: Preset) -> Self {
        Self {
            shape,
            size: Size::default(),
            letters: shape.letters(),
            fingering: Fingering::Traditional,
        }
    }

    /// Lo mismo con otra elección, combine o no: para saber por qué no,
    /// `with(item).refusal()`.
    pub fn with(mut self, item: Item) -> Self {
        match item {
            Item::Shape(shape) => self.shape = shape,
            Item::Size(size) => self.size = size,
            Item::Letters(letters) => self.letters = letters,
        }
        self
    }

    /// Elige. Otra forma conserva lo demás si combina y, si no, lo cambia por
    /// lo que ella lleva por defecto y dice qué no combinaba. Un tamaño o una
    /// distribución que no combina no se elige, y dice por qué.
    pub fn choose(self, item: Item) -> (Self, Vec<Refusal>) {
        let mut chosen = self.with(item);
        let mut changed = Vec::new();
        while let Some(refusal) = chosen.refusal() {
            changed.push(refusal);
            if !matches!(item, Item::Shape(_)) {
                return (self, changed);
            }
            let default = Self::of(chosen.shape);
            match refusal {
                Refusal::Size { .. } => chosen.size = default.size,
                Refusal::Letters { .. } => chosen.letters = default.letters,
                Refusal::Symmetric { .. } => chosen.fingering = default.fingering,
            }
        }
        (chosen, changed)
    }

    /// Por qué no combina, si no combina.
    pub fn refusal(&self) -> Option<Refusal> {
        let Self {
            shape,
            size,
            letters,
            fingering,
        } = *self;
        if !shape.sizes().contains(&size) {
            return Some(Refusal::Size { shape, size });
        }
        if !letters.shapes().contains(&shape) {
            return Some(Refusal::Letters { shape, letters });
        }
        (fingering == Fingering::Symmetric && !shape.symmetric())
            .then_some(Refusal::Symmetric { shape })
    }

    /// El teclado, y lo que escribe el de origen de su distribución y este no
    /// lleva en ningún sitio: textos y teclas muertas.
    pub fn build(&self) -> Result<(Keyboard, Vec<Legend>), KeyboardError> {
        if let Some(refusal) = self.refusal() {
            return Err(match refusal {
                Refusal::Symmetric { .. } => KeyboardError::NoSymmetric,
                refusal => KeyboardError::Combination(refusal),
            });
        }
        self.shape.made(self.size, self.letters, self.fingering)
    }
}

/// Qué no combina.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// La forma no tiene ese tamaño.
    Size {
        /// La forma.
        shape: Preset,
        /// El tamaño.
        size: Size,
    },
    /// La distribución no va en esa forma.
    Letters {
        /// La forma.
        shape: Preset,
        /// La distribución.
        letters: Letters,
    },
    /// La forma no admite la digitación simétrica.
    Symmetric {
        /// La forma.
        shape: Preset,
    },
}
