//! U11-B: la ruta de cada grafema.

mod u11_eval_common;
use u11_eval_common::{board, counts_of, evaluate, exact, metric, shift, text};
use zka_core::evaluation::{analyze, AnalysisError, Frequencies, Metric, Options, ShiftHand};
use zka_core::keyboard::Finger::{Li, Lp, Rp, Rt};
use zka_core::keyboard::{Fingering, Function, Keyboard, Legend, Letters, Level, Preset, Slot};
use zka_core::statistics::Family;

/// T-094.1.
#[test]
fn a_capital_is_the_shift_of_the_other_hand_and_the_key() {
    let board = board(&[
        ("C01", Lp, text("a")),
        ("C04", Li, text("b")),
        ("B11", Rp, shift()),
    ]);
    let found = evaluate(&board, "Ab", &Options::default());
    assert_eq!(found.route("A"), Some(vec!["B11", "C01"]));
    assert_eq!(found.activations().unwrap().count(), Some(3));
    assert_eq!(found.graphemes().unwrap().count(), Some(2));
    assert_eq!(exact(found.keys_per_grapheme()), (3, 2));
    assert_eq!(metric(&found, Metric::Alternation), (1, 2));
    assert_eq!(metric(&found, Metric::Redirect), (0, 1));
}

fn iso() -> Keyboard {
    Preset::Iso
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap()
        .0
}

fn shifting(shift: ShiftHand) -> Options {
    Options {
        shift,
        ..Options::default()
    }
}

/// T-094.3.
#[test]
fn a_modifier_needs_a_finger_of_its_own() {
    let both = board(&[
        ("C01", Lp, text("a")),
        ("B99", Lp, shift()),
        ("B11", Rp, shift()),
    ]);
    let found = evaluate(&both, "aA", &Options::default());
    assert_eq!(found.route("A"), Some(vec!["B11", "C01"]));
    let found = evaluate(&both, "aA", &shifting(ShiftHand::Left));
    assert_eq!(found.route("A"), Some(vec!["B11", "C01"]));
    assert_eq!(found.fallbacks().unwrap().count(), Some(1));
    let only = board(&[("C01", Lp, text("a")), ("B99", Lp, shift())]);
    let found = evaluate(&only, "aA", &Options::default());
    assert_eq!(found.route("A"), None);
    assert_eq!(found.graphemes().unwrap().count(), Some(1));
}

/// ABC: Shift se pulsa en cada letra.
#[test]
fn shift_is_pressed_for_each_letter() {
    let found = evaluate(&iso(), "ABC", &Options::default());
    assert_eq!(found.activations().unwrap().count(), Some(6));
    assert_eq!(exact(found.keys_per_grapheme()), (6, 3));
}

#[test]
fn the_preferred_shift_is_the_one_asked_for() {
    for (shift, key, fallbacks) in [
        (ShiftHand::Opposite, "B11", 0),
        (ShiftHand::Right, "B11", 0),
        // A está en el meñique izquierdo, como el Shift izquierdo.
        (ShiftHand::Left, "B11", 1),
    ] {
        let found = evaluate(&iso(), "A", &shifting(shift));
        assert_eq!(found.route("A"), Some(vec![key, "C01"]), "{shift:?}");
        assert_eq!(found.fallbacks().unwrap().count(), Some(fallbacks));
    }
}

fn spanish(preset: Preset) -> Keyboard {
    preset
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap()
        .0
}

/// T-094.7 y los ejemplos de capa del encargo.
#[test]
fn altgr_layer_and_enter_are_pressed_before_the_key() {
    let corne = spanish(Preset::Corne);
    let found = evaluate(&corne, "1ç\n", &Options::default());
    assert_eq!(found.route("1"), Some(vec!["LT3", "D01"]));
    assert_eq!(found.route("ç"), Some(vec!["B11", "LT3", "C02"]));
    assert_eq!(found.route("\n"), Some(vec!["RT2"]));
    let found = evaluate(&iso(), "€@\n", &Options::default());
    assert_eq!(found.route("€"), Some(vec!["A04", "D03"]));
    assert_eq!(found.route("@"), Some(vec!["A04", "E02"]));
    assert_eq!(found.route("\n"), Some(vec!["C13"]));
}

/// T-094.7: Shift y AltGr a la vez, cada uno con su dedo.
#[test]
fn shift_and_altgr_need_different_fingers() {
    let keys = |altgr| {
        let mut built = board(&[
            ("C01", Lp, text("a")),
            ("B11", Rp, shift()),
            ("A04", altgr, Legend::Function(Function::AltGr)),
        ]);
        let slot = Slot::base(Level::ShiftAltGr);
        built.set_slot("C01", slot, Some(text("ª"))).unwrap();
        built
    };
    let found = evaluate(&keys(Rt), "ª", &Options::default());
    assert_eq!(found.route("ª"), Some(vec!["B11", "A04", "C01"]));
    for busy in [Rp, Lp] {
        let found = evaluate(&keys(busy), "ª", &Options::default());
        assert_eq!(found.route("ª"), None);
    }
}

/// Un nivel anulado no escribe la mayúscula.
#[test]
fn a_key_without_finger_writes_nothing() {
    let mut built = board(&[("C01", Lp, text("a")), ("C02", Li, text("b"))]);
    built.assign("C02", None).unwrap();
    let found = evaluate(&built, "ab", &Options::default());
    assert_eq!(found.route("a"), Some(vec!["C01"]));
    assert_eq!(found.route("b"), None);
}

#[test]
fn a_dead_key_writes_the_composed_letter_and_its_loose_mark() {
    let found = evaluate(&iso(), "¿Qué?", &Options::default());
    let routes: Vec<_> = ["¿", "Q", "u", "é", "?"]
        .map(|grapheme| found.route(grapheme).unwrap())
        .into();
    assert_eq!(
        routes,
        [
            vec!["B99", "E12"],
            vec!["B11", "D01"],
            vec!["D07"],
            vec!["C11", "D03"],
            vec!["B99", "E11"],
        ]
    );
    assert_eq!(found.activations().unwrap().count(), Some(9));
    let found = evaluate(&iso(), "´ü", &Options::default());
    assert_eq!(found.route("´"), Some(vec!["C11", "A03"]));
    assert_eq!(found.route("ü"), Some(vec!["B99", "C11", "D07"]));
    // Sin tecla muerta que lo componga, o con dos marcas, no hay ruta.
    let found = evaluate(&iso(), "ǘå", &Options::default());
    assert_eq!(found.route("ǘ"), None);
    assert_eq!(found.route("å"), None);
}

/// Menos pulsaciones, sin tecla muerta, manos preferidas, orden de las teclas
/// y orden de los sitios.
#[test]
fn between_routes_the_shortest_and_earliest_wins() {
    // Menos pulsaciones gana a estar antes.
    let mut built = board(&[
        ("B11", Rp, shift()),
        ("C01", Lp, text("x")),
        ("C02", Li, text("É")),
        ("C03", Li, text("e")),
        ("C11", Rp, Legend::Dead('´')),
    ]);
    built
        .set_slot("C01", Slot::base(Level::Shift), Some(text("é")))
        .unwrap();
    let found = evaluate(&built, "é", &Options::default());
    assert_eq!(found.route("é"), Some(vec!["B11", "C01"]));
    // Con las mismas pulsaciones, sin tecla muerta.
    assert_eq!(found.activations().unwrap().count(), Some(2));
    // Entre dos teclas, la primera.
    let two = board(&[("C01", Lp, text("a")), ("C02", Li, text("a"))]);
    let found = evaluate(&two, "a", &Options::default());
    assert_eq!(found.route("a"), Some(vec!["C01"]));
    // Antes la mano preferida que el orden: la `A` del meñique derecho deja al
    // Shift izquierdo, el que se pide.
    let two = board(&[
        ("B99", Lp, shift()),
        ("C01", Lp, text("a")),
        ("C10", Rp, text("a")),
        ("B11", Rp, shift()),
    ]);
    let found = evaluate(&two, "A", &shifting(ShiftHand::Left));
    assert_eq!(found.route("A"), Some(vec!["B99", "C10"]));
    assert_eq!(found.fallbacks().unwrap().count(), Some(0));
}

#[test]
fn a_chosen_key_limits_the_routes_of_its_grapheme() {
    let two = board(&[("C01", Lp, text("a")), ("C02", Li, text("a"))]);
    let choosing = |grapheme: &str, key: &str| Options {
        chosen: [(grapheme.to_owned(), key.to_owned())].into(),
        ..Options::default()
    };
    let found = evaluate(&two, "a", &choosing("a", "C02"));
    assert_eq!(found.route("a"), Some(vec!["C02"]));
    // La tecla en que acaba la ruta, también con tecla muerta.
    let found = evaluate(&iso(), "é", &choosing("é", "D03"));
    assert_eq!(found.route("é"), Some(vec!["C11", "D03"]));
    // Una tecla que no lo escribe no se puede elegir.
    let counts = counts_of(&["é"], &[Family::Unigrams]);
    let found = analyze(
        &iso(),
        &Frequencies::from_counts(&counts),
        &choosing("é", "D04"),
    );
    let not_typed = AnalysisError::KeyDoesNotType {
        key: "D04".to_owned(),
        grapheme: "é".to_owned(),
    };
    assert_eq!(found.unwrap_err(), not_typed);
}
