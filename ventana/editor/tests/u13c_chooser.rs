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
