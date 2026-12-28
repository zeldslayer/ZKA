//! U11-A: niveles, capas y funciones de cada tecla.

mod u10_common;
use u10_common::{board, key};
use zka_core::keyboard::{Function, Keyboard, KeyboardError, Legend, Level, Slot, DEAD_KEYS};

fn text(value: &str) -> Legend {
    Legend::Text(value.to_owned())
}

fn two() -> Keyboard {
    board(vec![key("C01", 0.0, 0.0), key("C02", 1.0, 0.0)])
}

const SHIFT: Slot = Slot::base(Level::Shift);
const ALTGR: Slot = Slot::base(Level::AltGr);
const SHIFT_ALTGR: Slot = Slot::base(Level::ShiftAltGr);

#[test]
fn a_key_holds_one_thing_on_each_of_its_four_levels() {
    let mut found = two();
    found.set_slot("C01", Slot::PLAIN, Some(text("1"))).unwrap();
    found.set_slot("C01", SHIFT, Some(text("!"))).unwrap();
    found.set_slot("C01", ALTGR, Some(text("|"))).unwrap();
    found.set_slot("C01", SHIFT_ALTGR, Some(text("¡"))).unwrap();
    assert_eq!(found.legend("C01"), Some(&text("1")));
    assert_eq!(found.explicit("C01", SHIFT), Some(&text("!")));
    assert_eq!(found.explicit("C01", ALTGR), Some(&text("|")));
    assert_eq!(found.explicit("C01", SHIFT_ALTGR), Some(&text("¡")));
    found.set_slot("C01", ALTGR, None).unwrap();
    assert_eq!(found.explicit("C01", ALTGR), None);
    assert_eq!(found.explicit("C02", SHIFT), None);
    let names: Vec<&str> = Level::ALL.iter().map(|level| level.name()).collect();
    assert_eq!(names, ["plain", "shift", "altgr", "shift-altgr"]);
    assert_eq!(Level::from_name("shift-altgr"), Some(Level::ShiftAltGr));
}

#[test]
fn an_empty_shift_level_writes_the_capital_without_keeping_it() {
    let mut found = two();
    for (plain, capital) in [
        ("a", Some("A")),
        ("ñ", Some("Ñ")),
        ("ç", Some("Ç")),
        // Sin mayúscula, o con una de más de un carácter.
        ("1", None),
        ("º", None),
        ("ß", None),
        ("A", None),
        (" ", None),
        // Más de un carácter.
        ("q\u{301}", None),
    ] {
        found.set_legend("C01", Some(text(plain))).unwrap();
        found.set_slot("C01", ALTGR, Some(text(plain))).unwrap();
        for slot in [SHIFT, SHIFT_ALTGR] {
            assert_eq!(found.effective("C01", slot), capital.map(text), "{plain}");
            assert_eq!(found.explicit("C01", slot), None);
        }
        assert_eq!(found.effective("C01", Slot::PLAIN), Some(text(plain)));
    }
    found.set_legend("C01", Some(text("a"))).unwrap();
    found.set_slot("C01", ALTGR, None).unwrap();
    // Se sustituye por otra cosa.
    found.set_slot("C01", SHIFT, Some(text("?"))).unwrap();
    assert_eq!(found.effective("C01", SHIFT), Some(text("?")));
    found.set_slot("C01", SHIFT, None).unwrap();
    assert_eq!(found.effective("C01", SHIFT), Some(text("A")));
    // Un rótulo no tiene mayúscula.
    found
        .set_legend("C01", Some(Legend::Label("a".into())))
        .unwrap();
    assert_eq!(found.effective("C01", SHIFT), None);
    // Todo lo que escribe la tecla, en el orden de los sitios.
    found.set_legend("C01", Some(text("e"))).unwrap();
    found.set_slot("C01", ALTGR, Some(text("€"))).unwrap();
    let all = [
        (Slot::PLAIN, text("e")),
        (SHIFT, text("E")),
        (ALTGR, text("€")),
    ];
    assert_eq!(found.slots("C01"), all);
}

#[test]
fn a_shift_level_can_be_silenced_or_cleared() {
    let mut found = two();
    found.set_legend("C01", Some(text("a"))).unwrap();
    found.silence("C01", SHIFT).unwrap();
    assert!(found.is_silenced("C01", SHIFT));
    assert_eq!(found.effective("C01", SHIFT), None);
    assert_eq!(found.explicit("C01", SHIFT), None);
    // Sigue anulado aunque cambie la letra, hasta que se quita.
    found.set_legend("C01", Some(text("b"))).unwrap();
    assert_eq!(found.effective("C01", SHIFT), None);
    found.set_slot("C01", SHIFT, None).unwrap();
    assert_eq!(found.effective("C01", SHIFT), Some(text("B")));
    // `clear` deja el sitio sin escribir nada: anula si hace falta.
    found.clear("C01", SHIFT).unwrap();
    assert!(found.is_silenced("C01", SHIFT));
    found.set_slot("C01", SHIFT, Some(text("?"))).unwrap();
    found.clear("C01", SHIFT).unwrap();
    assert!(found.is_silenced("C01", SHIFT));
    found.set_legend("C02", Some(text("1"))).unwrap();
    found.set_slot("C02", SHIFT, Some(text("!"))).unwrap();
    found.clear("C02", SHIFT).unwrap();
    assert!(!found.is_silenced("C02", SHIFT));
    assert_eq!(found.effective("C02", SHIFT), None);
    // Solo se anula un nivel con mayúscula.
    for slot in [Slot::PLAIN, ALTGR] {
        let error = found.silence("C01", slot).unwrap_err();
        assert_eq!(error, KeyboardError::Silence("C01".to_owned()));
    }
}

#[test]
fn a_level_can_be_a_dead_key_of_the_thirteen() {
    let mut found = two();
    // La marca suelta y su combinante.
    let table = [
        ('´', '\u{301}'),
        ('`', '\u{300}'),
        ('¨', '\u{308}'),
        ('^', '\u{302}'),
        ('~', '\u{303}'),
        ('¸', '\u{327}'),
        ('ˇ', '\u{30c}'),
        ('°', '\u{30a}'),
        ('˘', '\u{306}'),
        ('˛', '\u{328}'),
        ('˙', '\u{307}'),
        ('˝', '\u{30b}'),
        ('¯', '\u{304}'),
    ];
    assert_eq!(DEAD_KEYS, table);
    for (dead, _) in table {
        found
            .set_slot("C01", SHIFT, Some(Legend::Dead(dead)))
            .unwrap();
        assert_eq!(found.effective("C01", SHIFT), Some(Legend::Dead(dead)));
    }
    for bad in ['a', '\'', '\u{301}', '"'] {
        let error = found
            .set_slot("C01", SHIFT, Some(Legend::Dead(bad)))
            .unwrap_err();
        assert_eq!(error, KeyboardError::Dead("C01".to_owned()), "{bad:?}");
    }
    // Una tecla muerta no tiene mayúscula.
    found.set_slot("C01", SHIFT, None).unwrap();
    found.set_legend("C01", Some(Legend::Dead('´'))).unwrap();
    assert_eq!(found.effective("C01", SHIFT), None);
}

fn function(function: Function) -> Option<Legend> {
    Some(Legend::Function(function))
}

#[test]
fn enter_goes_on_any_level_and_the_held_functions_fill_their_key() {
    let mut found = two();
    for level in Level::ALL {
        let slot = Slot::base(level);
        found
            .set_slot("C02", slot, function(Function::Enter))
            .unwrap();
        assert_eq!(found.effective("C02", slot), function(Function::Enter));
    }
    for held in [Function::Shift, Function::AltGr, Function::Caps] {
        let mut found = two();
        // Solo en plain.
        for level in [Level::Shift, Level::AltGr, Level::ShiftAltGr] {
            let error = found
                .set_slot("C01", Slot::base(level), function(held.clone()))
                .unwrap_err();
            assert_eq!(error, KeyboardError::HoldSlot("C01".to_owned()));
        }
        // Y sin nada más, puesto antes o después.
        found.set_legend("C01", Some(text("a"))).unwrap();
        found.set_legend("C01", function(held.clone())).unwrap();
        assert_eq!(
            found.slots("C01"),
            [(Slot::PLAIN, Legend::Function(held.clone()))]
        );
        let busy = KeyboardError::HoldKey("C01".to_owned());
        assert_eq!(
            found.set_slot("C01", ALTGR, Some(text("x"))),
            Err(busy.clone())
        );
        assert_eq!(found.silence("C01", SHIFT), Err(busy.clone()));
        found.set_slot("C02", ALTGR, Some(text("x"))).unwrap();
        assert_eq!(
            found.set_legend("C02", function(held)),
            Err(KeyboardError::HoldKey("C02".to_owned()))
        );
        assert_eq!(found.legend("C02"), None);
    }
}

fn layer(name: &str) -> Option<Legend> {
    function(Function::Layer(name.to_owned()))
}

#[test]
fn layers_have_their_own_four_levels_and_exist_while_used() {
    let mut found = two();
    assert_eq!(found.layers(), [""; 0]);
    let on = |level| Slot::on("signos", level);
    found
        .set_slot("C01", on(Level::Plain), Some(text("é")))
        .unwrap();
    found
        .set_slot("C01", on(Level::AltGr), Some(text("1")))
        .unwrap();
    assert_eq!(found.effective("C01", on(Level::Shift)), Some(text("É")));
    assert_eq!(found.effective("C01", Slot::PLAIN), None);
    assert_eq!(found.layers(), ["signos"]);
    let all: Vec<Slot> = found
        .slots("C01")
        .into_iter()
        .map(|(slot, _)| slot)
        .collect();
    assert_eq!(all, [on(Level::Plain), on(Level::Shift), on(Level::AltGr)]);
    // La tecla que la activa también la hace existir.
    found.set_legend("C02", layer("a_1-z")).unwrap();
    assert_eq!(found.layers(), ["a_1-z", "signos"]);
    found.set_legend("C02", None).unwrap();
    found.set_slot("C01", on(Level::Plain), None).unwrap();
    found.set_slot("C01", on(Level::AltGr), None).unwrap();
    assert_eq!(found.layers(), [""; 0]);
}

#[test]
fn a_layer_is_named_well_and_there_are_eight_at_most() {
    let mut found = two();
    let longest = "a".repeat(20);
    for name in ["", "base", "Signos", "a b", "ñ", &"a".repeat(21)] {
        let expected = Err(KeyboardError::LayerName(name.to_owned()));
        let slot = Slot::on(name, Level::Plain);
        assert_eq!(found.set_slot("C01", slot, Some(text("x"))), expected);
        assert_eq!(found.set_legend("C01", layer(name)), expected);
    }
    for name in ["1", "2", "3", "4", "5", "6", "7", &longest] {
        let slot = Slot::on(name, Level::Plain);
        found.set_slot("C01", slot, Some(text("x"))).unwrap();
    }
    found.set_legend("C02", layer("ocho")).unwrap_err();
    found.set_legend("C02", layer("7")).unwrap();
    assert_eq!(found.layers().len(), 8);
    let ninth = Slot::on("9", Level::Plain);
    assert_eq!(
        found.set_slot("C01", ninth, Some(text("x"))),
        Err(KeyboardError::Layers)
    );
    assert_eq!(found.layers().len(), 8);
}

#[test]
fn a_layer_key_holds_nothing_in_any_layer() {
    let mut found = two();
    let on = Slot::on("signos", Level::Plain);
    found.set_slot("C01", on, Some(text("x"))).unwrap();
    let busy = |id: &str| Err(KeyboardError::HoldKey(id.to_owned()));
    assert_eq!(found.set_legend("C01", layer("signos")), busy("C01"));
    found.set_legend("C02", layer("signos")).unwrap();
    assert_eq!(found.set_slot("C02", on, Some(text("x"))), busy("C02"));
    // Las funciones que se mantienen no van en una capa; Enter, sí.
    let error = found.set_slot("C01", on, function(Function::Shift));
    assert_eq!(error, Err(KeyboardError::HoldSlot("C01".to_owned())));
    found
        .set_slot("C01", on, function(Function::Enter))
        .unwrap();
}

#[test]
fn keys_swap_the_four_levels_of_a_layer_or_one_level() {
    let mut found = two();
    let on = Slot::on("signos", Level::Plain);
    found.set_legend("C01", Some(text("a"))).unwrap();
    found.silence("C01", SHIFT).unwrap();
    found.set_slot("C01", on, Some(text("1"))).unwrap();
    found.set_legend("C02", Some(text("b"))).unwrap();
    found.set_slot("C02", ALTGR, Some(text("x"))).unwrap();

    // Solo la base: lo de las capas no se mueve.
    found.swap("C01", "C02").unwrap();
    assert_eq!(found.legend("C01"), Some(&text("b")));
    assert_eq!(found.effective("C01", SHIFT), Some(text("B")));
    assert_eq!(found.explicit("C01", ALTGR), Some(&text("x")));
    assert!(found.is_silenced("C02", SHIFT));
    assert_eq!(found.explicit("C01", on), Some(&text("1")));

    found.swap_layer("C01", "C02", Some("signos")).unwrap();
    assert_eq!(found.explicit("C02", on), Some(&text("1")));
    assert_eq!(found.explicit("C01", on), None);
    assert_eq!(found.legend("C01"), Some(&text("b")));

    found.swap_slot("C01", "C02", ALTGR).unwrap();
    assert_eq!(found.explicit("C02", ALTGR), Some(&text("x")));
    assert_eq!(found.legend("C02"), Some(&text("a")));

    // Si una tecla quedara mal, no cambia ninguna.
    found
        .set_legend("C01", function(Function::Shift))
        .unwrap_err();
    found.clear("C01", ALTGR).unwrap();
    found.set_slot("C01", SHIFT, None).unwrap();
    found.set_legend("C01", function(Function::Shift)).unwrap();
    let before = found.clone();
    let busy = Err(KeyboardError::HoldKey("C01".to_owned()));
    assert_eq!(found.swap_layer("C02", "C01", Some("signos")), busy);
    assert_eq!(found.swap_slot("C01", "C02", ALTGR), busy);
    assert_eq!(found, before);
    let unknown = Err(KeyboardError::UnknownKey("Z9".to_owned()));
    assert_eq!(found.swap_slot("C01", "Z9", ALTGR), unknown);
    let name = Err(KeyboardError::LayerName("base".to_owned()));
    assert_eq!(found.swap_layer("C01", "C02", Some("base")), name);
}
