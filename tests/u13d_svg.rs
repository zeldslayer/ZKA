//! U13-D, punto 4: la marca de reposo en el dibujo. En unidades de 54 por tecla:
//! las del encargo (de 60) por 0,9.

use zka_core::keyboard::{svg, Fingering, Keyboard, Letters, Preset};

fn iso() -> Keyboard {
    Preset::Iso
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap()
        .0
}

fn group<'a>(drawn: &'a str, id: &str) -> &'a str {
    let from = drawn.find(&format!("<g id=\"{id}\"")).unwrap();
    &drawn[from..from + drawn[from..].find("</g>").unwrap()]
}

/// Los colores de las teclas en que no reposa nadie, en claro (encargo).
const OTHERS: [(&str, &str); 6] = [
    ("E01", "#ec9993"), // meñique
    ("E02", "#e5bc76"), // anular
    ("E03", "#bce4a1"), // medio
    ("C05", "#6dcfeb"), // índice izquierdo
    ("C06", "#bfe6f2"), // índice derecho
    ("A02", "#b2b2ba"), // pulgar
];

#[test]
fn with_fingers_the_rest_keys_keep_their_colour_and_carry_a_line() {
    let drawn = svg::draw(&iso(), true);
    // C01: centro (121,5, 135), abajo en 162.
    let rest = group(&drawn, "C01");
    assert!(
        rest.contains("<rect class=\"rest\" x=\"112.5\" y=\"150.3\" width=\"18\" height=\"3.6\"/>"),
        "{rest}"
    );
    assert!(rest.contains("fill=\"#f8a49d\""));
    for (id, colour) in OTHERS {
        let other = group(&drawn, id);
        assert!(
            other.contains(&format!("fill=\"{colour}\"")),
            "{id}: {other}"
        );
        assert!(!other.contains("class=\"rest\""), "{id}");
    }
    assert!(!drawn.contains("<circle"));
    // La barra, compartida: una raya a cada lado de su centro (371,25).
    let space = group(&drawn, "A03");
    assert_eq!(space.matches("class=\"rest\"").count(), 2);
    assert!(
        space.contains("x=\"351.25\"") && space.contains("x=\"373.25\""),
        "{space}"
    );
}

#[test]
fn by_load_there_is_a_line_too_and_without_either_nothing_changes() {
    let keyboard = iso();
    let drawn = svg::draw_load(&keyboard, None, &[], &[]);
    assert!(group(&drawn, "C01")
        .contains("<rect class=\"rest\" x=\"112.5\" y=\"155\" width=\"18\" height=\"2.7\"/>"));
    assert!(!group(&drawn, "E01").contains("class=\"rest\""));
    let plain = svg::draw(&keyboard, false);
    assert!(!plain.contains("class=\"rest\"") && !plain.contains("#ec9993"));
}

/// Los diez colores de `ventana/ui/src/colores.ts` que siguen a `mark` en el
/// tema claro, en el orden de los dedos.
fn window(mark: &str) -> Vec<&'static str> {
    let source = include_str!("../ventana/ui/src/colores.ts");
    let theme = &source[source.find("nombre: \"Pastel\"").unwrap()..];
    let from = &theme[theme.find(mark).unwrap() + mark.len()..];
    let call = &from[..from.find(')').unwrap()];
    // Meñique, anular, medio, índice izquierdo, índice derecho y pulgar.
    let six: Vec<&str> = call.split('"').skip(1).step_by(2).collect();
    [0, 1, 2, 3, 5, 5, 4, 2, 1, 0].map(|at| six[at]).to_vec()
}

#[test]
fn the_colours_are_the_ones_of_the_window() {
    assert_eq!(window("dedos: porDedo("), svg::COLOURS);
    assert_eq!(window("otras: porDedo("), svg::OTHER_COLOURS);
}

/// Con solo dos teclas, la frase es más ancha que el teclado: 190 unidades a
/// 10 px, medidas en el navegador (revisión de U13-D).
#[test]
fn a_narrow_drawing_is_as_wide_as_its_sentence() {
    let keyboard = zka_core::keyboard::kle::import(br#"[["q","w"]]"#, None)
        .unwrap()
        .keyboard;
    let note = "Solo base, Shift + AltGr: ninguna pulsación";
    let wide = |drawn: &str| -> (f64, f64) {
        let view = drawn.split("viewBox=\"").nth(1).unwrap();
        let mut view = view.split(['"', ' ']).map(|it| it.parse().unwrap());
        let (start, _, width): (f64, f64, f64) = (
            view.next().unwrap(),
            view.next().unwrap(),
            view.next().unwrap(),
        );
        (start, width)
    };
    // Sin frase, dos teclas y un cuarto a cada lado.
    let bare = svg::draw_load(&keyboard, None, &[], &[]);
    assert_eq!(wide(&bare), (-13.5, 135.0));
    let drawn = svg::draw_load_noted(&keyboard, None, &[], &[], Some(note));
    let (start, width) = wide(&drawn);
    assert!(width >= 190.0, "{width}");
    // Centrado: las teclas en medio y la frase con ellas.
    assert!((start + width / 2.0 - 54.0).abs() < 0.01, "{start} {width}");
    assert!(drawn.contains(&format!("width=\"{width}\"")), "{drawn}");
}
