//! U11-A: niveles, funciones y capa de los teclados de fábrica.

use zka_core::keyboard::{Fingering, Keyboard, Legend, Letters, Level, Preset, Slot};

fn built(preset: Preset, letters: Letters) -> (Keyboard, Vec<Legend>) {
    preset.build(letters, Fingering::Traditional).unwrap()
}

/// Lo que hace una tecla en un nivel: el texto, `†x` una muerta, `{F}` una
/// función, `[r]` un rótulo y `-` nada; `~x` es la mayúscula implícita.
fn cell(keyboard: &Keyboard, id: &str, slot: Slot) -> String {
    match keyboard.effective(id, slot) {
        None => "-".to_owned(),
        Some(Legend::Text(text)) if keyboard.explicit(id, slot).is_none() => format!("~{text}"),
        Some(Legend::Text(text)) => text,
        Some(Legend::Label(label)) => format!("[{label}]"),
        Some(Legend::Dead(mark)) => format!("†{mark}"),
        Some(Legend::Function(function)) => format!("{{{}}}", function.name()),
    }
}

fn level(keyboard: &Keyboard, ids: &str, level: Level) -> Vec<String> {
    let ids = ids.split(' ');
    ids.map(|id| cell(keyboard, id, Slot::base(level)))
        .collect()
}

/// Los ids de una fila, de una columna a otra.
fn row(row: char, from: usize, to: usize) -> String {
    let ids: Vec<String> = (from..=to).map(|at| format!("{row}{at:02}")).collect();
    ids.join(" ")
}

fn words(list: &str) -> Vec<String> {
    list.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn iso_spanish_has_its_shift_and_altgr_levels() {
    let (iso, out) = built(Preset::Iso, Letters::Spanish);
    assert_eq!(out, []);
    let e = row('E', 0, 12);
    assert_eq!(
        level(&iso, &e, Level::Plain),
        words("º 1 2 3 4 5 6 7 8 9 0 ' ¡")
    );
    assert_eq!(
        level(&iso, &e, Level::Shift),
        words("ª ! \" · $ % & / ( ) = ? ¿")
    );
    assert_eq!(
        level(&iso, &e, Level::AltGr),
        words("\\ | @ # †~ - ¬ - - - - - -")
    );
    let rest = "D03 D11 D12 C10 C11 C12 B00 B08 B09 B10";
    assert_eq!(
        level(&iso, rest, Level::Plain),
        words("e †` + ñ †´ ç < , . -")
    );
    assert_eq!(
        level(&iso, rest, Level::Shift),
        words("~E †^ * ~Ñ †¨ ~Ç > ; : _")
    );
    assert_eq!(
        level(&iso, rest, Level::AltGr),
        words("€ [ ] - { } - - - -")
    );
    for id in iso.keys().iter().map(|key| key.id.clone()) {
        let both = Slot::base(Level::ShiftAltGr);
        assert_eq!(iso.effective(&id, both), None, "{id}");
    }
}

#[test]
fn us_and_japanese_have_their_shift_level() {
    let (ansi, out) = built(Preset::Ansi, Letters::Us);
    assert_eq!(out, []);
    let e = row('E', 0, 12);
    let expected: Vec<String> = "~!@#$%^&*()_+".chars().map(String::from).collect();
    assert_eq!(level(&ansi, &e, Level::Shift), expected);
    let rest = "D11 D12 D13 C10 C11 B08 B09 B10 E13";
    assert_eq!(
        level(&ansi, rest, Level::Shift),
        words("{ } | : \" < > ? -")
    );
    // AltGr no escribe nada en `us`.
    assert_eq!(level(&ansi, "D03 D11 A04", Level::AltGr), words("- - -"));
    let (jis, out) = built(Preset::Jis, Letters::Japanese);
    assert_eq!(out, []);
    let expected: Vec<String> = "!\"#$%&'()".chars().map(String::from).collect();
    assert_eq!(level(&jis, &row('E', 1, 9), Level::Shift), expected);
    let rest = "E10 E11 E12 E13 D11 D12 C10 C11 C12 B08 B09 B10 B11";
    assert_eq!(
        level(&jis, rest, Level::Shift),
        words("- = ~ | ` { + * } < > ? _")
    );
}

#[test]
fn the_classic_keyboards_have_their_functions() {
    for (preset, last) in [
        (Preset::Ansi, "B11"),
        (Preset::Iso, "B11"),
        (Preset::Jis, "B12"),
    ] {
        let (found, _) = built(preset, preset.letters());
        let ids = format!("B99 {last} C13 C00 D00");
        assert_eq!(
            level(&found, &ids, Level::Plain),
            words("{Shift} {Shift} {Enter} {Caps} [Tab]"),
            "{}",
            preset.name()
        );
    }
    for preset in [Preset::Ansi, Preset::Iso] {
        let (found, _) = built(preset, preset.letters());
        assert_eq!(
            level(&found, "A04 E13", Level::Plain),
            words("{AltGr} [Backspace]")
        );
    }
    let (none, _) = built(Preset::Iso, Letters::None);
    assert!(none.keys().iter().all(|key| none.slots(&key.id).is_empty()));
}

#[test]
fn a_keyboard_without_altgr_takes_no_altgr_level() {
    // JIS no tiene tecla AltGr.
    let (jis, _) = built(Preset::Jis, Letters::Spanish);
    assert_eq!(level(&jis, "E01 D03", Level::AltGr), words("- -"));
    let (ansi, _) = built(Preset::Ansi, Letters::Spanish);
    assert_eq!(level(&ansi, "E01 D03 D13", Level::AltGr), words("| € }"));
}

const SMALL: [(Preset, &str, &str, &str, &str); 5] = [
    (Preset::Corne, "LT3", "RT3", "RT2", "B00 B11"),
    (Preset::Sofle, "LT5", "RT5", "RT4", "B00 B11"),
    (Preset::Ferris, "LT1", "RT1", "LT2", "RT2"),
    (Preset::Ergodox, "LT1", "RT1", "RT2", "B00 B11"),
    (Preset::Ortho4x12, "A05", "A06", "A07", "B00 B11"),
];

#[test]
fn the_small_keyboards_have_a_layer_of_signs_and_their_functions() {
    for (preset, signs, space, enter, shifts) in SMALL {
        for letters in [Letters::Spanish, Letters::Us, Letters::Japanese] {
            let (found, _) = built(preset, letters);
            let name = preset.name();
            assert_eq!(found.layers(), ["signos"], "{name}");
            let ids = format!("{signs} {space} {enter} {shifts}");
            let mut expected = vec!["{signos}".to_owned(), " ".to_owned(), "{Enter}".to_owned()];
            expected.extend(shifts.split(' ').map(|_| "{Shift}".to_owned()));
            // El espacio se comprueba aparte: separa los ids.
            let found_cells: Vec<String> = ids
                .split(' ')
                .map(|id| cell(&found, id, Slot::PLAIN))
                .collect();
            assert_eq!(found_cells, expected, "{name}");
        }
        let (none, out) = built(preset, Letters::None);
        assert!(none.keys().iter().all(|key| none.slots(&key.id).is_empty()));
        assert_eq!(out, []);
    }
}

fn layer(keyboard: &Keyboard, row_letter: char, level: Level) -> Vec<String> {
    let ids = row(row_letter, 1, 10);
    let slot = Slot::on("signos", level);
    ids.split(' ').map(|id| cell(keyboard, id, slot)).collect()
}

#[test]
fn the_layer_of_signs_is_the_same_on_every_small_keyboard() {
    for (preset, ..) in SMALL {
        for letters in [Letters::Spanish, Letters::Us, Letters::Japanese] {
            let (found, _) = built(preset, letters);
            let plain = |text: &str| text.chars().map(String::from).collect::<Vec<_>>();
            assert_eq!(layer(&found, 'D', Level::Plain), plain("1234567890"));
            assert_eq!(layer(&found, 'C', Level::Plain), plain("@#€%&/()=+"));
            assert_eq!(layer(&found, 'B', Level::Plain), plain("<[]*\"'¿?¡!"));
            // La columna 10 es el signo menos, que se escribe igual que un hueco.
            let d = if letters == Letters::Spanish {
                "- - - - · - - ª º -"
            } else {
                "~ ` ^ - · - - ª º -"
            };
            assert_eq!(layer(&found, 'D', Level::Shift), words(d));
            let minus = Some(Legend::Text("-".to_owned()));
            assert_eq!(
                found.effective("D10", Slot::on("signos", Level::Shift)),
                minus
            );
            assert_eq!(
                layer(&found, 'C', Level::Shift),
                words("| ç $ ¬ - \\ - - Ç _")
            );
            assert_eq!(
                layer(&found, 'B', Level::Shift),
                words("> { } - - - - - - -")
            );
        }
    }
}

#[test]
fn ferris_in_spanish_has_its_accents_on_b10() {
    let (ferris, _) = built(Preset::Ferris, Letters::Spanish);
    assert_eq!(level(&ferris, "B10", Level::Plain), words("†´"));
    assert_eq!(level(&ferris, "B10", Level::Shift), words("†¨"));
    let (ferris, _) = built(Preset::Ferris, Letters::Us);
    assert_eq!(level(&ferris, "B10", Level::Plain), words("/"));
}

fn unplaced(preset: Preset, letters: Letters) -> Vec<String> {
    built(preset, letters)
        .1
        .into_iter()
        .map(|legend| match legend {
            Legend::Text(text) => text,
            Legend::Dead(mark) => format!("†{mark}"),
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn what_the_classic_keyboard_writes_and_this_one_does_not_is_returned() {
    assert_eq!(unplaced(Preset::Corne, Letters::Spanish), words("†~"));
    let mut ferris = unplaced(Preset::Ferris, Letters::Spanish);
    ferris.sort();
    assert_eq!(ferris, words("†^ †` †~"));
    assert_eq!(unplaced(Preset::Iso, Letters::Spanish), words(""));
    assert_eq!(unplaced(Preset::Ansi, Letters::Spanish), words("< >"));
}
