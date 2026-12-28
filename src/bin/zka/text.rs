//! Textos en los dos idiomas.

/// Idioma de la ayuda, los encabezados, los avisos y los errores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    #[allow(dead_code)]
    En,
}

impl Lang {
    pub fn pick<T>(self, es: T, en: T) -> T {
        match self {
            Self::Es => es,
            Self::En => en,
        }
    }
}
