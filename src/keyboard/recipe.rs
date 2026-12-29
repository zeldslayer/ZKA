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

    /// El teclado, y lo que escribe el de origen de su distribución y este no
    /// lleva en ningún sitio: textos y teclas muertas.
    pub fn build(&self) -> Result<(Keyboard, Vec<Legend>), KeyboardError> {
        self.shape.made(self.size, self.letters, self.fingering)
    }
}
