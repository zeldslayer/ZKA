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
