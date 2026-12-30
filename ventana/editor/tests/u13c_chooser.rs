//! U13-C, parte D: «Nuevo teclado…». Lo que ofrece sale de `catalogue`,
//! `search` y `Recipe`; lo esperado, del encargo.

mod common;

use zka_editor::{chooser, Choice, Chooser, Pick, PickKind};

fn choice(shape: &str, size: &str, letters: &str) -> Choice {
    Choice {
        shape: shape.to_owned(),
        size: size.to_owned(),
        letters: letters.to_owned(),
    }
}

fn shown(from: &Choice) -> Chooser {
    chooser(Some(from), None, "")
}

#[test]
fn what_is_chosen_is_said_in_one_line_and_drawn() {
    let found = shown(&choice("iso", "tkl", "colemak-latam"));
    assert_eq!(found.line, "ISO · TKL · Colemak latinoamericano");
    assert_eq!(found.preview.keys.len(), 88);
    let a = found.preview.keys.iter().find(|k| k.id == "C01").unwrap();
    assert_eq!(a.label, "a");
}

#[test]
fn without_a_choice_it_starts_from_the_iso_keyboard() {
    let found = chooser(None, None, "");
    assert_eq!(found.choice, choice("iso", "60", "spanish"));
}

#[test]
fn the_three_tabs_offer_the_catalogue_in_groups() {
    let found = shown(&choice("iso", "60", "spanish"));
    let titles =
        |groups: &[zka_editor::OptionGroup]| groups.iter().map(|g| g.title).collect::<Vec<_>>();
    assert_eq!(
        titles(&found.shapes),
        ["Clásicos", "Partidos", "Cuadrícula"]
    );
    assert_eq!(titles(&found.sizes), ["Tamaños"]);
    assert_eq!(
        titles(&found.letters),
        ["Idiomas", "Alternativas", "Con pulgar", "Sin letras"]
    );
    let french = found.letters[0]
        .options
        .iter()
        .find(|o| o.name == "french")
        .unwrap();
    assert_eq!(french.title, "Francés (AZERTY)");
    assert!(!french.chosen);
    let all = found.shapes.iter().flat_map(|g| &g.options);
    let chosen: Vec<_> = all.filter(|o| o.chosen).map(|o| o.name).collect();
    assert_eq!(chosen, ["iso"]);
}

fn option<'a>(found: &'a Chooser, kind: PickKind, name: &str) -> &'a zka_editor::OptionView {
    let all = [&found.shapes, &found.sizes, &found.letters];
    let mut options = all.into_iter().flatten().flat_map(|group| &group.options);
    options
        .find(|option| option.kind == kind && option.name == name)
        .unwrap()
}

fn picked(from: &Choice, kind: PickKind, name: &str) -> Chooser {
    let pick = Pick {
        kind,
        name: name.to_owned(),
    };
    chooser(Some(from), Some(&pick), "")
}

/// Encargo, valores esperados: `iso` + `maltron` no combina.
#[test]
fn what_does_not_combine_is_off_and_says_why() {
    let found = shown(&choice("iso", "60", "spanish"));
    let maltron = option(&found, PickKind::Letters, "maltron");
    let why = maltron.refusal.as_deref().unwrap();
    for shape in ["ISO", "Corne", "Sofle", "Ferris", "ErgoDox"] {
        assert!(why.contains(shape), "{why}");
    }
    assert_eq!(option(&found, PickKind::Letters, "latam").refusal, None);
    let corne = shown(&choice("corne", "60", "spanish"));
    let why = option(&corne, PickKind::Size, "tkl")
        .refusal
        .clone()
        .unwrap();
    assert!(why.contains("Corne") && why.contains("TKL"), "{why}");
    // Una forma se puede elegir siempre.
    let shapes = corne.shapes.iter().flat_map(|group| &group.options);
    assert!(shapes.into_iter().all(|option| option.refusal.is_none()));
}

#[test]
fn picking_something_that_combines_keeps_the_rest() {
    let start = choice("iso", "tkl", "latam");
    let found = picked(&start, PickKind::Letters, "french");
    assert_eq!(found.choice, choice("iso", "tkl", "french"));
    assert_eq!(found.changed, None);
    let found = picked(&start, PickKind::Shape, "ansi");
    assert_eq!(found.choice, choice("ansi", "tkl", "latam"));
    assert_eq!(found.changed, None);
    let found = picked(
        &choice("ergodox", "60", "spanish"),
        PickKind::Letters,
        "maltron",
    );
    assert_eq!(found.choice, choice("ergodox", "60", "maltron"));
}

#[test]
fn a_new_shape_says_what_it_had_to_change() {
    let found = picked(&choice("ergodox", "60", "maltron"), PickKind::Shape, "iso");
    assert_eq!(found.choice, choice("iso", "60", "spanish"));
    let said = found.changed.unwrap();
    assert!(
        said.contains("Maltron") && said.contains("Español de España"),
        "{said}"
    );
    let found = picked(&choice("iso", "tkl", "latam"), PickKind::Shape, "corne");
    assert_eq!(found.choice, choice("corne", "60", "latam"));
    let said = found.changed.unwrap();
    assert!(said.contains("TKL") && said.contains("60 %"), "{said}");
}

#[test]
fn picking_what_is_off_changes_nothing_and_says_why() {
    let start = choice("iso", "60", "spanish");
    let found = picked(&start, PickKind::Letters, "maltron");
    assert_eq!(found.choice, start);
    assert!(found.changed.unwrap().contains("ErgoDox"));
}

fn searched(written: &str) -> Vec<(PickKind, &'static str)> {
    let found = chooser(Some(&choice("iso", "60", "spanish")), None, written);
    let found = found.found.unwrap();
    found
        .iter()
        .map(|option| (option.kind, option.name))
        .collect()
}

/// Encargo, parte D: las búsquedas que pone de ejemplo.
#[test]
fn one_search_finds_shapes_sizes_and_distributions() {
    use PickKind::{Letters, Size};
    assert_eq!(searched("azerty"), [(Letters, "french")]);
    assert_eq!(searched("alemán"), [(Letters, "german")]);
    assert_eq!(searched("ALEMAN"), [(Letters, "german")]);
    assert_eq!(searched("tkl"), [(Size, "tkl")]);
    assert_eq!(searched("dvorak latam"), [(Letters, "dvorak-latam")]);
    let without = ["60", "65", "75", "tkl"].map(|name| (Size, name));
    assert_eq!(searched("sin numérico"), without);
}

#[test]
fn a_result_says_its_group_and_why_it_is_off() {
    let found = chooser(Some(&choice("iso", "60", "spanish")), None, "maltron");
    let results = found.found.unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].group, "Con pulgar");
    assert!(results[0].refusal.is_some());
}

#[test]
fn without_a_search_there_are_no_results() {
    assert_eq!(chooser(None, None, "  ").found, None);
    assert_eq!(chooser(None, None, "zzz").found, Some(Vec::new()));
}

/// Encargo, valores esperados: `ansi` + `spanish` deja sin sitio `<` y `>`;
/// `iso` + `latam`, nada.
#[test]
fn what_has_no_place_is_said_before_creating() {
    let said = shown(&choice("ansi", "60", "spanish")).unplaced.unwrap();
    assert_eq!(said, "este teclado no tiene sitio para: <, >");
    assert_eq!(shown(&choice("iso", "60", "latam")).unplaced, None);
}

#[test]
fn creating_opens_the_keyboard_and_remembers_the_choice() {
    let (mut session, home) = common::session("u13c-crear");
    assert_eq!(session.recent().choice, None);
    let asked = choice("ansi", "tkl", "spanish");
    let notices = session.create(&asked).unwrap();
    assert_eq!(notices, ["este teclado no tiene sitio para: <, >"]);
    let view = session.view(None, zka_editor::Level::Plain, zka_editor::LoadScope::All);
    assert_eq!(view.keys.len(), 87);
    assert_eq!(session.recent().choice, Some(asked.clone()));
    let again = zka_editor::Session::new(home.0.clone());
    assert_eq!(again.recent().choice, Some(asked));
}

#[test]
fn what_does_not_combine_is_not_created() {
    let (mut session, _home) = common::session("u13c-no-crear");
    let refused = session.create(&choice("iso", "60", "maltron"));
    assert!(refused.is_err());
    assert_eq!(session.recent().choice, None);
    assert!(session
        .view(None, zka_editor::Level::Plain, zka_editor::LoadScope::All)
        .keys
        .is_empty());
}

/// Encargo U13-C, correcciones 3: se llama como la línea de lo elegido, sin el
/// 60 % ni la distribución de siempre.
#[test]
fn a_created_keyboard_is_named_after_what_was_chosen() {
    let (mut session, _home) = common::session("u13c-nombre");
    for ((shape, size, letters), name) in [
        (("iso", "60", "spanish"), "ISO"),
        (
            ("iso", "100", "dvorak-latam"),
            "ISO · 100 % · Dvorak latinoamericano",
        ),
        (("ansi", "tkl", "us"), "ANSI · TKL"),
        (("corne", "60", "french"), "Corne · Francés (AZERTY)"),
    ] {
        session.create(&choice(shape, size, letters)).unwrap();
        let view = session.view(None, zka_editor::Level::Plain, zka_editor::LoadScope::All);
        assert_eq!(view.name, name);
        assert!(!view.dirty, "{name}");
    }
}

/// El teclado de la primera vez se llama igual y no cuenta como elegido.
#[test]
fn the_first_keyboard_is_the_iso_one_and_is_not_remembered() {
    let (mut session, _home) = common::session("u13c-primero");
    session.start();
    let view = session.view(None, zka_editor::Level::Plain, zka_editor::LoadScope::All);
    assert_eq!((view.name.as_str(), view.keys.len()), ("ISO", 62));
    assert!(session.recent().choice.is_none());
}

/// Encargo U13-C, correcciones 4: el nombre interno solo se enseña si dice algo
/// que el título no.
#[test]
fn the_inner_name_is_not_said_twice() {
    let found = shown(&choice("iso", "60", "spanish"));
    for (kind, name, hint) in [
        (PickKind::Shape, "ansi", None),
        (PickKind::Shape, "ergodox", None),
        (PickKind::Size, "60", None),
        (PickKind::Size, "tkl", Some("tkl")),
        (PickKind::Size, "100", Some("100")),
        (PickKind::Shape, "ortho4x12", Some("ortho4x12")),
        (PickKind::Letters, "french", Some("french")),
    ] {
        assert_eq!(option(&found, kind, name).hint, hint, "{name}");
    }
}

/// Encargo U13-C, revisión 9: una elección dañada no se lleva lo demás.
#[test]
fn a_damaged_choice_is_lost_alone() {
    for damaged in ["5", "\"iso\"", "{\"shape\": \"iso\"}", "[]", "{}"] {
        let (mut session, home) = common::session("u13c-danada");
        let written = format!(
            "{{\"keyboard\": \"/a.json\", \"project\": \"/p.zka\", \"choice\": {damaged}}}"
        );
        std::fs::write(home.join("recientes.json"), written).unwrap();
        let recent = session.recent();
        assert_eq!(recent.choice, None, "{damaged}");
        assert_eq!(recent.keyboard, Some("/a.json".into()), "{damaged}");
        assert_eq!(recent.project, Some("/p.zka".into()), "{damaged}");
        // Y al elegir otra vez, lo demás sigue.
        session.create(&choice("iso", "60", "spanish")).unwrap();
        assert_eq!(session.recent().keyboard, Some("/a.json".into()));
    }
}
