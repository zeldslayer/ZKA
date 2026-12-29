//! U13-C: el catálogo, su búsqueda y lo que pasa al cambiar una elección.

use zka_core::keyboard::{
    catalogue, search, Entry, Fingering, Group, Item, Letters, Preset, Recipe, Refusal, Size,
};

fn names(found: &[Entry]) -> Vec<&str> {
    found.iter().map(|entry| entry.name).collect()
}

#[test]
fn the_catalogue_offers_every_shape_size_and_distribution_with_its_group() {
    let all = catalogue();
    let count = |wanted: fn(&Item) -> bool| all.iter().filter(|e| wanted(&e.item)).count();
    assert_eq!(count(|item| matches!(item, Item::Shape(_))), 9);
    assert_eq!(count(|item| matches!(item, Item::Size(_))), 5);
    assert_eq!(count(|item| matches!(item, Item::Letters(_))), 35);
    let group = |name: &str| {
        let found = all.iter().find(|e| e.name == name);
        found.unwrap_or_else(|| panic!("{name}")).group
    };
    assert_eq!(group("french"), Group::Languages);
    assert_eq!(group("minimak-8-es"), Group::Alternatives);
    assert_eq!(group("maltron-es"), Group::Thumbs);
    assert_eq!(group("iso"), Group::Classic);
    assert_eq!(group("corne"), Group::Split);
    assert_eq!(group("tkl"), Group::Sizes);
    let french = all.iter().find(|e| e.name == "french").unwrap();
    assert_eq!(french.title.es, "Francés (AZERTY)");
    assert_eq!(french.title.en, "French (AZERTY)");
}

#[test]
fn one_search_finds_shapes_sizes_and_distributions_without_accents_or_case() {
    for (written, expected) in [
        ("azerty", &["french"][..]),
        ("Alemán", &["german"]),
        ("ALEMAN", &["german"]),
        ("tkl", &["tkl"]),
        ("dvorak latam", &["dvorak-latam"]),
    ] {
        assert_eq!(names(&search(written)), expected, "{written}");
    }
    assert!(names(&search("sin numérico")).contains(&"tkl"));
    assert!(!names(&search("sin numérico")).contains(&"100"));
    assert_eq!(search("").len(), catalogue().len());
    assert_eq!(search("no existe"), []);
}

#[test]
fn an_option_that_does_not_combine_says_why() {
    let iso = Recipe::of(Preset::Iso);
    let maltron = Item::Letters(Letters::Maltron);
    let refusal = Refusal::Letters {
        shape: Preset::Iso,
        letters: Letters::Maltron,
    };
    assert_eq!(iso.with(maltron).refusal(), Some(refusal));
    // Elegirlo no cambia nada.
    assert_eq!(iso.choose(maltron), (iso, vec![refusal]));
    let size = Item::Size(Size::Tkl);
    assert_eq!(iso.with(size).refusal(), None);
    let tkl = Recipe {
        size: Size::Tkl,
        ..iso
    };
    assert_eq!(iso.choose(size), (tkl, vec![]));
}

#[test]
fn choosing_another_shape_keeps_what_fits_and_says_what_changed() {
    let chosen = Recipe {
        size: Size::S65,
        letters: Letters::French,
        fingering: Fingering::Symmetric,
        ..Recipe::of(Preset::Iso)
    };
    let (corne, changed) = chosen.choose(Item::Shape(Preset::Corne));
    let kept = Recipe {
        letters: Letters::French,
        ..Recipe::of(Preset::Corne)
    };
    assert_eq!(corne, kept);
    assert_eq!(
        changed,
        [
            Refusal::Size {
                shape: Preset::Corne,
                size: Size::S65
            },
            Refusal::Symmetric {
                shape: Preset::Corne
            },
        ]
    );
    let maltron = Recipe {
        letters: Letters::Maltron,
        ..Recipe::of(Preset::Corne)
    };
    let (iso, changed) = maltron.choose(Item::Shape(Preset::Iso));
    assert_eq!(iso, Recipe::of(Preset::Iso));
    assert_eq!(changed.len(), 1);
}

#[test]
fn every_combination_builds_and_is_read_back_or_is_refused() {
    use zka_core::keyboard::Keyboard;
    for shape in Preset::ALL {
        for size in Size::ALL {
            for letters in Letters::ALL {
                let recipe = Recipe {
                    size,
                    letters,
                    ..Recipe::of(shape)
                };
                let what = format!("{} {} {}", shape.name(), size.name(), letters.name());
                match recipe.refusal() {
                    Some(_) => assert!(recipe.build().is_err(), "{what}"),
                    None => {
                        let (built, _) = recipe.build().expect(&what);
                        let written = built.to_json();
                        let read = Keyboard::from_json(written.as_bytes()).expect(&what);
                        assert_eq!(read, built, "{what}");
                    }
                }
            }
        }
    }
}
