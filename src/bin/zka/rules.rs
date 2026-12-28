//! Las reglas de un corpus escritas con lo que la biblioteca deja saber.

use zka_core::corpus::{Action, Profile};

use crate::text::Lang;

/// La biblioteca no enumera las reglas: se pregunta por cada carácter y se
/// comprueba si con lo hallado sale el mismo perfil. Las de grafemas de varios
/// puntos de código no se pueden nombrar, y se dice.
pub fn describe(rules: &Profile, lang: Lang) -> String {
    let characters: Vec<(String, Action)> = ('\0'..=char::MAX)
        .map(|c| (c.to_string(), rules.action_for(&c.to_string())))
        .filter(|(_, action)| *action != Action::Preserve)
        .collect();
    let found = Profile::new(characters.iter().map(|(c, a)| (c.as_str(), *a)));
    let mut names: Vec<String> = characters
        .iter()
        .map(|(character, action)| {
            let action = match action {
                Action::Remove => lang.pick("eliminar", "remove"),
                _ => lang.pick("frontera", "boundary"),
            };
            let codes = character.chars().map(|c| format!("U+{:04X}", u32::from(c)));
            format!("{action} {}", codes.collect::<String>())
        })
        .collect();
    if found.as_ref() != Ok(rules) {
        names.push(
            lang.pick(
                "y otras sobre grafemas de varios puntos de código",
                "and others on graphemes of several code points",
            )
            .to_owned(),
        );
    }
    if names.is_empty() {
        return lang.pick("ninguna", "none").to_owned();
    }
    names.join(", ")
}
