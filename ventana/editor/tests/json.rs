//! Lo que llega de la ventana y lo que sale hacia ella, en JSON.

mod common;

use common::session;
use serde_json::{from_str, json, to_value};
use zka_editor::{Edit, Export, Level, LoadScope, Options, Origin, Target};

#[test]
fn what_the_window_sends_is_read() {
    let preset = r#"{"preset":{"preset":"iso"}}"#;
    let (mut session, _home) = session("json");
    session.open(from_str::<Origin>(preset).unwrap()).unwrap();
    let file: Origin = from_str(r#"{"file":"a.json"}"#).unwrap();
    assert_eq!(file, Origin::File("a.json".into()));
    assert!(from_str::<Origin>(r#"{"preset":{"preset":"otro"}}"#).is_err());
    for edit in [
        r#"{"swap":{"one":"C01","other":"D01","only":"shift"}}"#,
        r#"{"set_text":{"key":"C01","level":"altgr","text":"á"}}"#,
        r#"{"set_dead":{"key":"C10","level":"plain","mark":"^"}}"#,
        r#"{"set_function":{"key":"A00","level":"plain","function":{"layer":"nav"}}}"#,
        r#"{"set_function":{"key":"C13","level":"plain","function":"enter"}}"#,
        r#"{"set_label":{"key":"D00","level":"plain","label":"Fn"}}"#,
        r#"{"clear":{"key":"C02","layer":null,"level":"plain"}}"#,
        r#"{"set_finger":{"key":"A03","finger":"LT","rest":true}}"#,
    ] {
        session.edit(from_str::<Edit>(edit).unwrap()).unwrap();
    }
    let export: Export = from_str(r#"{"svg":{"fingers":true}}"#).unwrap();
    assert_eq!(
        export,
        Export::Svg {
            layer: None,
            fingers: true
        }
    );
    let target: Target = from_str(r#"{"kind":"corpus","name":"a","version":2}"#).unwrap();
    assert_eq!((target.name.as_str(), target.version), ("a", 2));
    let options: Options = from_str(r#"{"thumbs":"exclude","shift":"left"}"#).unwrap();
    assert_ne!(options, Options::default());

    let view = to_value(session.view(None, Level::Plain, LoadScope::All)).unwrap();
    assert_eq!(view["level"], json!("plain"));
    assert!(view["keys"][0]["finger"]["code"].is_string());
    let results = to_value(session.results()).unwrap();
    assert_eq!(results["state"], json!("no_project"));
}
