//! U14-A: recorrido, LSB, tijeras y filas. Los valores son los del encargo.

mod u11_eval_common;
use u11_eval_common::{board, counts_of, evaluate, exact, text};
#[allow(dead_code)]
mod u5_common;
use u5_common::{build, component, configuration};
use zka_core::composite::{Composite, Processing};
use zka_core::evaluation::{analyze, Analysis, Frequencies, LsbThreshold, Metric, Options};
use zka_core::keyboard::Finger::{Li, Lm, Lt, Ri};
use zka_core::keyboard::{
    Finger, Fingering, Geometry, Key, Keyboard, Legend, Letters, Preset, Recipe, Size,
};
use zka_core::statistics::Family;

fn built(preset: Preset) -> Keyboard {
    preset
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap()
        .0
}

fn iso(written: &str) -> Analysis {
    evaluate(&built(Preset::Iso), written, &Options::default())
}

#[track_caller]
fn close(found: f64, expected: f64) {
    assert!((found - expected).abs() < 1e-6, "{found} no es {expected}");
}

/// El recorrido sin dividir.
fn travelled(found: &Analysis) -> f64 {
    found.travel().expect("disponible").total.u
}

#[test]
fn each_press_goes_from_the_rest_and_back() {
    close(travelled(&iso("de")), 2.0615528);
}

/// Q167: repetir una tecla no suma nada.
#[test]
fn the_same_key_again_adds_nothing() {
    close(travelled(&iso("ee")), 2.0615528);
}

/// Los valores de §6 para el ISO de fábrica: el recorrido sin dividir.
#[test]
fn the_travel_of_the_examples_of_the_brief() {
    for (written, expected) in [
        ("de", 2.0615528),
        ("ee", 2.0615528),
        ("rt", 3.2807764),
        ("be", 5.6671039),
        ("eb", 5.6671039),
        ("cw", 4.2976208),
        ("ex", 4.2976208),
        ("te", 4.5615528),
        ("gd", 2.0),
        ("sc", 2.2360680),
        ("rd", 2.0615528),
        ("fe", 2.0615528),
        ("aq", 2.0615528),
        ("fj", 0.0),
    ] {
        let found = travelled(&iso(written));
        assert!(
            (found - expected).abs() < 1e-6,
            "{written}: {found} no es {expected}"
        );
    }
}

/// En una fila, a una `u` cada una: `a`, `b` del índice y `c`, `d` del pulgar.
fn row_board() -> Keyboard {
    let mut built = board(&[
        ("A01", Li, text("a")),
        ("A02", Li, text("b")),
        ("A03", Lt, text("c")),
        ("A04", Lt, text("d")),
    ]);
    built.set_rest(Li, Some("A01")).unwrap();
    built.set_rest(Lt, Some("A03")).unwrap();
    built
}

/// `b` va y vuelve 2 u y `d`, otras 2, sobre dos grafemas.
#[test]
fn the_travel_is_per_grapheme_in_all_without_thumbs_and_by_finger() {
    let found = evaluate(&row_board(), "bd", &Options::default());
    let travel = found.travel().unwrap();
    assert_eq!(travel.total.mean(), Some(2.0));
    assert_eq!(travel.without_thumbs.mean(), Some(1.0));
    for (finger, length) in Finger::ALL.into_iter().zip(travel.fingers) {
        let expected = if finger == Li || finger == Lt {
            1.0
        } else {
            0.0
        };
        assert_eq!(length.mean(), Some(expected), "{}", finger.code());
    }
}

/// Alcance medio: `Σ d(p, h) / A`, sin contar las parejas.
#[test]
fn the_mean_reach_is_per_press() {
    let found = evaluate(&row_board(), "bbd", &Options::default());
    let reach = found.reach().unwrap();
    assert_eq!(reach.u, 3.0);
    assert_eq!(reach.mean(), Some(1.0));
}

/// §6: cuáles de los ejemplos son LSB en el ISO. `B` es 1.
#[test]
fn the_lsb_of_the_examples_of_the_brief() {
    let lsb = ["be", "eb", "te", "gd"];
    for written in [
        "de", "ee", "rt", "be", "eb", "cw", "ex", "te", "gd", "sc", "rd", "fe", "aq", "fj",
    ] {
        let expected = u128::from(lsb.contains(&written));
        let found = exact(iso(written).metric(Metric::Lsb));
        assert_eq!(found, (expected, 1), "{written}");
    }
}

#[test]
fn the_lsb_threshold_can_be_chosen_from_a_quarter_to_three() {
    let options = Options {
        lsb: LsbThreshold::from_hundredths(125).unwrap(),
        ..Options::default()
    };
    for (written, expected) in [("te", 0), ("gd", 0), ("be", 1)] {
        let found = evaluate(&built(Preset::Iso), written, &options);
        assert_eq!(exact(found.metric(Metric::Lsb)), (expected, 1), "{written}");
    }
    assert_eq!(LsbThreshold::default().hundredths(), 100);
    for allowed in [25, 101, 300] {
        assert_eq!(
            LsbThreshold::from_hundredths(allowed).map(LsbThreshold::hundredths),
            Some(allowed)
        );
    }
    for refused in [0, 24, 301] {
        assert_eq!(LsbThreshold::from_hundredths(refused), None);
    }
}

/// §6: en las partidas y la cuadrícula la columna interior separa más.
#[test]
fn a_column_stagger_gives_lsb_with_the_inner_column() {
    for preset in [Preset::Ortho4x12, Preset::Corne, Preset::Sofle] {
        let keyboard = built(preset);
        for written in ["be", "te", "gd", "ni"] {
            let found = evaluate(&keyboard, written, &Options::default());
            assert_eq!(
                exact(found.metric(Metric::Lsb)),
                (1, 1),
                "{preset:?} {written}"
            );
        }
    }
    assert_eq!(exact(iso("ni").metric(Metric::Lsb)), (0, 1));
}

/// §6: las tijeras de los ejemplos en el ISO; `(una, dos o más, de la una
/// con el medio o el anular abajo, de las dos o más)`.
#[test]
fn the_scissors_of_the_examples_of_the_brief() {
    let none = [0, 0, 0, 0];
    for (written, expected) in [
        ("de", none),
        ("ee", none),
        ("rt", none),
        ("be", [0, 1, 0, 0]),
        ("eb", [0, 1, 0, 0]),
        ("cw", [0, 1, 0, 1]),
        ("ex", [0, 1, 0, 1]),
        ("te", none),
        ("gd", none),
        ("sc", [1, 0, 1, 0]),
        ("rd", [1, 0, 1, 0]),
        ("fe", [1, 0, 0, 0]),
        ("aq", none),
        ("fj", none),
    ] {
        let found = iso(written);
        let counted = [
            Metric::ScissorsOne,
            Metric::ScissorsTwo,
            Metric::ScissorsOneMiddleDown,
            Metric::ScissorsTwoMiddleDown,
        ]
        .map(|metric| exact(found.metric(metric)));
        assert_eq!(counted, expected.map(|count| (count, 1)), "{written}");
    }
}

#[test]
fn a_column_stagger_gives_two_row_scissors() {
    for preset in [Preset::Ortho4x12, Preset::Corne, Preset::Sofle] {
        let keyboard = built(preset);
        for written in ["be", "cw", "ex"] {
            let found = evaluate(&keyboard, written, &Options::default());
            assert_eq!(
                exact(found.metric(Metric::ScissorsTwo)),
                (1, 1),
                "{preset:?} {written}"
            );
        }
    }
}

/// `(dos arriba, una arriba, reposo, una abajo, dos abajo, pulgares)` y A.
#[track_caller]
fn rows(found: &Analysis, expected: [u128; 6], presses: u128) {
    let rows = found.rows().expect("disponible");
    let shares = [
        rows.two_up,
        rows.one_up,
        rows.home,
        rows.one_down,
        rows.two_down,
        rows.thumbs,
    ];
    let shares = shares.map(|share| exact(Some(share)));
    assert_eq!(shares, expected.map(|count| (count, presses)));
}

/// Q175: de `de be`, la `d` en reposo, las dos `e` una arriba, la `b` una
/// abajo y el espacio, pulgar.
#[test]
fn each_press_has_its_row_from_the_rest_of_its_finger() {
    rows(&iso("de be"), [0, 2, 1, 1, 0, 1], 5);
    rows(&iso("1"), [1, 0, 0, 0, 0, 0], 1);
}

const OF_PAIRS: [Metric; 5] = [
    Metric::Lsb,
    Metric::ScissorsOne,
    Metric::ScissorsOneMiddleDown,
    Metric::ScissorsTwo,
    Metric::ScissorsTwoMiddleDown,
];

/// Q168: un dedo que pulsa y no tiene reposo deja sin cifras lo que se mide
/// desde él, y se dice cuál falta; lo demás no cambia.
#[test]
fn a_pressing_finger_without_rest_leaves_the_distances_unavailable() {
    let mut keyboard = built(Preset::Iso);
    keyboard.set_rest(Lm, None).unwrap();
    keyboard.set_rest(Ri, None).unwrap();
    let found = evaluate(&keyboard, "de", &Options::default());
    assert_eq!(found.unrested(), [Lm]);
    assert_eq!(found.travel(), None);
    assert_eq!(found.reach(), None);
    assert_eq!(found.rows(), None);
    for metric in OF_PAIRS {
        assert_eq!(found.metric(metric), None, "{metric:?}");
        assert_eq!(found.per_thousand(metric), None);
    }
    assert_eq!(exact(found.metric(Metric::Sfb)), (1, 1));
    assert_eq!(exact(found.finger(Lm)), (2, 2));
    // Un dedo que no pulsa nada no importa.
    let found = evaluate(&keyboard, "aq", &Options::default());
    assert!(found.unrested().is_empty());
    assert!(found.travel().is_some() && found.metric(Metric::Lsb).is_some());
}

/// Sin las parejas no se sabe el recorrido ni lo que sale de ellas; el alcance
/// y las filas, sí.
#[test]
fn without_bigrams_there_is_reach_and_rows_but_no_travel() {
    let counts = counts_of(&["de"], &[Family::Unigrams]);
    let found = analyze(
        &built(Preset::Iso),
        &Frequencies::from_counts(&counts),
        &Options::default(),
    )
    .unwrap();
    assert_eq!(found.travel(), None);
    assert_eq!(found.metric(Metric::Lsb), None);
    assert!(found.reach().is_some() && found.rows().is_some());
}

fn measured(keyboard: &Keyboard, texts: &[&str]) -> Analysis {
    let counts = counts_of(texts, &u11_eval_common::all_families());
    let frequencies = Frequencies::from_counts(&counts);
    analyze(keyboard, &frequencies, &Options::default()).unwrap()
}

/// Las parejas de una métrica, `(primera, segunda, sucesos, B)`.
fn heaviest(found: &Analysis, metric: Metric) -> Vec<(String, String, u128, u128)> {
    let pairs = found.heaviest(metric).expect("disponible");
    pairs
        .into_iter()
        .map(|pair| {
            let [one, other] = pair.keys.map(str::to_owned);
            let (part, whole) = exact(Some(pair.share));
            (one, other, part, whole)
        })
        .collect()
}

fn pair(one: &str, other: &str, part: u128, whole: u128) -> (String, String, u128, u128) {
    (one.to_owned(), other.to_owned(), part, whole)
}

#[test]
fn the_heaviest_pairs_go_by_times_and_then_by_the_order_of_their_keys() {
    let keyboard = built(Preset::Iso);
    let found = measured(&keyboard, &["be", "be", "te", "eb"]);
    assert_eq!(
        heaviest(&found, Metric::Lsb),
        [
            pair("B05", "D03", 2, 4),
            pair("D03", "B05", 1, 4),
            pair("D05", "D03", 1, 4),
        ]
    );
    assert_eq!(
        heaviest(&found, Metric::ScissorsTwo),
        [pair("B05", "D03", 2, 4), pair("D03", "B05", 1, 4)]
    );
    assert_eq!(found.heaviest(Metric::Sfb), None);
}

/// Cuatro teclas del medio y cuatro del índice en una fila: quince parejas que
/// se separan.
#[test]
fn at_most_ten_pairs_are_given() {
    let letters = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let ids = ["A01", "A02", "A03", "A04", "A05", "A06", "A07", "A08"];
    let keys: Vec<_> = (0..8)
        .map(|at| (ids[at], if at < 4 { Lm } else { Li }, text(letters[at])))
        .collect();
    let mut keyboard = board(&keys);
    keyboard.set_rest(Lm, Some("A04")).unwrap();
    keyboard.set_rest(Li, Some("A05")).unwrap();
    let texts: Vec<String> = letters[..4]
        .iter()
        .flat_map(|outer| {
            letters[4..]
                .iter()
                .map(move |inner| format!("{outer}{inner}"))
        })
        .collect();
    let mut texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    texts.push("ah");
    let found = measured(&keyboard, &texts);
    let pairs = heaviest(&found, Metric::Lsb);
    assert_eq!(pairs.len(), 10);
    assert_eq!(pairs[0], pair("A01", "A08", 2, 17));
    assert_eq!(pairs[1], pair("A01", "A05", 1, 17));
}

/// Lo que no se escribe y el final de un documento devuelven el dedo a su
/// reposo: no unen lo de un lado con lo del otro.
#[test]
fn what_cannot_be_typed_and_the_end_of_a_document_join_nothing() {
    let keyboard = built(Preset::Iso);
    for texts in [&["b☃e"][..], &["b", "e"][..]] {
        let found = measured(&keyboard, texts);
        close(travelled(&found), 5.6671039);
        assert_eq!(exact(found.metric(Metric::Lsb)), (0, 0), "{texts:?}");
    }
}

/// Con una mezcla, por grafema: `be` y `de` a partes iguales.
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
    let found = analyze(&built(Preset::Iso), &frequencies, &Options::default()).unwrap();
    let travel = found.travel().unwrap().total;
    close(travel.mean().unwrap(), (5.6671039 + 2.0615528) / 4.0);
    close(found.metric(Metric::Lsb).unwrap().ratio().unwrap(), 0.5);
}

/// Las coordenadas de una mano giran con ella: `be` dibujado a 30 grados, con
/// ese ángulo en la mano, da lo mismo.
#[test]
fn a_turned_hand_is_measured_in_its_own_axes() {
    let turned = |angle: f64| {
        let (sin, cos) = angle.to_radians().sin_cos();
        // Id, sitio sin girar, dedo y letra: los del ISO.
        let keys = [
            ("B05", (6.75, 3.5), Li, "b"),
            ("C04", (5.25, 2.5), Li, "f"),
            ("D03", (4.0, 1.5), Lm, "e"),
            ("C03", (4.25, 2.5), Lm, "d"),
        ];
        let geometry = Geometry {
            stagger: None,
            split: None,
            left_angle: angle,
            right_angle: 0.0,
            keys: keys
                .iter()
                .map(|(id, (x, y), ..)| Key {
                    id: (*id).to_owned(),
                    x: cos * x - sin * y,
                    y: sin * x + cos * y,
                    w: 1.0,
                    h: 1.0,
                    angle,
                    extra: None,
                    shared_thumb: false,
                })
                .collect(),
        };
        let mut keyboard = Keyboard::new("girado", geometry).unwrap();
        for (id, _, finger, letter) in keys {
            keyboard.assign(id, Some(finger)).unwrap();
            keyboard.set_legend(id, Some(text(letter))).unwrap();
        }
        keyboard.set_rest(Li, Some("C04")).unwrap();
        keyboard.set_rest(Lm, Some("C03")).unwrap();
        keyboard
    };
    for angle in [0.0, 30.0, -90.0] {
        let found = evaluate(&turned(angle), "be", &Options::default());
        close(travelled(&found), 5.6671039);
        assert_eq!(exact(found.metric(Metric::Lsb)), (1, 1), "{angle}");
        assert_eq!(exact(found.metric(Metric::ScissorsTwo)), (1, 1), "{angle}");
        rows(&found, [0, 1, 0, 1, 0, 0], 2);
    }
}

/// §6: en las recetas de fábrica, ningún dedo con teclas que se pulsen se
/// queda sin reposo.
#[test]
fn every_factory_recipe_rests_the_fingers_that_type() {
    let mut built = 0;
    let mut without = Vec::new();
    for shape in Preset::ALL {
        for size in Size::ALL {
            for letters in Letters::ALL {
                for fingering in [Fingering::Traditional, Fingering::Symmetric] {
                    let recipe = Recipe {
                        shape,
                        size,
                        letters,
                        fingering,
                    };
                    if recipe.refusal().is_some() {
                        continue;
                    }
                    built += 1;
                    let keyboard = recipe.build().unwrap().0;
                    for key in keyboard.keys() {
                        let types = keyboard
                            .slots(&key.id)
                            .iter()
                            .any(|(_, legend)| !matches!(legend, Legend::Label(_)));
                        let Some(finger) = keyboard.finger(&key.id).filter(|_| types) else {
                            continue;
                        };
                        if keyboard.rest(finger).is_none() {
                            without.push((recipe, finger));
                        }
                    }
                }
            }
        }
    }
    assert!(built > 50, "{built}");
    assert_eq!(without, []);
}

/// `e b` y `b e` valen 7/60 cada una; el ruido de la coma flotante no decide
/// cuál va antes, sino el orden de sus teclas.
#[test]
fn in_a_mix_equal_rates_go_by_the_order_of_their_keys() {
    let corpus = |texts: &[&str]| {
        let families = [Family::Unigrams, Family::Bigrams];
        build(configuration(&families), 4, texts)
    };
    let parts = vec![
        (component("x", corpus(&["tE", "eb", "TE"])), 0.7),
        (component("y", corpus(&["TE", "Be", "Be"])), 0.2),
        (component("w", corpus(&["be"])), 0.1),
    ];
    let mix = Composite::mix(parts, Processing::MustMatch).unwrap();
    let frequencies = Frequencies::from_composite(&mix);
    let found = analyze(&built(Preset::Iso), &frequencies, &Options::default()).unwrap();
    for metric in [Metric::Lsb, Metric::ScissorsTwo] {
        let pairs = found.heaviest(metric).unwrap();
        let first: Vec<[&str; 2]> = pairs.iter().take(2).map(|pair| pair.keys).collect();
        for pair in &pairs[..2] {
            close(pair.share.part.value(), 7.0 / 60.0);
        }
        assert_eq!(first, [["D03", "B05"], ["B05", "D03"]], "{metric:?}");
    }
}
