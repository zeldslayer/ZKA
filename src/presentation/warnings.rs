//! Lo que hay que saber antes de fiarse de las cifras.

use super::analysis::{Analyzed, Section, Text};
use super::foreign::readable;
use super::names::finger_name;
use super::{Lang, Writer};
use crate::evaluation::{Analysis, Split, Starts};
use crate::keyboard::{Finger, Keyboard};
use crate::statistics::Family;

/// Lo que hay que saber antes de fiarse de las cifras.
pub fn warnings(writer: Writer, analyzed: &Analyzed, found: &Analysis) -> Section {
    let Analyzed { board, text, .. } = *analyzed;
    let mut section = Section::new("warnings", writer.pick("Avisos", "Warnings"));
    let notes = &mut section.notes;
    if let Some(by_thumb) = found.by_thumb() {
        match one_thumb(writer, by_thumb.split()) {
            Some(said) => notes.push(said),
            None => notes.push(halved(writer, board, found)),
        }
    }
    notes.extend(unrested(writer, found.unrested()));
    if let Some(labels) = idle_labels(board, writer.lang) {
        notes.push(labels);
    }
    match found.starts() {
        Starts::Dominant { grapheme, part } => {
            let grapheme = readable(&vec![grapheme.clone()], Family::Unigrams);
            let part = writer.percent(Some(*part));
            notes.push(writer.pick(
                format!(
                    "«{grapheme}» empieza el {part} de las líneas: puede ser el formato de los \
                     textos, como viñetas o sangrías, y no lo que se escribe."
                ),
                format!(
                    "\"{grapheme}\" starts {part} of the lines: it may be the layout of the \
                     texts, such as bullets or indentation, rather than what gets typed."
                ),
            ));
        }
        Starts::NoLineBreaks => notes.push(
            writer
                .pick(
                    "Inicios de línea: no aplicable, no hay saltos de línea en el texto.",
                    "Line starts: not applicable, the text has no line breaks.",
                )
                .to_owned(),
        ),
        Starts::Unavailable => notes.push(
            writer
                .pick(
                    "Inicios de línea: no disponible (faltan los pares, o es una mezcla).",
                    "Line starts: not available (pairs are missing, or it is a mix).",
                )
                .to_owned(),
        ),
        Starts::Few | Starts::Spread => {}
    }
    let mixed = matches!(text, Text::Composite(c) if c.counts().is_none());
    if mixed {
        notes.push(
            writer
                .pick(
                    "Una mezcla promedia proporciones: no tiene conteos (—).",
                    "A mix averages proportions: it has no counts (—).",
                )
                .to_owned(),
        );
    }
    if found.metrics().iter().any(|m| found.metric(*m).is_none()) {
        notes.push(
            writer
                .pick(
                    "«no disponible»: faltan n-gramas en el corpus, o hay rachas escritas con \
                     Bloq Mayús (lo que mira tres pulsaciones), o, con 2 o más en medio, algún \
                     grafema no se escribe con una sola pulsación o algo interrumpe.",
                    "\"not available\": the corpus lacks n-grams, or runs are typed with Caps \
                     Lock (anything looking at three key presses), or, with 2 or more in \
                     between, some grapheme takes more than one key press or something \
                     interrupts.",
                )
                .to_owned(),
        );
    }
    if notes.is_empty() {
        notes.push(writer.pick("ninguno", "none").to_owned());
    }
    section
}

/// Qué teclas compartidas se han repartido.
fn halved(writer: Writer, board: &Keyboard, found: &Analysis) -> String {
    let shared = board.keys().iter().filter(|key| {
        key.shared_thumb && found.key(&key.id).is_some_and(|presses| !presses.is_zero())
    });
    let shared: Vec<&str> = shared.map(|key| key.id.as_str()).collect();
    // Sin pulsaciones que decir no hay teclas que nombrar.
    let shared = match shared.is_empty() {
        true => String::new(),
        false => format!(" ({})", shared.join(" ")),
    };
    writer.pick(
        format!(
            "Los dos pulgares se reparten a medias las teclas que comparten{shared}: si usas \
             siempre el mismo, asígnasela."
        ),
        format!(
            "Both thumbs share the keys they have in common half and half{shared}: if you \
             always use the same one, assign the key to it."
        ),
    )
}

/// Lo que se dice cuando solo vale un pulgar; `None` si se reparten.
pub(super) fn one_thumb(writer: Writer, split: Split) -> Option<String> {
    let said = match split {
        Split::Halves => return None,
        Split::Left => writer.pick(
            "Con el pulgar derecho no se puede escribir todo: las teclas compartidas van solo \
             con el izquierdo.",
            "The right thumb cannot type everything: the shared keys go only with the left one.",
        ),
        Split::Right => writer.pick(
            "Con el pulgar izquierdo no se puede escribir todo: las teclas compartidas van solo \
             con el derecho.",
            "The left thumb cannot type everything: the shared keys go only with the right one.",
        ),
    };
    Some(said.to_owned())
}

/// Lo que hay que decir de los dedos que pulsan y no tienen reposo, en una
/// frase.
pub fn unrested(writer: Writer, fingers: &[Finger]) -> Option<String> {
    let names = fingers.iter().map(|finger| {
        let name = finger_name(writer, *finger).to_lowercase();
        // Sin el código.
        let name = name.split(" (").next().unwrap_or_default();
        // En inglés, «the left middle finger», pero «the right thumb».
        let noun = match finger.is_thumb() {
            true => "",
            false => writer.pick("", " finger"),
        };
        format!("{} {name}{noun}", writer.pick("el", "the"))
    });
    let names: Vec<String> = names.collect();
    let (last, others) = names.split_last()?;
    let mut said = match others.is_empty() {
        true => last.clone(),
        false => format!("{} {} {last}", others.join(", "), writer.pick("y", "and")),
    };
    said[..1].make_ascii_uppercase();
    let rest = match others.is_empty() {
        true => writer.pick(
            "no tiene reposo: márcalo en una de sus teclas. Sin él no hay recorrido, LSB, \
             tijeras ni filas.",
            "has no rest: set it on one of its keys. Without it there is no travel, LSB, \
             scissors or rows.",
        ),
        false => writer.pick(
            "no tienen reposo: márcalos en una tecla de cada uno. Sin ellos no hay recorrido, \
             LSB, tijeras ni filas.",
            "have no rest: set each on one of its keys. Without them there is no travel, \
             LSB, scissors or rows.",
        ),
    };
    Some(format!("{said} {rest}"))
}

/// Lo que hay que decir de los rótulos que nombran una función sin hacerla.
pub fn idle_labels(keyboard: &Keyboard, lang: Lang) -> Option<String> {
    let found = keyboard.idle_function_labels();
    let what = lang.pick(
        "hay rótulos Shift, Enter, AltGr o Caps que no hacen nada y ninguna tecla con esa \
         función; para analizarlo, ponlos como función (set --function) en",
        "there are Shift, Enter, AltGr or Caps labels that do nothing and no key with that \
         function; to analyse it, make them functions (set --function) on",
    );
    (!found.is_empty()).then(|| format!("{what}: {}", found.join(" ")))
}
