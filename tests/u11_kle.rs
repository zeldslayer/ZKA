//! U11-A: niveles y funciones en KLE.

use zka_core::keyboard::kle::{self, Imported};
use zka_core::keyboard::{Function, Legend, Level, Slot};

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
