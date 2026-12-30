//! U13-D, punto 8: qué está elegido para el teclado abierto.

mod common;

use common::{session, Folder};
use zka_core::keyboard::{catalogue, Fingering, Item, Keyboard, Letters, Preset, Recipe, Size};
use zka_editor::{Choice, Edit, Finger, Level, Origin, Session};

/// Todas las que combinan, en el orden del catálogo.
fn recipes() -> Vec<Recipe> {
    let letters: Vec<Letters> = catalogue()
        .iter()
        .filter_map(|entry| match entry.item {
            Item::Letters(letters) => Some(letters),
            _ => None,
        })
        .collect();
    let mut found = Vec::new();
    for shape in Preset::ALL {
        for &size in shape.sizes() {
            for &letters in &letters {
                let recipe = Recipe {
                    size,
                    letters,
                    ..Recipe::of(shape)
                };
                if recipe.refusal().is_none() {
                    found.push(recipe);
                }
            }
        }
    }
    found
}

fn choice(recipe: &Recipe) -> Choice {
    Choice {
        shape: recipe.shape.name().to_owned(),
        size: recipe.size.name().to_owned(),
        letters: recipe.letters.name().to_owned(),
    }
}

fn built(choice: &Choice) -> Keyboard {
    let recipe = Recipe {
        shape: Preset::from_name(&choice.shape).unwrap(),
        size: Size::from_name(&choice.size).unwrap(),
        letters: Letters::from_name(&choice.letters).unwrap(),
        fingering: Fingering::Traditional,
    };
    recipe.build().unwrap().0
}

/// La suya o una que construye el mismo teclado.
fn check(session: &Session, recipe: &Recipe, when: &str) {
    let own = choice(recipe);
    let found = session.current_choice().expect(when);
    assert!(
        found == own || built(&found) == built(&own),
        "{when}: {own:?} dio {found:?}"
    );
}

#[test]
fn every_recipe_of_the_catalogue_gives_its_own_choice_also_after_changes() {
    let (mut session, _home): (Session, Folder) = session("elegido");
    for recipe in recipes() {
        session.create(&choice(&recipe)).unwrap();
        check(&session, &recipe, "recién creado");
        let ids: Vec<String> = session
            .view(None, Level::Plain, zka_editor::LoadScope::All)
            .keys
            .iter()
            .map(|key| key.id.clone())
            .collect();
        let has = |id: &&str| ids.iter().any(|own| own == id);
        // Dos teclas del bloque de letras; las que haya.
        let two: Vec<&str> = ["C01", "C02", "D01", "D02"]
            .into_iter()
            .filter(has)
            .collect();
        session
            .edit(Edit::Swap {
                one: two[0].into(),
                other: two[1].into(),
                layer: None,
                only: None,
            })
            .unwrap();
        check(&session, &recipe, "con dos intercambiadas");
        session
            .edit(Edit::SetFinger {
                key: two[0].into(),
                finger: None,
                rest: false,
                shared: false,
            })
            .unwrap();
        check(&session, &recipe, "sin un dedo");
        let (keyboard, _) = recipe.build().unwrap();
        if let Some(shared) = keyboard.keys().iter().find(|key| key.shared_thumb) {
            session
                .edit(Edit::SetFinger {
                    key: shared.id.clone(),
                    finger: Some(Finger::Rt),
                    rest: false,
                    shared: false,
                })
                .unwrap();
            check(&session, &recipe, "sin compartir la barra");
        }
    }
}

#[test]
fn a_keyboard_imported_from_kle_has_no_choice() {
    let (mut session, home) = session("de-kle");
    assert_eq!(session.current_choice(), None);
    let path = home.join("dos.json");
    std::fs::write(&path, r#"[["q","w"]]"#).unwrap();
    session.open(Origin::File(path)).unwrap();
    assert_eq!(session.current_choice(), None);
}
