//! U13-C, parte B: las distribuciones. Los valores son los del encargo y, para
//! lo que no dice, la lectura a mano de las fuentes.

use zka_core::keyboard::{Keyboard, Legend, Letters, Level, Preset, Recipe, Slot};

fn built(shape: Preset, name: &str) -> (Keyboard, Vec<Legend>) {
    let letters = Letters::from_name(name).unwrap_or_else(|| panic!("{name}"));
    let recipe = Recipe {
        letters,
        ..Recipe::of(shape)
    };
    recipe.build().unwrap()
}

/// Lo que hace una tecla en un nivel: el texto, `†x` una muerta y `-` nada.
fn cell(keyboard: &Keyboard, id: &str, level: Level) -> String {
    match keyboard.effective(id, Slot::base(level)) {
        None => "-".to_owned(),
        Some(Legend::Text(text)) => text,
        Some(Legend::Dead(mark)) => format!("†{mark}"),
        Some(Legend::Label(label)) => format!("[{label}]"),
        Some(Legend::Function(function)) => format!("{{{}}}", function.name()),
    }
}

/// Los cuatro niveles de una tecla.
fn key(keyboard: &Keyboard, id: &str) -> [String; 4] {
    Level::ALL.map(|level| cell(keyboard, id, level))
}

#[test]
fn latam_on_iso_has_everything_at_and_the_dead_accents() {
    let (iso, unplaced) = built(Preset::Iso, "latam");
    assert_eq!(unplaced, []);
    assert_eq!(key(&iso, "D01"), ["q", "Q", "@", "-"]);
    assert_eq!(key(&iso, "D11"), ["†´", "†¨", "-", "-"]);
    assert_eq!(key(&iso, "C10"), ["ñ", "Ñ", "-", "-"]);
    assert_eq!(key(&iso, "B00"), ["<", ">", "-", "-"]);
    assert_eq!(key(&iso, "C12"), ["}", "]", "†`", "-"]);
    assert_eq!(cell(&iso, "A03", Level::Plain), " ");
    assert_eq!(cell(&iso, "B99", Level::Plain), "{Shift}");
}
