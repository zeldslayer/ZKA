//! U11-A: niveles y funciones en KLE.

mod u10_common;
use u10_common::{geometry, key};
use zka_core::keyboard::kle::{self, Imported};
use zka_core::keyboard::{Function, Keyboard, Legend, Level, Slot};

fn import(text: &str) -> Imported {
    kle::import(text.as_bytes(), None).unwrap()
}

fn text(value: &str) -> Legend {
    Legend::Text(value.to_owned())
}

/// Lo puesto en los cuatro niveles de la única tecla, y lo que no se conserva.
fn levels(written: &str, alignment: u8) -> ([Option<Legend>; 4], usize) {
    let written = written.replace('\n', "\\n");
    let found = import(&format!(r#"[[{{"a":{alignment}}},"{written}"]]"#));
    let keyboard = found.keyboard;
    let cells = Level::ALL.map(|level| keyboard.explicit("K001", Slot::base(level)).cloned());
    (cells, found.lost)
}

#[test]
fn a_pair_of_legends_and_the_right_ones_are_the_four_levels() {
    let t = |value: &str| Some(text(value));
    for (written, alignment, expected, lost) in [
        // Arriba izquierda, abajo izquierda, arriba derecha, abajo derecha.
        ("!\n1", 4, [t("1"), t("!"), None, None], 0),
        ("!\n1\n¡\n|", 4, [t("1"), t("!"), t("|"), t("¡")], 0),
        ("!\n1\n\n|", 4, [t("1"), t("!"), t("|"), None], 0),
        // La pareja centrada.
        ("\n\n\n\n\n\n\n\n+\n\n*", 4, [t("*"), t("+"), None, None], 0),
        // La mayúscula de su minúscula, o de sí misma, queda implícita.
        ("Q\nq", 4, [t("q"), None, None, None], 0),
        ("Ñ\nÑ", 4, [t("ñ"), None, None, None], 0),
        ("E\ne\n\n€", 4, [t("e"), None, t("€"), None], 0),
        ("E\ne\nÉ\né", 4, [t("e"), None, t("é"), None], 0),
        ("?\na", 4, [t("a"), t("?"), None, None], 0),
        // Lo que no es un carácter es un rótulo.
        (
            "F13\nF1",
            4,
            [
                Some(Legend::Label("F1".into())),
                Some(Legend::Label("F13".into())),
                None,
                None,
            ],
            0,
        ),
        // Con pareja, el resto de posiciones no se conserva.
        ("!\n1\n\n\nx\n\ny", 4, [t("1"), t("!"), None, None], 2),
    ] {
        assert_eq!(levels(written, alignment), (expected, lost), "{written:?}");
    }
    let shift = Slot::base(Level::Shift);
    let found = import(r#"[["Q\nq"]]"#).keyboard;
    assert_eq!(found.effective("K001", shift), Some(text("Q")));
}

#[test]
fn a_label_that_names_a_function_becomes_it() {
    let written = r#"[["SHIFT","Enter","return","Intro","AltGr","alt gr","Caps","Caps Lock","Bloq Mayús","Ctrl","signos"]]"#;
    let found = import(written);
    assert_eq!((found.functions, found.lost), (9, 0));
    let expected = [
        Function::Shift,
        Function::Enter,
        Function::Enter,
        Function::Enter,
        Function::AltGr,
        Function::AltGr,
        Function::Caps,
        Function::Caps,
        Function::Caps,
    ];
    for (at, function) in expected.into_iter().enumerate() {
        let id = format!("K{:03}", at + 1);
        assert_eq!(
            found.keyboard.legend(&id),
            Some(&Legend::Function(function))
        );
    }
    for (id, label) in [("K010", "Ctrl"), ("K011", "signos")] {
        let label = Legend::Label(label.to_owned());
        assert_eq!(found.keyboard.legend(id), Some(&label));
    }
    // Con algo más en la tecla, solo Enter puede serlo.
    let found = import(r#"[["x\nShift","x\nEnter"]]"#);
    assert_eq!(found.functions, 1);
    let shift = Legend::Label("Shift".to_owned());
    assert_eq!(found.keyboard.legend("K001"), Some(&shift));
    let enter = Legend::Function(Function::Enter);
    assert_eq!(found.keyboard.legend("K002"), Some(&enter));
}

fn board(count: usize) -> Keyboard {
    let keys = (0..count).map(|at| key(&format!("K{:03}", at + 1), at as f64 + 0.5, 0.5));
    Keyboard::new("n", geometry(keys.collect())).unwrap()
}

#[test]
fn only_a_key_with_more_than_plain_is_written_with_the_four_top_positions() {
    let mut found = board(5);
    let shift = Slot::base(Level::Shift);
    let altgr = Slot::base(Level::AltGr);
    let both = Slot::base(Level::ShiftAltGr);
    found.set_legend("K001", Some(text("a"))).unwrap();
    found.set_legend("K002", Some(text("e"))).unwrap();
    found.set_slot("K002", altgr, Some(text("€"))).unwrap();
    found.set_legend("K003", Some(text("1"))).unwrap();
    found.set_slot("K003", shift, Some(text("!"))).unwrap();
    found.set_slot("K003", altgr, Some(text("|"))).unwrap();
    found.set_slot("K003", both, Some(text("<"))).unwrap();
    found
        .set_legend("K004", Some(Legend::Function(Function::Shift)))
        .unwrap();
    found.set_legend("K005", Some(Legend::Dead('´'))).unwrap();
    found
        .set_slot("K005", shift, Some(Legend::Dead('¨')))
        .unwrap();
    let written = kle::export(&found);
    let row = r#"["a","E\ne\n\n€","!\n1\n<\n|","Shift","¨\n´"]"#;
    assert!(written.contains(row), "{written}");
    let read = import(&written);
    assert_eq!((read.lost, read.functions), (0, 1));
    for id in ["K001", "K002", "K003", "K004"] {
        assert_eq!(read.keyboard.slots(id), found.slots(id), "{id}");
    }
}

#[test]
fn a_layer_is_written_only_when_asked_and_a_layer_key_wears_its_name() {
    let mut found = board(2);
    let activates = Function::Layer("signos".to_owned());
    found
        .set_legend("K001", Some(Legend::Function(activates)))
        .unwrap();
    found.set_legend("K002", Some(text("q"))).unwrap();
    let on = |level| Slot::on("signos", level);
    found
        .set_slot("K002", on(Level::Plain), Some(text("1")))
        .unwrap();
    found
        .set_slot("K002", on(Level::Shift), Some(text("~")))
        .unwrap();
    assert!(kle::export(&found).contains(r#"["signos","q"]"#));
    let layer = kle::export_layer(&found, Some("signos"));
    assert!(layer.contains(r#"["","~\n1"]"#), "{layer}");
    assert_eq!(kle::export_layer(&found, None), kle::export(&found));
}
