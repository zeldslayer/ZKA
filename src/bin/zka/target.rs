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

    /// La versión indicada o la última de las existentes.
    pub fn pick<'a, E>(&self, entries: &'a [E], key: impl Fn(&E) -> (&str, u32)) -> Option<&'a E> {
        let named = entries.iter().filter(|entry| key(entry).0 == self.name);
        match self.version {
            Some(version) => { named }.find(|entry| key(entry).1 == version),
            None => named.max_by_key(|entry| key(entry).1),
        }
    }
}
