//! U13-B2, punto 7: en la imagen por carga, el porcentaje cabe entero.

mod u10_common;

use u10_common::{board, key};
use zka_core::keyboard::{svg, Fingering, Keyboard, Legend, Letters, Level, Preset, Slot};

/// El ancho de «100,00 %» en em, con los avances de DejaVu Sans, la letra
/// `sans-serif` de ancho mayor: cinco cifras de 0,636, coma y espacio de 0,318
/// y el signo de 0,950.
const WHOLE: f64 = (5.0 * 636.0 + 2.0 * 318.0 + 950.0) / 1000.0;
/// El de la arroba, 1 em.
const AT: f64 = 1.0;

fn attribute(line: &str, name: &str) -> Option<f64> {
    let from = line.split(&format!(" {name}=\"")).nth(1)?;
    from.split('"').next()?.parse().ok()
}

fn checked(mut keyboard: Keyboard) {
    let ids: Vec<String> = keyboard.keys().iter().map(|it| it.id.clone()).collect();
    let altgr = Slot {
        layer: None,
        level: Level::AltGr,
    };
    // Con símbolo de AltGr en una de cada dos.
    for id in ids.iter().step_by(2) {
        keyboard
            .set_slot(id, altgr, Some(Legend::Text("@".to_owned())))
            .unwrap();
    }
    let share = svg::KeyShare {
        heat: 1.0,
        text: "100,00 %".to_owned(),
    };
    let shares = vec![Some(share); ids.len()];
    let drawn = svg::draw_load(&keyboard, None, &shares, &[]);
    for (at, key) in keyboard.keys().iter().enumerate() {
        let from = drawn.find(&format!("<g id=\"{}\"", key.id)).unwrap();
        let group = &drawn[from..from + drawn[from..].find("</g>").unwrap()];
        let line = group
            .lines()
            .find(|line| line.ends_with(">100,00 %</text>"))
            .unwrap_or_else(|| panic!("{}: recortado o ausente en {group}", key.id));
        let (x, y) = (attribute(line, "x").unwrap(), attribute(line, "y").unwrap());
        let size = attribute(line, "font-size").unwrap();
        let width = WHOLE * size;
        let left = match line.contains("text-anchor=\"start\"") {
            true => x,
            false => x - width / 2.0,
        };
        let (cx, cy) = (key.x * 54.0, key.y * 54.0);
        let (half, high) = (key.w * 27.0 - 2.0, key.h * 27.0 - 2.0);
        assert!(
            left >= cx - half - 0.01,
            "{}: se sale por la izquierda",
            key.id
        );
        assert!(
            left + width <= cx + half + 0.01,
            "{}: {size} se sale por la derecha",
            key.id
        );
        // Centrado con `dy` de 0,35 em: las cifras acaban ahí.
        assert!(
            y + 0.35 * size <= cy + high + 0.01,
            "{}: se sale por abajo",
            key.id
        );
        if at % 2 == 0 {
            let symbol = group.lines().find(|line| line.ends_with(">@</text>"));
            if let Some(symbol) = symbol {
                let from =
                    attribute(symbol, "x").unwrap() - AT * attribute(symbol, "font-size").unwrap();
                assert!(left + width <= from + 0.01, "{}: pisa el símbolo", key.id);
            }
        }
    }
}

#[test]
fn every_key_of_every_shape_shows_the_whole_share() {
    for preset in Preset::ALL {
        let (keyboard, _) = preset.build(Letters::None, Fingering::Traditional).unwrap();
        checked(keyboard);
    }
}

#[test]
fn small_keys_show_it_too_in_smaller_letters() {
    let small = |id: &str, x: f64, w: f64, h: f64| {
        let mut key = key(id, x, 0.5);
        (key.w, key.h) = (w, h);
        key
    };
    checked(board(vec![
        small("C01", 0.0, 0.5, 1.0),
        small("C02", 2.0, 0.5, 0.5),
        small("C03", 4.0, 1.0, 0.5),
    ]));
}
