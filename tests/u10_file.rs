//! El formato propio: se escribe igual siempre y se lee con rigor.

mod u10_common;
use u10_common::{geometry, key};
use zka_core::keyboard::{Finger, Keyboard, Legend, Stagger};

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

const WRITTEN: &str = r#"{"format":"ZKA-KEYBOARD","version":1,"name":"Mi \"teclado\" ñ",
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
   "C01":{"text":"a"},
   "C13":{"label":"Enter"}}}
"#;

const EMPTY: &str = r#"{"format":"ZKA-KEYBOARD","version":1,"name":"n",
 "geometry":{"stagger":null,"split":null,"hands":{"left":0,"right":0},
  "keys":[
   {"id":"K001","x":0.1,"y":-0.0000001,"w":1,"h":1,"angle":0}]},
 "fingering":{"fingers":{},
  "rest":{}},
 "letters":{}}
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
