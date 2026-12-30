//! U13-D, punto 2: la carga por capa y nivel (Q155). Lo esperado, a mano, del
//! encargo.

mod u11_eval_common;
use u11_eval_common::{all_families, board, counts_of, evaluate, exact, shift, text};
use zka_core::evaluation::{analyze, Analysis, AnalysisError, Frequencies, Options, Split};
use zka_core::keyboard::Finger::{Li, Lp, Rp, Rt};
use zka_core::keyboard::{Fingering, Function, Keyboard, Legend, Letters, Level, Preset, Slot};

fn iso() -> Keyboard {
    Preset::Iso
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap()
        .0
}

/// Las teclas con pulsaciones en un nivel de la base.
fn pressed(keyboard: &Keyboard, found: &Analysis, level: Level) -> Vec<(String, u128)> {
    let keys = keyboard.keys().iter();
    let mut pressed: Vec<(String, u128)> = keys
        .filter_map(|key| {
            let amount = found.key_in(&key.id, Slot::base(level)).unwrap();
            let count = amount.count().unwrap();
            (count > 0).then(|| (key.id.clone(), count))
        })
        .collect();
    pressed.sort();
    pressed
}

fn listed(expected: &[(&str, u128)]) -> Vec<(String, u128)> {
    let owned = expected
        .iter()
        .map(|(id, count)| ((*id).to_owned(), *count));
    owned.collect()
}

/// Lo que se pulsa en Normal y en Shift, y nada en los otros dos niveles.
fn check(written: &str, options: &Options, plain: &[(&str, u128)], shift: &[(&str, u128)]) {
    let keyboard = iso();
    let found = evaluate(&keyboard, written, options);
    assert_eq!(
        pressed(&keyboard, &found, Level::Plain),
        listed(plain),
        "{written}"
    );
    assert_eq!(
        pressed(&keyboard, &found, Level::Shift),
        listed(shift),
        "{written}"
    );
    for other in [Level::AltGr, Level::ShiftAltGr] {
        assert_eq!(pressed(&keyboard, &found, other), listed(&[]), "{written}");
    }
}

fn caps() -> Options {
    Options {
        caps_lock: true,
        ..Options::default()
    }
}

#[test]
fn shift_counts_where_the_key_that_writes_is() {
    check(
        "aA1!\n",
        &Options::default(),
        &[("C01", 1), ("C13", 1), ("E01", 1)],
        &[("B11", 2), ("C01", 1), ("E01", 1)],
    );
    let found = evaluate(&iso(), "aA1!\n", &Options::default());
    let share = found.key_share_in("B11", Slot::base(Level::Shift));
    assert_eq!(exact(share), (2, 7));
    assert_eq!(found.key_in("no", Slot::PLAIN), None);
}

#[test]
fn a_dead_key_counts_in_its_own_place() {
    check(
        "áÁ",
        &Options::default(),
        &[("C01", 1), ("C11", 2)],
        &[("B11", 1), ("C01", 1)],
    );
}

#[test]
fn a_run_of_capitals_is_seen_in_shift_and_so_is_caps() {
    check("AB", &caps(), &[], &[("B05", 1), ("C00", 2), ("C01", 1)]);
    check(
        "ÁÉ",
        &caps(),
        &[("C11", 2)],
        &[("C00", 2), ("C01", 1), ("D03", 1)],
    );
}

/// La suma por todos los sitios es la carga de la tecla.
fn adds_up(keyboard: &Keyboard, found: &Analysis) {
    let layers: Vec<Option<&str>> = std::iter::once(None)
        .chain(keyboard.layers().into_iter().map(Some))
        .collect();
    for key in keyboard.keys() {
        // En medios: con la barra repartida puede haber mitades.
        let mut sum = 0;
        for &layer in &layers {
            for level in Level::ALL {
                let there = found.key_in(&key.id, Slot { layer, level }).unwrap();
                sum += there.doubled().unwrap();
            }
        }
        let all = found.key(&key.id).unwrap().doubled().unwrap();
        assert_eq!(sum, all, "{} {}", keyboard.name(), key.id);
    }
}

const WRITTEN: &str = "El Niño PIDIÓ 12 ¡YA! ¿Qué? ÁÉ ÜÑ @#€ {[x]} ^`~ \n\tZKA: \"a\" (b) 3+4=7\n";

#[test]
fn the_sites_of_each_key_add_up_to_its_load_on_every_factory_keyboard() {
    for preset in Preset::ALL {
        let keyboard = preset
            .build(preset.letters(), Fingering::Traditional)
            .unwrap()
            .0;
        for options in [Options::default(), caps()] {
            let found = counted(&keyboard, &options);
            let Some(found) = found else { continue };
            adds_up(&keyboard, &found);
            let by_thumb = found.by_thumb();
            if let Some(by_thumb) = by_thumb.filter(|it| it.split() == Split::Halves) {
                adds_up(&keyboard, by_thumb.left());
                adds_up(&keyboard, by_thumb.right());
            }
        }
    }
}

/// Sin Bloq Mayús no hay nada que analizar con esa opción.
fn counted(keyboard: &Keyboard, options: &Options) -> Option<Analysis> {
    let counts = counts_of(&[WRITTEN], &all_families());
    match analyze(keyboard, &Frequencies::from_counts(&counts), options) {
        Ok(found) => Some(found),
        Err(AnalysisError::NoCapsKey) => None,
        Err(error) => panic!("{}: {error}", keyboard.name()),
    }
}

#[test]
fn the_sites_of_a_layered_keyboard_add_up_and_the_layer_key_counts_in_its_layer() {
    let mut keyboard = board(&[
        ("C00", Lp, Legend::Function(Function::Caps)),
        ("C01", Li, text("a")),
        ("B11", Rp, shift()),
        (
            "A03",
            Rt,
            Legend::Function(Function::Layer("signos".into())),
        ),
    ]);
    let on = Slot::on("signos", Level::Plain);
    keyboard.set_slot("C01", on, Some(text("7"))).unwrap();
    let found = evaluate(&keyboard, "a7A AA", &caps());
    adds_up(&keyboard, &found);
    let there = |id, slot| found.key_in(id, slot).unwrap().count().unwrap();
    assert_eq!(there("A03", on), 1);
    assert_eq!(there("C01", on), 1);
    assert_eq!(there("A03", Slot::PLAIN), 0);
}
