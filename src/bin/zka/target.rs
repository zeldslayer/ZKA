//! Objetivos: `NOMBRE`, `NOMBRE@3`, `corpus:NOMBRE` o `compose:NOMBRE`.

use unicode_normalization::UnicodeNormalization;

use crate::fail::Failure;
use crate::text::Lang;

/// Rechaza un nombre nuevo que al escribirlo se leería como otra cosa.
pub fn check_new_name(name: &str, lang: Lang) -> Result<(), Failure> {
    let prefixes = ["compose:", "corpus:", "external:"];
    let prefixed = prefixes.iter().any(|prefix| name.starts_with(prefix));
    if !prefixed && Target::parse(name).version.is_none() {
        return Ok(());
    }
    let what = lang.pick(
        "nombre que se confundiría con un objetivo (no puede acabar en @ y cifras \
         ni empezar por compose:, corpus: o external:)",
        "name that would read as a target (it cannot end in @ and digits, \
         or start with compose:, corpus: or external:)",
    );
    let name = crate::table::cited(name);
    Err(Failure::usage(format!("{what}: {name}")))
}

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
