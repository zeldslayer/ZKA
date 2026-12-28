//! Objetivos: `NOMBRE`, `NOMBRE@3`, `corpus:NOMBRE` o `compose:NOMBRE`.

use unicode_normalization::UnicodeNormalization;

/// Un nombre y, si se indicó, una versión.
#[derive(Debug, Clone)]
pub struct Target {
    pub name: String,
    pub version: Option<u32>,
}

impl Target {
    /// `@` solo separa si lo que sigue al último son cifras.
    pub fn parse(text: &str) -> Self {
        let digits = |version: &str| {
            !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_digit())
        };
        let (name, version) = match text.rsplit_once('@') {
            // La versión 0 no existe: sirve para un número que no cabe.
            Some((name, version)) if digits(version) => (name, Some(version.parse().unwrap_or(0))),
            _ => (text, None),
        };
        Self {
            name: name.nfc().collect(),
            version,
        }
    }

    /// Dónde está la versión indicada o la última de las existentes.
    pub fn position<E>(&self, entries: &[E], key: impl Fn(&E) -> (&str, u32)) -> Option<usize> {
        let named = entries.iter().enumerate();
        let mut named = named.filter(|(_, entry)| key(entry).0 == self.name);
        let found = match self.version {
            Some(version) => named.find(|(_, entry)| key(entry).1 == version),
            None => named.max_by_key(|(_, entry)| key(entry).1),
        };
        found.map(|(at, _)| at)
    }
}
