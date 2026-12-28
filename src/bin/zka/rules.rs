//! Las reglas de un corpus escritas por sus puntos de código.

use zka_core::corpus::{Action, Profile};

use crate::text::Lang;

/// Todas las reglas que cambian algo, en el orden de sus grafemas.
pub fn describe(rules: &Profile, lang: Lang) -> String {
    let names: Vec<String> = rules
        .rules()
        .filter_map(|(grapheme, action)| {
            let action = match action {
                Action::Preserve => return None,
                Action::Remove => lang.pick("eliminar", "remove"),
                Action::Boundary => lang.pick("frontera", "boundary"),
            };
            let codes = grapheme.chars().map(|c| format!("U+{:04X}", u32::from(c)));
            Some(format!("{action} {}", codes.collect::<String>()))
        })
        .collect();
    if names.is_empty() {
        return lang.pick("ninguna", "none").to_owned();
    }
    names.join(", ")
}
