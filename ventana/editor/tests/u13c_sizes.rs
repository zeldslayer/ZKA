//! U13-C: los tamaños nuevos en la sesión.

mod common;

use common::session;
use zka_core::corpus::Profile;
use zka_core::import::Limits;
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;
use zka_editor::{Level, LoadScope, Options, Origin, Session, Target, TargetKind};

fn origin(preset: &str, size: &str) -> Origin {
    let written = serde_json::json!({ "preset": { "preset": preset, "size": size } });
    serde_json::from_value(written).unwrap()
}

/// Encargo U13-C, A: teclas esperadas de cada forma y tamaño.
#[test]
fn a_keyboard_is_opened_in_the_size_asked_for() {
    let (mut session, _home) = session("u13c-tamano");
    for (preset, size, keys) in [
        ("iso", "65", 69),
        ("ansi", "75", 84),
        ("abnt2", "tkl", 89),
        ("iso", "100", 105),
    ] {
        session.open(origin(preset, size)).unwrap();
        let view = session.view(None, Level::Plain, LoadScope::All);
        assert_eq!(view.keys.len(), keys, "{preset} {size}");
    }
}

#[test]
fn a_size_the_shape_has_not_is_refused_with_words() {
    let (mut session, _home) = session("u13c-sin-tamano");
    let problem = session.open(origin("corne", "tkl")).unwrap_err();
    assert!(problem.message.contains("corne"), "{}", problem.message);
}

#[test]
fn the_numeric_pad_does_not_make_repeated_letters() {
    let (mut session, _home) = session("u13c-numerico");
    session.open(origin("iso", "100")).unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert!(view.repeated.is_empty(), "{:?}", view.repeated);
    assert!(view.keys.iter().all(|key| key.repeated.is_none()));
}

/// El ABNT2 de fábrica repite letras; en otro tamaño sigue siendo de fábrica.
#[test]
fn the_bigger_sizes_are_recognised_as_factory_keyboards() {
    let (mut session, _home) = session("u13c-fabrica");
    session.open(origin("abnt2", "60")).unwrap();
    let small: Vec<String> = session
        .view(None, Level::Plain, LoadScope::All)
        .repeated
        .into_iter()
        .map(|repeat| repeat.grapheme)
        .collect();
    assert!(!small.is_empty());
    for size in ["tkl", "100"] {
        session.open(origin("abnt2", size)).unwrap();
        let view = session.view(None, Level::Plain, LoadScope::All);
        let found: Vec<&str> = view.repeated.iter().map(|r| r.grapheme.as_str()).collect();
        assert_eq!(found, small, "{size}");
        assert!(view.repeated.iter().all(|repeat| !repeat.new), "{size}");
    }
}

/// Un proyecto con el corpus `cifras@1`, de texto «123».
fn digits(session: &mut Session, folder: &common::Folder) {
    let skip = Family::Skipgrams(std::num::NonZeroUsize::MIN);
    let configuration = Configuration {
        processing: Profile::default(),
        families: vec![Family::Unigrams, Family::Bigrams, Family::Trigrams, skip],
    };
    let limits = Limits {
        max_grapheme_bytes: 65_536,
        max_entries: 20_000_000,
    };
    let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
    let profile = builder.add_text(&["123"]).unwrap().finish();
    let path = folder.join("p.zka");
    Store::create(&path)
        .unwrap()
        .publish("cifras", &profile)
        .unwrap();
    session.open_project(path).unwrap();
    session.choose(Some(Target::new(TargetKind::Corpus, "cifras", 1)));
}

/// Lo que se escribe en la tecla en la vista por carga.
fn load(session: &Session, id: &str) -> String {
    session.wait();
    let view = session.view(None, Level::Plain, LoadScope::All);
    common::key(&view, id).load.clone().unwrap().text
}

#[test]
fn the_numeric_pad_types_the_digits_only_when_the_option_asks_for_it() {
    let (mut session, home) = session("u13c-opcion");
    session.open(origin("iso", "100")).unwrap();
    digits(&mut session, &home);
    assert_eq!(load(&session, "NUM1"), "0 %");
    assert_eq!(load(&session, "E01"), "33,33 %");
    let asked: Options = serde_json::from_value(serde_json::json!({ "numpad": true })).unwrap();
    session.set_options(asked);
    assert_eq!(load(&session, "NUM1"), "33,33 %");
    assert_eq!(load(&session, "E01"), "0 %");
}

#[test]
fn the_view_says_whether_there_is_a_numeric_pad() {
    let (mut session, _home) = session("u13c-tiene");
    session.open(origin("iso", "100")).unwrap();
    assert!(session.view(None, Level::Plain, LoadScope::All).has_numpad);
    session.open(origin("iso", "tkl")).unwrap();
    assert!(!session.view(None, Level::Plain, LoadScope::All).has_numpad);
}

/// Encargo U13-C, revisión 11.
#[test]
fn a_kle_file_with_repeated_digits_says_the_numeric_pad_is_lost() {
    let (mut session, home) = session("u13c-kle");
    for (size, said) in [("100", true), ("60", false)] {
        session.open(origin("iso", size)).unwrap();
        let path = home.join(&format!("{size}.kle.json"));
        let export = serde_json::json!({ "kle": { "layer": null } });
        let export = serde_json::from_value(export).unwrap();
        session.export(path.clone(), export, false).unwrap();
        let notices = session.open(Origin::File(path)).unwrap();
        let all = notices.join(" ");
        assert_eq!(all.contains("numérico"), said, "{size}: {all}");
    }
}
