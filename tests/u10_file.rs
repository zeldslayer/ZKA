//! El formato propio: se escribe igual siempre y se lee con rigor.

mod u10_common;
use u10_common::{geometry, key};
use zka_core::keyboard::{
    Finger, Fingering, Keyboard, KeyboardError, Legend, Preset, ReadError, ReadProblem, Stagger,
};

/// El teclado de `WRITTEN`.
fn sample() -> Keyboard {
    let mut c01 = key("C01", 2.25, 2.0);
    c01.angle = -7.5;
    let mut enter = key("C13", 14.375, 2.0);
    (enter.w, enter.h) = (1.25, 2.0);
    enter.extra = Some([-0.25, 0.0, 1.5, 1.0]);
    let mut bar = key("A03", 6.875, 4.5);
    bar.w = 6.25;
    bar.shared_thumb = true;
    let mut form = geometry(vec![c01, enter, bar]);
    (form.stagger, form.split) = (Some(Stagger::Row), Some(false));
    let mut found = Keyboard::new("Mi \"teclado\" ñ", form).unwrap();
    found.assign("A03", Some(Finger::Rt)).unwrap();
    found.assign("C01", Some(Finger::Lp)).unwrap();
    for (finger, id) in [
        (Finger::Rt, "A03"),
        (Finger::Lt, "A03"),
        (Finger::Lp, "C01"),
    ] {
        found.set_rest(finger, Some(id)).unwrap();
    }
    let enter = Legend::Label("Enter".to_owned());
    found.set_legend("C13", Some(enter)).unwrap();
    let a = Legend::Text("a".to_owned());
    found.set_legend("C01", Some(a)).unwrap();
    found
}

const WRITTEN: &str = r#"{"format":"ZKA-KEYBOARD","version":2,"name":"Mi \"teclado\" ñ",
 "geometry":{"stagger":"row","split":false,"hands":{"left":0,"right":0},
  "keys":[
   {"id":"C01","x":2.25,"y":2,"w":1,"h":1,"angle":-7.5},
   {"id":"C13","x":14.375,"y":2,"w":1.25,"h":2,"angle":0,"extra":[-0.25,0,1.5,1]},
   {"id":"A03","x":6.875,"y":4.5,"w":6.25,"h":1,"angle":0,"shared_thumb":true}]},
 "fingering":{"fingers":{
   "C01":"LP",
   "A03":"RT"},
  "rest":{"LP":"C01","LT":"A03","RT":"A03"}},
 "letters":{
   "C01":{"plain":{"text":"a"}},
   "C13":{"plain":{"label":"Enter"}}},
 "layers":{}}
"#;

const EMPTY: &str = r#"{"format":"ZKA-KEYBOARD","version":2,"name":"n",
 "geometry":{"stagger":null,"split":null,"hands":{"left":0,"right":0},
  "keys":[
   {"id":"K001","x":0.1,"y":-0.0000001,"w":1,"h":1,"angle":0}]},
 "fingering":{"fingers":{},
  "rest":{}},
 "letters":{},
 "layers":{}}
"#;

#[test]
fn a_keyboard_is_written_one_key_and_one_entry_per_line() {
    assert_eq!(sample().to_json(), WRITTEN);
    // Sin dedos ni letras, y con lo que no se sabe como `null`.
    let mut only = key("K001", 0.1, -1e-7);
    only.angle = -0.0;
    let found = Keyboard::new("n", geometry(vec![only])).unwrap();
    assert_eq!(found.to_json(), EMPTY);
}

#[test]
fn what_is_written_is_read_and_written_with_the_same_bytes() {
    for text in [WRITTEN, EMPTY] {
        let read = Keyboard::from_json(text.as_bytes()).unwrap();
        assert_eq!(read.to_json(), text);
        // Con marca inicial y finales de Windows se lee lo mismo.
        let windows = format!("\u{feff}{}", text.replace('\n', "\r\n"));
        assert_eq!(Keyboard::from_json(windows.as_bytes()).unwrap(), read);
    }
    assert_eq!(Keyboard::from_json(WRITTEN.as_bytes()).unwrap(), sample());
    for preset in Preset::ALL {
        let (built, _) = preset
            .build(preset.letters(), Fingering::Traditional)
            .unwrap();
        let text = built.to_json();
        let read = Keyboard::from_json(text.as_bytes()).unwrap();
        assert_eq!(read, built, "{}", preset.name());
        assert_eq!(read.to_json(), text);
    }
}

fn refused(text: &str) -> ReadError {
    Keyboard::from_json(text.as_bytes()).unwrap_err()
}

/// `WRITTEN` con un cambio.
fn spoiled(from: &str, to: &str) -> ReadError {
    assert!(WRITTEN.contains(from), "{from}");
    refused(&WRITTEN.replacen(from, to, 1))
}

fn invalid(place: &str, problem: ReadProblem) -> ReadError {
    let place = place.to_owned();
    ReadError::Invalid { place, problem }
}

#[test]
fn a_field_unknown_repeated_missing_or_of_another_type_is_said_where() {
    use ReadProblem::{Missing, Type, Unknown, Value};
    let cases = [
        (
            "\"name\":",
            "\"nota\":1,\"name\":",
            invalid("nota", Unknown),
        ),
        ("\"split\":false,", "", invalid("geometry.split", Missing)),
        (
            "\"split\":false",
            "\"split\":0",
            invalid("geometry.split", Type),
        ),
        (
            "\"stagger\":\"row\"",
            "\"stagger\":\"diagonal\"",
            invalid("geometry.stagger", Value),
        ),
        (
            "\"right\":0",
            "\"right\":null",
            invalid("geometry.hands.right", Type),
        ),
        ("\"x\":2.25,", "", invalid("geometry.keys[0].x", Missing)),
        (
            "\"y\":2,\"w\":1.25",
            "\"y\":\"2\",\"w\":1.25",
            invalid("geometry.keys[1].y", Type),
        ),
        (
            "\"angle\":0,\"extra\"",
            "\"angle\":0,\"z\":1,\"extra\"",
            invalid("geometry.keys[1].z", Unknown),
        ),
        (
            "[-0.25,0,1.5,1]",
            "[-0.25,0,1.5]",
            invalid("geometry.keys[1].extra", Type),
        ),
        (
            "\"shared_thumb\":true",
            "\"shared_thumb\":1",
            invalid("geometry.keys[2].shared_thumb", Type),
        ),
        (
            "\"C01\":\"LP\"",
            "\"C01\":\"XX\"",
            invalid("fingering.fingers.C01", Value),
        ),
        (
            "\"LP\":\"C01\"",
            "\"XX\":\"C01\"",
            invalid("fingering.rest.XX", Unknown),
        ),
        (
            "{\"text\":\"a\"}",
            "{\"text\":\"a\",\"label\":\"a\"}",
            invalid("letters.C01.plain", Type),
        ),
        ("{\"text\":\"a\"}", "{}", invalid("letters.C01.plain", Type)),
        (
            "{\"text\":\"a\"}",
            "{\"texto\":\"a\"}",
            invalid("letters.C01.plain.texto", Unknown),
        ),
    ];
    for (from, to, expected) in cases {
        assert_eq!(spoiled(from, to), expected, "{to}");
    }
    let repeated = spoiled("\"split\":false,", "\"split\":false,\"split\":false,");
    assert!(
        matches!(&repeated, ReadError::Syntax { line: 2, problem: ReadProblem::Repeated(name), .. } if name == "split"),
        "{repeated:?}"
    );
}

#[test]
fn an_id_or_a_rest_that_does_not_hold_is_refused() {
    let unknown = ReadProblem::Model(KeyboardError::UnknownKey("Z99".to_owned()));
    let cases = [
        (
            "\"C01\":\"LP\"",
            "\"Z99\":\"LP\"",
            "fingering.fingers.Z99",
            unknown.clone(),
        ),
        (
            "\"LP\":\"C01\"",
            "\"LP\":\"Z99\"",
            "fingering.rest.LP",
            unknown.clone(),
        ),
        ("\"C13\":{", "\"Z99\":{", "letters.Z99", unknown),
        (
            "\"LP\":\"C01\"",
            "\"LR\":\"C01\"",
            "fingering.rest.LR",
            ReadProblem::Model(KeyboardError::Rest {
                finger: Finger::Lr,
                id: "C01".to_owned(),
            }),
        ),
        (
            "\"text\":\"a\"",
            "\"text\":\"ab\"",
            "letters.C01.plain",
            ReadProblem::Model(KeyboardError::Text("C01".to_owned())),
        ),
        (
            "\"id\":\"C13\"",
            "\"id\":\"C01\"",
            "geometry",
            ReadProblem::Model(KeyboardError::RepeatedId("C01".to_owned())),
        ),
    ];
    for (from, to, place, problem) in cases {
        assert_eq!(spoiled(from, to), invalid(place, problem), "{to}");
    }
}

#[test]
fn another_format_version_or_something_that_is_not_json_has_its_own_error() {
    let version = spoiled("\"version\":2", "\"version\":3");
    assert_eq!(version, ReadError::Version("3".to_owned()));
    // Se dice la versión aunque traiga campos que aquí no se conocen.
    let later = r#"{"format":"ZKA-KEYBOARD","version":7,"layers":[]}"#;
    assert_eq!(refused(later), ReadError::Version("7".to_owned()));
    let format = spoiled("ZKA-KEYBOARD", "ZKA-EXCHANGE");
    assert_eq!(format, ReadError::Format("ZKA-EXCHANGE".to_owned()));
    assert_eq!(refused("[]"), invalid("", ReadProblem::Type));
    assert_eq!(refused("{}"), invalid("format", ReadProblem::Missing));
    for text in [
        "",
        "{",
        "{\"a\":01}",
        "{\"a\":1,}",
        "{} {}",
        "{a:1}",
        "{\"a\":\"\t\"}",
        "{\"a\":NaN}",
    ] {
        assert!(matches!(refused(text), ReadError::Syntax { .. }), "{text}");
    }
    let huge = spoiled("\"x\":2.25", "\"x\":1e999");
    assert!(
        matches!(
            huge,
            ReadError::Syntax {
                problem: ReadProblem::Range,
                ..
            }
        ),
        "{huge:?}"
    );
    let deep = "[".repeat(100_000);
    assert!(matches!(
        refused(&deep),
        ReadError::Syntax {
            problem: ReadProblem::Depth,
            ..
        }
    ));
    assert_eq!(Keyboard::from_json(b"\xff").unwrap_err(), ReadError::Utf8);
    let large = " ".repeat((4 << 20) + 1);
    assert_eq!(refused(&large), ReadError::TooLarge { max_bytes: 4 << 20 });
}
