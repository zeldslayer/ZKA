//! U11-A: el formato `ZKA-KEYBOARD` 2 y la lectura de la 1.

mod u10_common;
use u10_common::{geometry, key};
use zka_core::keyboard::{
    Function, Keyboard, KeyboardError, Legend, Level, ReadError, ReadProblem, Slot,
};

fn text(value: &str) -> Legend {
    Legend::Text(value.to_owned())
}

/// El teclado de `WRITTEN`.
fn sample() -> Keyboard {
    let keys = ["C01", "D03", "B99", "LT3", "C11", "E01", "D01"];
    let keys = keys.iter().enumerate();
    let keys = keys.map(|(at, id)| key(id, at as f64, 0.0)).collect();
    let mut found = Keyboard::new("n", geometry(keys)).unwrap();
    let shift = Slot::base(Level::Shift);
    let altgr = Slot::base(Level::AltGr);
    let function = |f| Some(Legend::Function(f));
    found.set_legend("C01", Some(text("a"))).unwrap();
    found.set_slot("D03", altgr, Some(text("€"))).unwrap();
    found.set_legend("D03", Some(text("e"))).unwrap();
    found.set_legend("B99", function(Function::Shift)).unwrap();
    let signs = function(Function::Layer("signos".to_owned()));
    found.set_legend("LT3", signs).unwrap();
    found
        .set_slot("C11", shift, Some(Legend::Dead('¨')))
        .unwrap();
    found.set_legend("C11", Some(Legend::Dead('´'))).unwrap();
    found.set_legend("E01", Some(text("1"))).unwrap();
    found.silence("E01", shift).unwrap();
    let both = Slot::on("signos", Level::ShiftAltGr);
    found
        .set_slot("D01", both, function(Function::Enter))
        .unwrap();
    let plain = Slot::on("signos", Level::Plain);
    found.set_slot("D01", plain, Some(text("1"))).unwrap();
    let other = Slot::on("a", Level::Plain);
    found
        .set_slot("C01", other, Some(Legend::Label("Fn".to_owned())))
        .unwrap();
    found
}

const WRITTEN: &str = r#"{"format":"ZKA-KEYBOARD","version":2,"name":"n",
 "geometry":{"stagger":null,"split":null,"hands":{"left":0,"right":0},
  "keys":[
   {"id":"C01","x":0,"y":0,"w":1,"h":1,"angle":0},
   {"id":"D03","x":1,"y":0,"w":1,"h":1,"angle":0},
   {"id":"B99","x":2,"y":0,"w":1,"h":1,"angle":0},
   {"id":"LT3","x":3,"y":0,"w":1,"h":1,"angle":0},
   {"id":"C11","x":4,"y":0,"w":1,"h":1,"angle":0},
   {"id":"E01","x":5,"y":0,"w":1,"h":1,"angle":0},
   {"id":"D01","x":6,"y":0,"w":1,"h":1,"angle":0}]},
 "fingering":{"fingers":{},
  "rest":{}},
 "letters":{
   "C01":{"plain":{"text":"a"}},
   "D03":{"plain":{"text":"e"},"altgr":{"text":"€"}},
   "B99":{"plain":{"function":"shift"}},
   "LT3":{"plain":{"function":"layer","layer":"signos"}},
   "C11":{"plain":{"dead":"´"},"shift":{"dead":"¨"}},
   "E01":{"plain":{"text":"1"},"shift":null}},
 "layers":{
   "a":{
   "C01":{"plain":{"label":"Fn"}}},
   "signos":{
   "D01":{"plain":{"text":"1"},"shift-altgr":{"function":"enter"}}}}}
"#;

#[test]
fn version_2_is_written_one_key_per_line_in_a_fixed_order() {
    assert_eq!(sample().to_json(), WRITTEN);
}

#[test]
fn what_is_written_is_read_and_written_with_the_same_bytes() {
    let read = Keyboard::from_json(WRITTEN.as_bytes()).unwrap();
    assert_eq!(read, sample());
    assert_eq!(read.to_json(), WRITTEN);
    let (_, version) = Keyboard::read_json(WRITTEN.as_bytes()).unwrap();
    assert_eq!(version, 2);
    for functions in ["altgr", "caps"] {
        let other = WRITTEN.replace(
            "\"function\":\"shift\"",
            &format!("\"function\":\"{functions}\""),
        );
        let read = Keyboard::from_json(other.as_bytes()).unwrap();
        assert_eq!(read.to_json(), other);
    }
}

#[test]
fn version_1_is_still_read_as_base_plain() {
    let old = r#"{"format":"ZKA-KEYBOARD","version":1,"name":"n",
 "geometry":{"stagger":null,"split":null,"hands":{"left":0,"right":0},
  "keys":[
   {"id":"C01","x":0,"y":0,"w":1,"h":1,"angle":0},
   {"id":"B99","x":1,"y":0,"w":1,"h":1,"angle":0}]},
 "fingering":{"fingers":{},
  "rest":{}},
 "letters":{
   "C01":{"text":"a"},
   "B99":{"label":"Shift"}}}
"#;
    let (read, version) = Keyboard::read_json(old.as_bytes()).unwrap();
    assert_eq!(version, 1);
    assert_eq!(read.legend("C01"), Some(&text("a")));
    assert_eq!(read.legend("B99"), Some(&Legend::Label("Shift".to_owned())));
    let new = read.to_json();
    assert!(new.contains("\"version\":2"), "{new}");
    assert!(
        new.contains("\"B99\":{\"plain\":{\"label\":\"Shift\"}}},\n \"layers\":{}}\n"),
        "{new}"
    );
    // En la 1 no hay capas, niveles, muertas ni funciones.
    for (from, to) in [
        ("\"text\":\"a\"", "\"dead\":\"´\""),
        ("\"text\":\"a\"", "\"plain\":{\"text\":\"a\"}"),
        ("\"letters\":", "\"layers\":{},\"letters\":"),
    ] {
        let error = Keyboard::from_json(old.replace(from, to).as_bytes()).unwrap_err();
        assert!(
            matches!(error, ReadError::Invalid { .. }),
            "{to}: {error:?}"
        );
    }
}

fn spoiled(from: &str, to: &str) -> ReadError {
    assert!(WRITTEN.contains(from), "{from}");
    Keyboard::from_json(WRITTEN.replacen(from, to, 1).as_bytes()).unwrap_err()
}

#[test]
fn what_does_not_hold_in_version_2_is_said_where() {
    use ReadProblem::{Missing, Model, Type, Unknown, Value};
    let cases: [(&str, &str, &str, ReadProblem); 17] = [
        (
            "\"shift\":null",
            "\"mayus\":null",
            "letters.E01.mayus",
            Unknown,
        ),
        ("{\"plain\":{\"text\":\"a\"}}", "{}", "letters.C01", Type),
        ("{\"text\":\"a\"}", "{}", "letters.C01.plain", Type),
        ("{\"text\":\"a\"}", "null", "letters.C01.plain", Type),
        (
            "{\"text\":\"a\"}",
            "{\"text\":\"a\",\"dead\":\"´\"}",
            "letters.C01.plain",
            Type,
        ),
        (
            "{\"text\":\"a\"}",
            "{\"text\":\"a\",\"layer\":\"a\"}",
            "letters.C01.plain.layer",
            Unknown,
        ),
        (
            "\"function\":\"shift\"",
            "\"function\":\"ctrl\"",
            "letters.B99.plain.function",
            Value,
        ),
        (
            ",\"layer\":\"signos\"}",
            "}",
            "letters.LT3.plain.layer",
            Missing,
        ),
        (
            "\"dead\":\"´\"",
            "\"dead\":\"a\"",
            "letters.C11.plain",
            Model(KeyboardError::Dead("C11".to_owned())),
        ),
        (
            "\"dead\":\"´\"",
            "\"dead\":\"´´\"",
            "letters.C11.plain.dead",
            Value,
        ),
        (
            "\"altgr\":{\"text\":\"€\"}",
            "\"altgr\":{\"function\":\"shift\"}",
            "letters.D03.altgr",
            Model(KeyboardError::HoldSlot("D03".to_owned())),
        ),
        (
            "{\"function\":\"shift\"}",
            "{\"function\":\"shift\"},\"altgr\":{\"text\":\"x\"}",
            "letters.B99.altgr",
            Model(KeyboardError::HoldKey("B99".to_owned())),
        ),
        (
            "\"layer\":\"signos\"",
            "\"layer\":\"base\"",
            "letters.LT3.plain",
            Model(KeyboardError::LayerName("base".to_owned())),
        ),
        (
            "\"a\":{",
            "\"A\":{",
            "layers.A.C01.plain",
            Model(KeyboardError::LayerName("A".to_owned())),
        ),
        (
            "\"D01\":{\"plain\"",
            "\"Z99\":{\"plain\"",
            "layers.signos.Z99",
            Model(KeyboardError::UnknownKey("Z99".to_owned())),
        ),
        (
            "\"a\":{\n   \"C01\":{\"plain\":{\"label\":\"Fn\"}}}",
            "\"a\":{}",
            "layers.a",
            Type,
        ),
        ("\"layers\":{", "\"capas\":{", "layers", Missing),
    ];
    for (from, to, place, problem) in cases {
        let place = place.to_owned();
        assert_eq!(
            spoiled(from, to),
            ReadError::Invalid { place, problem },
            "{to}"
        );
    }
    assert_eq!(
        spoiled("\"version\":2", "\"version\":3"),
        ReadError::Version("3".to_owned())
    );
}

#[test]
fn a_ninth_layer_is_refused_when_read() {
    let layer = |n: usize| format!("\"c{n}\":{{\"C01\":{{\"plain\":{{\"text\":\"x\"}}}}}}");
    let layers: Vec<String> = (0..9).map(layer).collect();
    let start = WRITTEN.find(" \"layers\"").unwrap();
    let with = format!(
        "{} \"layers\":{{{}}}}}",
        &WRITTEN[..start],
        layers.join(",")
    );
    let error = Keyboard::from_json(with.as_bytes()).unwrap_err();
    // `signos`, que activa LT3, ya cuenta.
    let place = "layers.c7.C01.plain".to_owned();
    let problem = ReadProblem::Model(KeyboardError::Layers);
    assert_eq!(error, ReadError::Invalid { place, problem });
}
