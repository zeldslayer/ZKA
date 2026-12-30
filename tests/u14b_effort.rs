//! U14-B: el esfuerzo. Los valores son los de §8 del encargo.

mod u11_eval_common;
use u11_eval_common::{board, counts_of, evaluate, text};
#[allow(dead_code)]
mod u5_common;
use u5_common::{build, component, configuration};
use zka_core::composite::{Composite, Processing};
use zka_core::effort::{Factory, Formula, Profile};
use zka_core::evaluation::{
    analyze, key_effort, key_parts, Effort, Frequencies, LsbThreshold, Options, PairKind,
};
use zka_core::keyboard::Finger;
use zka_core::keyboard::Finger::{Li, Lt, Rt};
use zka_core::keyboard::{Fingering, Keyboard, Letters, Preset};
use zka_core::statistics::Family;

fn iso() -> Keyboard {
    Preset::Iso
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap()
        .0
}

/// La tecla que escribe ese carácter sin modificadores.
#[track_caller]
fn key(board: &Keyboard, written: char) -> String {
    let writes = |id: &str| {
        matches!(board.legend(id), Some(zka_core::keyboard::Legend::Text(text))
            if text == &written.to_string())
    };
    let found = board.keys().iter().find(|key| writes(&key.id));
    found.expect("hay tecla").id.clone()
}

#[track_caller]
fn close(found: f64, expected: f64) {
    assert!((found - expected).abs() < 1e-4, "{found} no es {expected}");
}

#[track_caller]
fn keys_cost(profile: &Profile, expected: [f64; 7]) {
    let board = iso();
    for (written, expected) in "fgeapbz".chars().zip(expected) {
        let found = key_effort(&board, profile, &key(&board, written)).unwrap();
        assert!(
            (found - expected).abs() < 1e-4,
            "{written}: {found} no es {expected}"
        );
    }
}

#[test]
fn each_key_costs_its_finger_weight_and_its_distance_from_the_rest() {
    keys_cost(
        &Profile::factory(Factory::Balanced),
        [1.0, 3.0, 2.3298, 1.6, 3.3889, 4.1623, 3.8627],
    );
}

#[test]
fn the_other_factory_profiles() {
    keys_cost(
        &Profile::factory(Factory::Light),
        [1.0, 3.0, 2.1180, 1.2, 2.5416, 4.1623, 2.8971],
    );
    keys_cost(
        &Profile::factory(Factory::Strength),
        [1.0, 3.0, 2.1180, 2.8, 5.9305, 4.1623, 6.7598],
    );
    keys_cost(
        &Profile::factory(Factory::Distance),
        [1.0, 2.0, 2.0308, 1.0, 2.0308, 2.8028, 2.1180],
    );
}

#[test]
fn the_formula_can_be_the_sum_or_logarithmic() {
    let mut profile = Profile::factory(Factory::Balanced);
    profile.formula = Formula::Sum;
    keys_cost(&profile, [1.0, 3.0, 2.75, 1.6, 4.0, 5.0, 4.8]);
    profile.formula = Formula::Log;
    keys_cost(&profile, [1.0, 2.5850, 2.2910, 1.6, 3.3324, 3.0574, 3.6345]);
}

/// Un índice en `a` y `b`, los dos pulgares con su reposo en `c` y `d`, y `e`
/// compartida: todo en una fila, a una `u` cada tecla.
fn thumb_board() -> Keyboard {
    let mut built = board(&[
        ("A01", Li, text("a")),
        ("A02", Li, text("b")),
        ("A03", Lt, text("c")),
        ("A04", Rt, text("d")),
        ("A05", Lt, text("e")),
    ]);
    built.set_rest(Li, Some("A01")).unwrap();
    built.set_rest(Lt, Some("A03")).unwrap();
    built.set_rest(Rt, Some("A04")).unwrap();
    built.set_shared_thumb("A05", true).unwrap();
    built
}

/// `e` está a 2 u del reposo izquierdo y a 1 del derecho, de lado: 5 y 3.
#[test]
fn a_key_shared_by_the_thumbs_costs_their_mean() {
    let balanced = Profile::factory(Factory::Balanced);
    let mut board = thumb_board();
    assert_eq!(key_effort(&board, &balanced, "A05"), Some(4.0));
    board.set_shared_thumb("A05", false).unwrap();
    assert_eq!(key_effort(&board, &balanced, "A05"), Some(5.0));
}

#[test]
fn a_key_without_finger_or_rest_has_no_effort() {
    let balanced = Profile::factory(Factory::Balanced);
    let mut board = thumb_board();
    board.set_rest(Rt, None).unwrap();
    assert_eq!(key_effort(&board, &balanced, "A05"), None);
    board.assign("A02", None).unwrap();
    assert_eq!(key_effort(&board, &balanced, "A02"), None);
}

fn on_iso(written: &str, options: &Options) -> Effort {
    let found = evaluate(&iso(), written, options);
    found.effort().expect("disponible").clone()
}

/// Lo que cuestan las teclas de cada texto de §8, sin dividir.
#[test]
fn every_press_costs_its_key_modifiers_and_dead_keys_too() {
    for (written, expected) in [
        ("ee", 4.6597),
        ("de", 3.4298),
        ("as", 2.9),
        ("sx", 4.4385),
        ("be", 6.4921),
        ("te", 5.1326),
        ("á", 6.4),
        ("A", 10.9666),
    ] {
        let found = on_iso(written, &Options::default()).keys.total;
        assert!(
            (found - expected).abs() < 1e-4,
            "{written}: {found} no es {expected}"
        );
    }
}

/// Cada cifra, por grafema escrito; por dedo suman las teclas.
#[test]
fn the_keys_part_is_per_grapheme_and_by_finger() {
    let found = on_iso("de", &Options::default());
    close(found.keys.mean().unwrap(), 3.4298 / 2.0);
    close(found.fingers[Finger::Lm as usize].total, 3.4298);
    assert_eq!(found.fingers[Finger::Li as usize].total, 0.0);
}

/// La barra, mitad con cada pulgar.
#[test]
fn a_shared_bar_costs_the_mean_of_both_thumbs() {
    close(on_iso("a b", &Options::default()).keys.total, 6.7623);
    // En una fila, `e` cuesta 5 con un pulgar y 3 con el otro.
    let found = evaluate(&thumb_board(), "e", &Options::default());
    let effort = found.effort().unwrap();
    assert_eq!(effort.keys.total, 4.0);
    assert_eq!(effort.fingers[Finger::Lt as usize].total, 2.5);
    assert_eq!(effort.fingers[Finger::Rt as usize].total, 1.5);
    let by_thumb = found.by_thumb().unwrap();
    assert_eq!(by_thumb.left().effort().unwrap().keys.total, 5.0);
    assert_eq!(by_thumb.right().effort().unwrap().keys.total, 3.0);
}

/// `(teclas, parejas)` y la única clase que castiga, sin dividir.
#[track_caller]
fn pairs_of(written: &str, options: &Options, expected: f64, kind: Option<PairKind>) {
    let found = on_iso(written, options);
    let pairs = found.pairs.expect("disponible").total;
    assert!(
        (pairs - expected).abs() < 1e-4,
        "{written}: parejas {pairs}, no {expected}"
    );
    let total = found.total.unwrap().total;
    assert!((total - found.keys.total - expected).abs() < 1e-4);
    for (own, cost) in PairKind::ALL.into_iter().zip(found.kinds.unwrap()) {
        let expected = if Some(own) == kind { expected } else { 0.0 };
        assert!(
            (cost.total - expected).abs() < 1e-4,
            "{written}: {own:?} {}",
            cost.total
        );
    }
}

/// El mismo dedo, con las filas que separan las dos teclas; repetir una no
/// castiga.
#[test]
fn two_keys_of_one_finger_in_a_row_are_penalised() {
    let options = Options::default();
    pairs_of("de", &options, 3.0, Some(PairKind::SameFinger));
    pairs_of("sx", &options, 3.0, Some(PairKind::SameFinger));
    pairs_of("ee", &options, 0.0, None);
}

#[test]
fn neighbouring_fingers_are_penalised_by_their_table() {
    let options = Options::default();
    pairs_of("as", &options, 0.5, Some(PairKind::PinkyRing));
    // Sin pulgares: la barra con una letra no castiga, ni las dos manos.
    pairs_of("a b", &options, 0.0, None);
    pairs_of("á", &options, 0.0, None);
    pairs_of("A", &options, 0.0, None);
}

#[test]
fn an_lsb_adds_its_penalty_from_the_threshold_of_the_options() {
    let options = Options::default();
    pairs_of("be", &options, 1.0, Some(PairKind::Lsb));
    pairs_of("te", &options, 1.0, Some(PairKind::Lsb));
    let wider = Options {
        lsb: LsbThreshold::from_hundredths(200).unwrap(),
        ..Options::default()
    };
    pairs_of("be", &wider, 0.0, None);
}

fn weightless() -> Profile {
    let mut profile = Profile::factory(Factory::Distance);
    profile.fingers = [0; 10];
    profile
}

/// Cero observado, no «indefinido».
#[test]
fn weights_and_tables_of_zero_give_zero() {
    let options = Options {
        effort: weightless(),
        ..Options::default()
    };
    let found = on_iso("de be", &options);
    assert_eq!(found.total.unwrap().mean(), Some(0.0));
}

#[test]
fn a_missing_rest_leaves_it_unavailable_only_if_it_is_needed() {
    let mut board = iso();
    board.set_rest(Finger::Lm, None).unwrap();
    let options = Options::default();
    assert!(evaluate(&board, "de", &options).effort().is_none());
    assert!(evaluate(&board, "as", &options).effort().is_some());
}

/// Sin las parejas del texto queda la parte de las teclas.
#[test]
fn without_bigrams_there_are_keys_but_no_total() {
    let counts = counts_of(&["de"], &[Family::Unigrams]);
    let frequencies = Frequencies::from_counts(&counts);
    let found = analyze(&iso(), &frequencies, &Options::default()).unwrap();
    let effort = found.effort().unwrap();
    close(effort.keys.total, 3.4298);
    assert_eq!(
        (effort.total, effort.pairs, effort.kinds),
        (None, None, None)
    );
}

/// Una mezcla, por tasas: `be` y `de` a partes iguales.
#[test]
fn a_mix_gives_rates() {
    let corpus = |written: &str| {
        let families = [Family::Unigrams, Family::Bigrams];
        build(configuration(&families), 4, &[written])
    };
    let parts = vec![
        (component("x", corpus("be")), 1.0),
        (component("y", corpus("de")), 1.0),
    ];
    let mix = Composite::mix(parts, Processing::MustMatch).unwrap();
    let frequencies = Frequencies::from_composite(&mix);
    let found = analyze(&iso(), &frequencies, &Options::default()).unwrap();
    let effort = found.effort().unwrap();
    close(effort.keys.mean().unwrap(), (6.4921 + 3.4298) / 4.0);
    close(effort.pairs.unwrap().mean().unwrap(), 1.0);
}

/// «Solo distancia»: las pulsaciones por carácter por uno más el alcance medio,
/// y ningún castigo.
#[test]
fn distance_only_is_the_presses_and_their_mean_reach() {
    let options = Options {
        effort: Profile::factory(Factory::Distance),
        ..Options::default()
    };
    for written in ["be de as", "Árbol ñoño, x2!"] {
        let found = evaluate(&iso(), written, &options);
        let effort = found.effort().unwrap();
        let presses = found.keys_per_grapheme().unwrap().ratio().unwrap();
        let reach = found.reach().unwrap().mean().unwrap();
        close(effort.keys.mean().unwrap(), presses * (1.0 + reach));
        assert_eq!(effort.pairs.unwrap().total, 0.0);
    }
}

/// `(teclas, castigo acumulado)` de las parejas que más pesan.
fn heaviest(board: &Keyboard, written: &str) -> Vec<(String, String, f64)> {
    let found = evaluate(board, written, &Options::default());
    let pairs = found.effort_heaviest().expect("disponible").into_iter();
    let owned = |id: &str| id.to_owned();
    pairs
        .map(|pair| (owned(pair.keys[0]), owned(pair.keys[1]), pair.cost.total))
        .collect()
}

#[test]
fn the_heaviest_pairs_add_up_their_penalty() {
    let board = iso();
    let pair = |a, b, total| (key(&board, a), key(&board, b), total);
    assert_eq!(
        heaviest(&board, "as de de"),
        [pair('d', 'e', 6.0), pair('a', 's', 0.5)]
    );
    // Con lo mismo, por orden de teclas: `e` está antes que `d`.
    assert_eq!(
        heaviest(&board, "de ed"),
        [pair('e', 'd', 3.0), pair('d', 'e', 3.0)]
    );
}

/// Con otros pesos, sin volver a analizar, también a medias entre los pulgares.
#[test]
fn the_same_analysis_can_be_weighed_with_another_profile() {
    let board = thumb_board();
    let found = evaluate(&board, "e", &Options::default());
    let distance = Profile::factory(Factory::Distance);
    let other = found.effort_with(&board, &distance).unwrap();
    assert_eq!(other.keys.total, 2.5);
    // El propio no cambia.
    assert_eq!(found.effort().unwrap().keys.total, 4.0);
}

/// Q190: carga menos objetivo, en puntos, y en total la mitad de la suma de sus
/// valores absolutos. No entra en el esfuerzo.
#[test]
fn a_target_load_gives_the_deviation_of_each_finger() {
    let mut profile = Profile::factory(Factory::Balanced);
    // Meñique izquierdo 30 %, anular izquierdo 70 %.
    profile.target = Some([3000, 7000, 0, 0, 0, 0, 0, 0, 0, 0]);
    let options = Options {
        effort: profile,
        ..Options::default()
    };
    // `a` es del meñique y `s`, del anular: 50 % y 50 %.
    let found = evaluate(&iso(), "as", &options);
    let deviation = found.target_deviation().unwrap();
    assert_eq!(deviation.fingers[0], 20.0);
    assert_eq!(deviation.fingers[1], -20.0);
    assert_eq!(deviation.total, 20.0);
    assert_eq!(
        found.effort().unwrap().total,
        evaluate(&iso(), "as", &Options::default())
            .effort()
            .unwrap()
            .total
    );
    let without = evaluate(&iso(), "as", &Options::default());
    assert!(without.target_deviation().is_none());
}

/// Para enseñar la fórmula: lo vertical y lo lateral de una tecla, ya pesados.
/// `b` es 4,1623 = 1 + √(1² + 3²), con el índice izquierdo.
#[test]
fn the_parts_of_a_key_are_given_for_the_example() {
    let parts = key_parts(&iso(), &Profile::default(), "B05").unwrap();
    assert_eq!(parts.finger, Finger::Li);
    assert!((parts.vertical - 1.0).abs() < 1e-4, "{}", parts.vertical);
    assert!((parts.lateral - 3.0).abs() < 1e-4, "{}", parts.lateral);
    // La que comparten los pulgares no vale de ejemplo: es una media.
    assert!(key_parts(&iso(), &Profile::default(), "A03").is_none());
}
