//! El idioma de lo que se dice.

/// Idioma de la ayuda, los encabezados, los avisos y los errores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// Español.
    Es,
    /// Inglés.
    En,
}

impl Lang {
    /// La palabra o la frase de este idioma.
    pub fn pick<T>(self, es: T, en: T) -> T {
        match self {
            Self::Es => es,
            Self::En => en,
        }
    }
}
