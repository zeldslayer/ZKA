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

#[test]
fn french_and_german_move_their_letters_and_dead_keys() {
    let (french, unplaced) = built(Preset::Iso, "french");
    assert_eq!(unplaced, []);
    assert_eq!(key(&french, "D01")[0], "a");
    assert_eq!(key(&french, "C10")[0], "m");
    assert_eq!(key(&french, "E02"), ["é", "2", "†~", "-"]);
    assert_eq!(key(&french, "D11"), ["†^", "†¨", "-", "-"]);

    let (german, unplaced) = built(Preset::Iso, "german");
    assert_eq!(unplaced, []);
    assert_eq!(key(&german, "D06")[0], "z");
    assert_eq!(key(&german, "B01")[0], "y");
    assert_eq!(key(&german, "E11"), ["ß", "?", "\\", "ẞ"]);
    assert_eq!(key(&german, "D11")[0], "ü");
    // La micra no tiene mayúscula en la fuente.
    assert_eq!(key(&german, "B07"), ["m", "M", "µ", "-"]);
}

#[test]
fn ansi_spanish_still_lacks_the_key_left_of_z() {
    let (_, unplaced) = built(Preset::Ansi, "spanish");
    assert_eq!(unplaced, ["<", ">"].map(|t| Legend::Text(t.to_owned())));
}

#[test]
fn only_german_and_brazilian_have_a_decimal_comma() {
    for (name, decimal) in [("german", ","), ("brazilian", ","), ("french", ".")] {
        let letters = Letters::from_name(name).unwrap();
        let recipe = Recipe {
            letters,
            size: zka_core::keyboard::Size::Full,
            ..Recipe::of(Preset::Iso)
        };
        let (full, _) = recipe.build().unwrap();
        assert_eq!(cell(&full, "NUMDEC", Level::Plain), decimal, "{name}");
    }
}

#[test]
fn us_international_cannot_type_the_apostrophe_or_the_quote() {
    let (ansi, unplaced) = built(Preset::Ansi, "us-intl");
    assert_eq!(key(&ansi, "C11"), ["†´", "†¨", "´", "¨"]);
    assert_eq!(unplaced, ["'", "\""].map(|t| Legend::Text(t.to_owned())));
    // En un teclado con capa de signos sí hay sitio para los dos.
    let (_, unplaced) = built(Preset::Corne, "us-intl");
    assert!(!unplaced.contains(&Legend::Text("'".to_owned())));
}

#[test]
fn every_language_is_built_on_its_keyboard_without_loss() {
    for (name, shape) in [
        ("latam", Preset::Iso),
        ("uk", Preset::Iso),
        ("french", Preset::Iso),
        ("german", Preset::Iso),
        ("italian", Preset::Iso),
        ("portuguese", Preset::Iso),
        ("brazilian", Preset::Abnt2),
        ("dvorak", Preset::Ansi),
        ("dvorak-es", Preset::Iso),
        ("dvorak-latam", Preset::Iso),
        ("colemak", Preset::Ansi),
    ] {
        let (_, unplaced) = built(shape, name);
        assert_eq!(unplaced, [], "{name}");
    }
}

#[test]
fn abnt2_takes_brazilian_letters_by_default() {
    let (built, _) = Recipe::of(Preset::Abnt2).build().unwrap();
    assert_eq!(key(&built, "B11"), ["/", "?", "°", "-"]);
    assert_eq!(key(&built, "C10")[0], "ç");
}

#[test]
fn the_alternatives_follow_their_sources() {
    let (colemak, _) = built(Preset::Ansi, "colemak");
    assert_eq!(key(&colemak, "C07")[2], "ñ");
    assert_eq!(key(&colemak, "C01")[2], "á");
    // La barra invertida de ANSI es D13.
    assert_eq!(key(&colemak, "D13")[0], "\\");
    let (spanish, _) = built(Preset::Iso, "dvorak-es");
    assert_eq!(key(&spanish, "C07")[0], "r");
    assert_eq!(key(&spanish, "D09")[0], "h");
    let (dvorak, _) = built(Preset::Ansi, "dvorak");
    assert_eq!(key(&dvorak, "D01"), ["'", "\"", "-", "-"]);
    assert_eq!(key(&dvorak, "B10")[0], "z");
}

#[test]
fn derived_letters_move_with_every_level_and_enye_takes_the_semicolon() {
    let (minimak, unplaced) = built(Preset::Iso, "minimak-8-es");
    assert_eq!(unplaced, []);
    assert_eq!(key(&minimak, "D03"), ["d", "D", "-", "-"]);
    assert_eq!(key(&minimak, "C08"), ["e", "E", "€", "-"]);
    assert_eq!(key(&minimak, "C10")[0], "ñ");
    let (qwpr, _) = built(Preset::Iso, "qwpr-es");
    assert_eq!(key(&qwpr, "D10")[0], "ñ");
    assert_eq!(key(&qwpr, "C10")[0], "e");
    // Sobre `us`, el `;` se mueve con su `:`.
    let (norman, unplaced) = built(Preset::Ansi, "norman");
    assert_eq!(unplaced, []);
    assert_eq!(key(&norman, "D10"), [";", ":", "-", "-"]);
    assert_eq!(key(&norman, "C10")[0], "h");
    // Sobre `latam`, `@` va con la q y lo demás se queda.
    let (latam, _) = built(Preset::Iso, "colemak-latam");
    assert_eq!(key(&latam, "D01"), ["q", "Q", "@", "-"]);
    assert_eq!(key(&latam, "D10")[0], "ñ");
    assert_eq!(key(&latam, "D11")[0], "†´");
}

/// Todo lo que se escribe, ordenado.
fn written(keyboard: &Keyboard) -> Vec<String> {
    let keys = keyboard.keys().iter();
    let mut all: Vec<String> = keys
        .flat_map(|key| keyboard.slots(&key.id))
        .map(|(_, legend)| format!("{legend:?}"))
        .collect();
    all.sort();
    all
}

#[test]
fn no_derived_distribution_loses_or_repeats_anything() {
    let mut derived = vec!["colemak-es".to_owned(), "colemak-latam".to_owned()];
    for name in ["norman", "minimak-4", "minimak-8", "minimak-12", "qwpr"] {
        for suffix in ["", "-es", "-latam"] {
            derived.push(format!("{name}{suffix}"));
        }
    }
    for name in derived {
        let (base, shape) = match name.rsplit_once('-') {
            Some((_, "es")) => ("spanish", Preset::Iso),
            Some((_, "latam")) => ("latam", Preset::Iso),
            _ => ("us", Preset::Ansi),
        };
        let (moved, _) = built(shape, &name);
        assert_eq!(written(&moved), written(&built(shape, base).0), "{name}");
        assert_ne!(moved, built(shape, base).0, "{name}");
    }
}

#[test]
fn maltron_puts_e_under_the_left_thumb_and_the_layer_beside_it() {
    for (shape, e, layer) in [
        (Preset::Ergodox, "LT1", "LT2"),
        (Preset::Corne, "LT3", "LT2"),
        (Preset::Sofle, "LT5", "LT4"),
        (Preset::Ferris, "LT1", "LT2"),
    ] {
        let (found, _) = built(shape, "maltron");
        assert_eq!(key(&found, e), ["e", "E", "-", "-"], "{}", shape.name());
        let signs = cell(&found, layer, Level::Plain);
        assert_eq!(signs, "{signos}", "{}", shape.name());
        let resting = found.rest(zka_core::keyboard::Finger::Lt);
        assert_eq!(resting, Some(e), "{}", shape.name());
    }
    let (corne, _) = built(Preset::Corne, "maltron");
    assert_eq!(cell(&corne, "RT3", Level::Plain), " ");
}

#[test]
fn maltron_has_its_letters_and_us_punctuation() {
    let (found, _) = built(Preset::Ergodox, "maltron");
    let row = |ids: &str, level| -> String {
        let cells = ids.split(' ').map(|id| cell(&found, id, level));
        cells.collect::<Vec<_>>().concat()
    };
    let ten = |r: char| -> String {
        let ids: Vec<String> = (1..=10).map(|at| format!("{r}{at:02}")).collect();
        ids.join(" ")
    };
    assert_eq!(row(&ten('D'), Level::Plain), "qpycbvmuzl");
    assert_eq!(row(&ten('C'), Level::Plain), "anisfdthor");
    assert_eq!(row(&ten('B'), Level::Plain), ",.jg-;wkx-");
    assert_eq!(row("B01 B02 B06", Level::Shift), "<>:");
    assert_eq!(row("C11 E11", Level::Plain), "'/");
}

#[test]
fn maltron_es_keeps_the_spanish_signs_and_puts_enye_where_the_semicolon_was() {
    let (found, _) = built(Preset::Ergodox, "maltron-es");
    assert_eq!(key(&found, "B06")[0], "ñ");
    assert_eq!(key(&found, "B01"), [",", ";", "-", "-"]);
    assert_eq!(key(&found, "C11")[..2], ["†´", "†¨"]);
    assert_eq!(key(&found, "E11")[..2], ["'", "?"]);
    assert_eq!(cell(&found, "B05", Level::Plain), "-");
    assert_eq!(cell(&found, "LT1", Level::Plain), "e");
}

#[test]
fn ferris_moves_enter_to_the_signs_layer_of_the_space_key_for_maltron() {
    let (ferris, _) = built(Preset::Ferris, "maltron");
    assert_eq!(cell(&ferris, "RT1", Level::Plain), " ");
    let enter = ferris.effective("RT1", Slot::on("signos", Level::Plain));
    let function = zka_core::keyboard::Function::Enter;
    assert_eq!(enter, Some(Legend::Function(function)));
}

#[test]
fn maltron_only_goes_with_the_split_thumb_keyboards() {
    for shape in Preset::ALL {
        let recipe = Recipe {
            letters: Letters::from_name("maltron").unwrap(),
            ..Recipe::of(shape)
        };
        let allowed = [
            Preset::Ergodox,
            Preset::Corne,
            Preset::Sofle,
            Preset::Ferris,
        ];
        assert_eq!(
            recipe.build().is_ok(),
            allowed.contains(&shape),
            "{}",
            shape.name()
        );
    }
}

#[test]
fn the_row_a_of_ergodox_stays_empty_because_the_shape_places_the_space() {
    for letters in Letters::ALL {
        let recipe = Recipe {
            letters,
            ..Recipe::of(Preset::Ergodox)
        };
        let (built, _) = recipe.build().unwrap();
        for key in built.keys().iter().filter(|key| key.id.starts_with('A')) {
            assert_eq!(built.legend(&key.id), None, "{} {}", letters.name(), key.id);
        }
    }
}
