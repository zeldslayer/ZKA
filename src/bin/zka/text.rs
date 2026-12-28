//! Textos en los dos idiomas.

use std::ffi::OsString;

use crate::fail::Failure;

/// Idioma de la ayuda, los encabezados, los avisos y los errores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

impl Lang {
    /// El de `--lang`; si no, el de `ZKA_LANG`; si no, español. Se busca antes
    /// de leer las órdenes para que sus errores salgan ya en ese idioma.
    pub fn detect(arguments: &[OsString]) -> Result<Self, Failure> {
        let mut options = arguments.iter().take_while(|argument| *argument != "--");
        let chosen = match options.find(|argument| *argument == "--lang") {
            Some(_) => options.next().cloned(),
            None => std::env::var_os("ZKA_LANG").filter(|value| !value.is_empty()),
        };
        match chosen.as_ref().map(|chosen| chosen.to_str()) {
            None | Some(Some("es")) => Ok(Self::Es),
            Some(Some("en")) => Ok(Self::En),
            Some(_) => Err(Failure::usage(
                "idioma no admitido / unsupported language: es, en",
            )),
        }
    }

    pub fn pick<T>(self, es: T, en: T) -> T {
        match self {
            Self::Es => es,
            Self::En => en,
        }
    }
}
