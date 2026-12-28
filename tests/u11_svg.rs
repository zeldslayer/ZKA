//! U11-A: niveles y capas en el dibujo.

mod u10_common;
use u10_common::{board, key};
use zka_core::keyboard::{svg, Finger, Function, Legend, Level, Slot};

fn text(value: &str) -> Option<Legend> {
    Some(Legend::Text(value.to_owned()))
}

#[test]
fn explicit_levels_are_drawn_small_in_their_corners_and_the_implicit_capital_is_not() {
    let mut found = board(vec![key("C01", 0.5, 0.5), key("C02", 1.5, 0.5)]);
    let shift = Slot::base(Level::Shift);
    let altgr = Slot::base(Level::AltGr);
    let both = Slot::base(Level::ShiftAltGr);
    found.set_legend("C01", text("1")).unwrap();
    found.set_slot("C01", shift, text("!")).unwrap();
    found.set_slot("C01", altgr, text("|")).unwrap();
    found
        .set_slot("C01", both, Some(Legend::Dead('~')))
        .unwrap();
    found.set_legend("C02", text("a")).unwrap();
    let drawing = svg::draw(&found, false);
    for expected in [
        "<text x=\"27\" y=\"27\" font-size=\"22\" dy=\"0.35em\">1</text>",
        "<text x=\"5\" y=\"14\" font-size=\"11\" text-anchor=\"start\">!</text>",
        "<text x=\"49\" y=\"14\" font-size=\"11\" text-anchor=\"end\">~</text>",
        "<text x=\"49\" y=\"48\" font-size=\"11\" text-anchor=\"end\">|</text>",
        ">a</text>",
    ] {
        assert!(drawing.contains(expected), "{expected}: {drawing}");
    }
    assert!(!drawing.contains(">A</text>"), "{drawing}");
    // Con dedos, los de arriba bajan para no pisar el código.
    found.assign("C01", Some(Finger::Lp)).unwrap();
    let with = svg::draw(&found, true);
    assert!(with.contains("<text x=\"5\" y=\"23\""), "{with}");
    // Lo que no cabe en su esquina queda entero en el título.
    found
        .set_slot("C02", shift, Some(Legend::Function(Function::Enter)))
        .unwrap();
    let drawing = svg::draw(&found, false);
    assert!(drawing.contains("<title>Enter</title>"), "{drawing}");
}

#[test]
fn a_layer_is_drawn_when_asked() {
    let mut found = board(vec![key("C01", 0.5, 0.5)]);
    found.set_legend("C01", text("q")).unwrap();
    let on = Slot::on("signos", Level::Plain);
    found.set_slot("C01", on, text("7")).unwrap();
    let drawing = svg::draw_layer(&found, false, Some("signos"));
    assert!(
        drawing.contains(">7</text>") && !drawing.contains(">q</text>"),
        "{drawing}"
    );
    assert_eq!(
        svg::draw_layer(&found, false, None),
        svg::draw(&found, false)
    );
}
