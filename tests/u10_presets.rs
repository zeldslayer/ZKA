//! Los teclados de fábrica: forma, digitación y letras.

use zka_core::keyboard::{
    Finger, Fingering, Keyboard, KeyboardError, Legend, Letters, Preset, Stagger,
};

fn plain(preset: Preset) -> Keyboard {
    preset
        .build(Letters::None, Fingering::Traditional)
        .unwrap()
        .0
}

#[test]
fn the_presets_bring_their_shape_fingers_and_rests() {
    let row = Some(Stagger::Row);
    let column = Some(Stagger::Column);
    let grid = Some(Stagger::None);
    let expected = [
        ("ansi", 61, row, false),
        ("iso", 62, row, false),
        ("abnt2", 63, row, false),
        ("jis", 65, row, false),
        ("corne", 42, column, true),
        ("sofle", 58, column, true),
        ("ferris", 34, column, true),
        ("ergodox", 76, column, true),
        ("ortho4x12", 48, grid, false),
    ];
    assert_eq!(Preset::ALL.len(), expected.len());
    for (preset, (name, keys, stagger, split)) in Preset::ALL.into_iter().zip(expected) {
        assert_eq!(preset.name(), name);
        assert_eq!(Preset::from_name(name), Some(preset));
        let found = plain(preset);
        assert_eq!(found.name(), name);
        assert_eq!(found.keys().len(), keys, "{name}");
        assert_eq!(found.geometry().stagger, stagger, "{name}");
        assert_eq!(found.geometry().split, Some(split), "{name}");
        for key in found.keys() {
            assert!(found.finger(&key.id).is_some(), "{name} {}", key.id);
            assert_eq!(found.legend(&key.id), None, "{name} {}", key.id);
        }
        for finger in Finger::ALL {
            assert!(found.rest(finger).is_some(), "{name} {}", finger.code());
        }
    }
    assert_eq!(Preset::from_name("dvorak"), None);
}

#[test]
fn on_the_classic_keyboards_both_thumbs_rest_on_the_space_bar() {
    for (preset, bar) in [
        (Preset::Ansi, "A03"),
        (Preset::Iso, "A03"),
        (Preset::Jis, "A04"),
    ] {
        let found = plain(preset);
        assert_eq!(found.resting(bar), [Finger::Lt, Finger::Rt]);
        assert_eq!(found.finger(bar), Some(Finger::Rt));
        assert!(found.keys()[found.position(bar).unwrap()].shared_thumb);
    }
    // Un valor de la tabla: el Intro de ISO, con su segundo rectángulo.
    let iso = plain(Preset::Iso);
    let enter = &iso.keys()[iso.position("C13").unwrap()];
    assert_eq!(
        (enter.x, enter.y, enter.w, enter.h),
        (14.375, 2.0, 1.25, 2.0)
    );
    assert_eq!(enter.extra, Some([-0.25, 0.0, 1.5, 1.0]));
}

#[test]
fn symmetric_fingering_moves_three_keys_of_the_classic_keyboards_only() {
    for preset in Preset::ALL {
        let built = preset.build(Letters::None, Fingering::Symmetric);
        if !matches!(preset, Preset::Ansi | Preset::Iso | Preset::Jis) {
            assert_eq!(built.unwrap_err(), KeyboardError::NoSymmetric);
            continue;
        }
        let symmetric = built.unwrap().0;
        let traditional = plain(preset);
        for key in traditional.keys() {
            let expected = match key.id.as_str() {
                "B01" => Some(Finger::Lr),
                "B02" => Some(Finger::Lm),
                "B03" => Some(Finger::Li),
                id => traditional.finger(id),
            };
            assert_eq!(symmetric.finger(&key.id), expected, "{}", key.id);
        }
        assert_eq!(traditional.finger("B01"), Some(Finger::Lp));
    }
}

fn built(preset: Preset, letters: Letters) -> (Keyboard, Vec<Legend>) {
    preset.build(letters, Fingering::Traditional).unwrap()
}

/// Lo que llevan esas teclas, con los rótulos entre corchetes y `-` si nada.
fn worn(keyboard: &Keyboard, ids: &str) -> Vec<String> {
    ids.split(' ')
        .map(|id| match keyboard.legend(id) {
            Some(Legend::Text(text)) => text.clone(),
            Some(Legend::Label(label)) => format!("[{label}]"),
            Some(Legend::Dead(mark)) => format!("‹{mark}›"),
            Some(Legend::Function(function)) => format!("{{{}}}", function.name()),
            None => "-".to_owned(),
        })
        .collect()
}

/// Lo que se queda sin sitio, ordenado.
fn unplaced(preset: Preset, letters: Letters) -> Vec<String> {
    let mut found: Vec<String> = built(preset, letters)
        .1
        .into_iter()
        .map(|legend| match legend {
            Legend::Text(text) => text,
            Legend::Label(label) => format!("[{label}]"),
            Legend::Dead(mark) => format!("‹{mark}›"),
            Legend::Function(function) => format!("{{{}}}", function.name()),
        })
        .collect();
    found.sort();
    found
}

fn sorted(list: &str) -> Vec<String> {
    let mut found: Vec<String> = list.split_whitespace().map(str::to_owned).collect();
    found.sort();
    found
}

#[test]
fn iso_takes_the_spanish_letters_and_function_labels() {
    let (iso, out) = built(Preset::Iso, Letters::Spanish);
    assert_eq!(out, []);
    assert_eq!(
        worn(&iso, "E00 E01 E09 E10 E11 E12 E13"),
        ["º", "1", "9", "0", "'", "¡", "[Backspace]"]
    );
    assert_eq!(
        worn(&iso, "D00 D01 D10 D11 D12"),
        ["[Tab]", "q", "p", "‹`›", "+"]
    );
    assert_eq!(
        worn(&iso, "C00 C01 C10 C11 C12 C13"),
        ["{Caps}", "a", "ñ", "‹´›", "ç", "{Enter}"]
    );
    assert_eq!(
        worn(&iso, "B99 B00 B01 B07 B08 B09 B10 B11"),
        ["{Shift}", "<", "z", "m", ",", ".", "-", "{Shift}"]
    );
    assert_eq!(
        worn(&iso, "A00 A01 A02 A03 A04 A05 A06 A07"),
        ["[Ctrl]", "[Win]", "[Alt]", " ", "{AltGr}", "[Win]", "[Menu]", "[Ctrl]"]
    );
}

#[test]
fn ansi_and_jis_take_their_own_letters_by_default() {
    assert_eq!(Preset::Ansi.letters(), Letters::Us);
    assert_eq!(Preset::Jis.letters(), Letters::Japanese);
    assert_eq!(Preset::Iso.letters(), Letters::Spanish);
    assert_eq!(Preset::Corne.letters(), Letters::Spanish);
    let (ansi, out) = built(Preset::Ansi, Letters::Us);
    assert_eq!(out, []);
    assert_eq!(
        worn(&ansi, "E00 E11 E12 D11 D12 D13 C10 C11 B10 B11 B99 C13"),
        ["`", "-", "=", "[", "]", "\\", ";", "'", "/", "{Shift}", "{Shift}", "{Enter}"]
    );
    let (jis, out) = built(Preset::Jis, Letters::Japanese);
    assert_eq!(out, []);
    assert_eq!(
        worn(&jis, "E00 E11 E12 E13 E14 D11 D12 C10 C11 C12 B10 B11 B12"),
        [
            "[半角/全角]",
            "-",
            "^",
            "¥",
            "[Backspace]",
            "@",
            "[",
            ";",
            ":",
            "]",
            "/",
            "\\",
            "{Shift}"
        ]
    );
    assert_eq!(
        worn(&jis, "A00 A01 A02 A03 A04 A05 A06 A07 A08 A09"),
        [
            "[Ctrl]",
            "[Win]",
            "[Alt]",
            "[無変換]",
            " ",
            "[変換]",
            "[かな]",
            "[Win]",
            "[Menu]",
            "[Ctrl]"
        ]
    );
}

#[test]
fn what_does_not_fit_is_returned() {
    assert_eq!(unplaced(Preset::Ansi, Letters::Spanish), sorted("< >"));
    // ANSI no tiene C12: la ç va a la segunda alternativa.
    let (ansi, _) = built(Preset::Ansi, Letters::Spanish);
    assert_eq!(worn(&ansi, "D13"), ["ç"]);
    // Lo demás va en la capa de signos; las muertas que faltan se dicen.
    assert_eq!(
        unplaced(Preset::Ferris, Letters::Spanish),
        sorted("‹^› ‹`› ‹~›")
    );
    assert_eq!(unplaced(Preset::Corne, Letters::Spanish), sorted("‹~›"));
    let (corne, _) = built(Preset::Corne, Letters::Spanish);
    assert_eq!(
        worn(&corne, "B00 D00 C00 D11 C11 RT3 RT1"),
        ["{Shift}", "-", "-", "‹`›", "‹´›", " ", "-"]
    );
}

#[test]
fn the_space_goes_under_the_right_thumb() {
    for (preset, id) in [
        (Preset::Ansi, "A03"),
        (Preset::Iso, "A03"),
        (Preset::Jis, "A04"),
        (Preset::Ortho4x12, "A06"),
        (Preset::Corne, "RT3"),
        (Preset::Sofle, "RT5"),
        (Preset::Ferris, "RT1"),
        (Preset::Ergodox, "RT1"),
    ] {
        let (found, _) = built(preset, preset.letters());
        assert_eq!(worn(&found, id), [" "], "{}", preset.name());
        let (empty, out) = built(preset, Letters::None);
        assert!(empty.keys().iter().all(|k| empty.legend(&k.id).is_none()));
        assert_eq!(out, []);
    }
}

#[test]
fn only_jis_takes_the_yen_and_the_extra_backslash() {
    for preset in Preset::ALL {
        let (found, out) = built(preset, Letters::Japanese);
        let jis = preset == Preset::Jis;
        // U13-C: B11 escribe también en ABNT2.
        let b11 = jis || preset == Preset::Abnt2;
        let text = |value: &str| Legend::Text(value.to_owned());
        for value in ["¥", "\\"] {
            let placed = found
                .keys()
                .iter()
                .any(|k| found.legend(&k.id) == Some(&text(value)));
            let expected = if value == "¥" { jis } else { b11 };
            assert_eq!(placed, expected, "{} {value}", preset.name());
        }
        assert_eq!(out.contains(&text("¥")), !jis, "{}", preset.name());
        // En los pequeños, `\` está en la capa de signos.
        let classic = matches!(preset, Preset::Ansi | Preset::Iso);
        assert_eq!(out.contains(&text("\\")), classic, "{}", preset.name());
    }
    for (preset, shift) in [(Preset::Ansi, "B11"), (Preset::Iso, "B11")] {
        let (found, _) = built(preset, Letters::Japanese);
        assert_eq!(
            worn(&found, &format!("E13 {shift}")),
            ["[Backspace]", "{Shift}"]
        );
    }
}
