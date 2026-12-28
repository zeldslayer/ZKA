//! Las reglas de un corpus escritas por sus puntos de código.

use super::foreign::reference;
use super::Lang;
use crate::composite::{Composite, Member};
use crate::corpus::{Action, Profile};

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

/// Las reglas de todos si son las mismas; si no, las de cada componente.
pub fn component_rules(composite: &Composite, lang: Lang) -> String {
    let members = composite.members();
    let processing = |member: &Member| {
        member
            .component()
            .profile
            .configuration()
            .processing
            .clone()
    };
    let first = members.first().map(processing);
    if members
        .iter()
        .all(|member| Some(processing(member)) == first)
    {
        return first.map_or_else(String::new, |rules| describe(&rules, lang));
    }
    let each = members.iter().map(|member| {
        let reference = reference(&member.component().reference);
        format!("{reference}: {}", describe(&processing(member), lang))
    });
    let what = lang.pick("distintas", "different");
    format!("{what}: {}", each.collect::<Vec<_>>().join("; "))
}
