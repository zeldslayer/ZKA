//! Lo que se pide al crear un teclado: forma, tamaño, distribución y dedos.

use super::{Fingering, Keyboard, KeyboardError, Legend, Letters, Preset, Size};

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
