//! U13-D, punto 2: la carga de lo que se ve y la de todo.

mod common;

use common::{iso, key, session, Folder};
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;
use zka_editor::{Export, Level, LoadScope, Session, Target, TargetKind, View};

/// «aaAb»: cinco pulsaciones. La a, tres, una de ellas con el Shift derecho; la
/// b, una.
fn measured(name: &str) -> (Session, Folder) {
    let (mut session, home) = session(name);
    session.open(iso()).unwrap();
    let path = home.join("p.zka");
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams, Family::Bigrams, Family::Trigrams],
    };
    let limits = zka_core::files::DEFAULT_LIMITS;
    let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
    let profile = builder.add_text(&["aaAb"]).unwrap().finish();
    Store::create(&path)
        .unwrap()
        .publish("t", &profile)
        .unwrap();
    session.open_project(path).unwrap();
    session.choose(Some(Target::new(TargetKind::Corpus, "t", 1)));
    session.wait();
    (session, home)
}

fn share<'a>(view: &'a View, id: &str) -> &'a str {
    &key(view, id).load.as_ref().unwrap().text
}

#[test]
fn only_what_is_seen_gives_the_load_of_that_level() {
    let (session, _home) = measured("lo-visto");
    let all = session.view(None, Level::Shift, LoadScope::All);
    assert_eq!(share(&all, "C01"), "60,00 %");
    assert_eq!(all.visible_note, None);
    assert_eq!(all.scale.last().unwrap(), "60,00 %");

    let shift = session.view(None, Level::Shift, LoadScope::Visible);
    assert_eq!(share(&shift, "C01"), "20,00 %");
    assert_eq!(share(&shift, "B11"), "20,00 %");
    assert_eq!(share(&shift, "B05"), "0 %");
    assert_eq!(
        shift.visible_note.as_deref(),
        Some("Solo base, Shift: 40,00 % de las pulsaciones")
    );
    // El color y la escala, frente a la mayor de lo que se ve.
    assert_eq!(key(&shift, "C01").load.as_ref().unwrap().ratio, 1.0);
    assert_eq!(shift.scale.last().unwrap(), "20,00 %");

    let plain = session.view(None, Level::Plain, LoadScope::Visible);
    assert_eq!(share(&plain, "C01"), "40,00 %");
    assert_eq!(
        plain.visible_note.as_deref(),
        Some("Solo base, Normal: 60,00 % de las pulsaciones")
    );

    let none = session.view(None, Level::AltGr, LoadScope::Visible);
    assert!(none
        .keys
        .iter()
        .all(|k| k.load.as_ref().unwrap().text == "0 %"));
    assert!(none.scale.is_empty());
    assert_eq!(
        none.visible_note.as_deref(),
        Some("Solo base, AltGr: ninguna pulsación")
    );
}

#[test]
fn without_figures_there_is_no_visible_note() {
    let (mut session, _home) = session("sin-cifras-visibles");
    session.open(iso()).unwrap();
    let view = session.view(None, Level::Shift, LoadScope::Visible);
    assert_eq!(view.visible_note, None);
    assert!(view.scale.is_empty());
}

#[test]
fn the_exported_drawing_carries_what_is_seen_and_says_it() {
    let (session, home) = measured("dibujo-visto");
    let all = session.svg_load(None, None).unwrap();
    assert!(!all.contains("Solo "));
    let shift = session.svg_load(None, Some(Level::Shift)).unwrap();
    assert!(shift.contains(">Solo base, Shift: 40,00 % de las pulsaciones</text>"));
    assert!(shift.contains(">20,00 %</text>") && !shift.contains(">60,00 %</text>"));
    let none = session.svg_load(None, Some(Level::AltGr)).unwrap();
    assert!(none.contains(">Solo base, AltGr: ninguna pulsación</text>"));
    let to = home.join("carga.svg");
    let what = Export::LoadSvg {
        layer: None,
        level: Some(Level::Shift),
    };
    session.export(to.clone(), what, false).unwrap();
    assert_eq!(std::fs::read_to_string(to).unwrap(), shift);
}

/// Los botones de nivel los nombra `es.ts`; la frase, Rust.
#[test]
fn the_note_names_each_level_as_the_window_does() {
    let (session, _home) = measured("nombres-de-nivel");
    let source = include_str!("../../ui/src/textos/es.ts");
    let line = source
        .lines()
        .find(|line| line.starts_with("const niveles = "))
        .unwrap();
    // Los nombres son lo que va entre comillas tras cada «:».
    let names: Vec<&str> = line
        .split(':')
        .skip(1)
        .map(|part| part.split('"').nth(1).unwrap())
        .collect();
    let levels = [Level::Plain, Level::Shift, Level::AltGr, Level::ShiftAltGr];
    assert_eq!(names.len(), levels.len());
    for (level, name) in levels.into_iter().zip(names) {
        let note = session.view(None, level, LoadScope::Visible).visible_note;
        let start = format!("Solo base, {name}: ");
        assert!(note.as_ref().unwrap().starts_with(&start), "{note:?}");
    }
}
