//! U11-A: niveles, capas y funciones de cada tecla.

mod u10_common;
use u10_common::{board, key};
use zka_core::keyboard::{Keyboard, Legend, Level, Slot};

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
