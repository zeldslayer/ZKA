//! Los teclados de fábrica: forma, digitación y letras.

use zka_core::keyboard::{Finger, Fingering, Keyboard, KeyboardError, Letters, Preset, Stagger};

fn plain(preset: Preset) -> Keyboard {
    preset
        .build(Letters::None, Fingering::Traditional)
        .unwrap()
        .0
}

#[test]
fn the_eight_presets_bring_their_shape_fingers_and_rests() {
    let row = Some(Stagger::Row);
    let column = Some(Stagger::Column);
    let grid = Some(Stagger::None);
    let expected = [
        ("ansi", 61, row, false),
        ("iso", 62, row, false),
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
