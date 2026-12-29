//! U13-C, correcciones 4: el dibujo de los tamaños nuevos.

use zka_core::keyboard::{svg, Preset, Recipe, Size};

/// En un 100 %, «Bloq Despl» no cabe en una línea de su tecla: va en dos, sin
/// recortar.
#[test]
fn a_two_word_label_that_does_not_fit_goes_in_two_lines() {
    let recipe = Recipe {
        size: Size::Full,
        ..Recipe::of(Preset::Iso)
    };
    let (keyboard, _) = recipe.build().unwrap();
    let drawing = svg::draw(&keyboard, true);
    assert!(!drawing.contains('…'), "{drawing}");
    for word in [">Bloq</text>", ">Despl</text>"] {
        assert!(drawing.contains(word), "{word}");
    }
    // Lo que cabe en una línea sigue en una.
    assert!(drawing.contains(">Bloq Num</text>"));
}
