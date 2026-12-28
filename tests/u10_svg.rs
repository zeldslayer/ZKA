//! El dibujo SVG.

mod u10_common;
use u10_common::{board, geometry, key};
use zka_core::keyboard::{svg, Finger, Fingering, Keyboard, Legend, Preset};

/// El `viewBox`, leído del dibujo.
fn view(drawing: &str) -> &str {
    let from = drawing.split("viewBox=\"").nth(1).unwrap();
    from.split('"').next().unwrap()
}

/// El grupo de una tecla.
fn group<'a>(drawing: &'a str, id: &str) -> &'a str {
    let from = drawing.find(&format!("<g id=\"{id}\"")).unwrap();
    let rest = &drawing[from..];
    let next = rest[1..].find("<g id=").map_or(rest.len(), |at| at + 1);
    &rest[..next]
}

#[test]
fn the_drawing_holds_every_key_with_a_quarter_unit_around() {
    let one = board(vec![key("C01", 0.5, 0.5)]);
    assert_eq!(view(&svg::draw(&one, false)), "-13.5 -13.5 81 81");
    let mut turned = key("C01", 0.0, 0.0);
    turned.angle = 45.0;
    let found = svg::draw(&board(vec![turned]), false);
    assert_eq!(view(&found), "-51.684 -51.684 103.368 103.368");
    assert!(group(&found, "C01").contains("rotate(45 0 0)"), "{found}");
    // El segundo rectángulo también cuenta.
    let mut enter = key("C13", 0.0, 0.0);
    (enter.w, enter.h) = (1.25, 2.0);
    enter.extra = Some([-0.25, 0.0, 1.5, 1.0]);
    assert_eq!(
        view(&svg::draw(&board(vec![enter]), false)),
        "-60.75 -67.5 108 135"
    );
}

#[test]
fn it_stands_alone_and_escapes_what_is_foreign() {
    let keys = vec![key("C01", 0.5, 0.5), key("C02", 1.5, 0.5)];
    let mut found = Keyboard::new("a<b>&\"'\u{ffff}", geometry(keys)).unwrap();
    let text = Legend::Text("<".to_owned());
    let label = Legend::Label("</text><script>".to_owned());
    found.set_legend("C01", Some(text)).unwrap();
    found.set_legend("C02", Some(label)).unwrap();
    let drawing = svg::draw(&found, false);
    assert!(drawing.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(drawing.ends_with("</svg>\n"));
    assert!(drawing.contains("<title>a&lt;b&gt;&amp;&quot;&apos;\u{fffd}</title>"));
    assert!(group(&drawing, "C01").contains(">&lt;</text>"), "{drawing}");
    assert!(group(&drawing, "C02").contains("&lt;/text&gt;&lt;script&gt;</text>"));
    for foreign in ["<script", "href", "url(", "@import", "<image"] {
        assert!(!drawing.contains(foreign), "{foreign}");
    }
    assert_eq!(svg::draw(&found, false), drawing);
    // Lo largo va más pequeño.
    let size = |id| -> f64 {
        let from = group(&drawing, id).split("font-size=\"").nth(1).unwrap();
        from.split('"').next().unwrap().parse().unwrap()
    };
    assert!(size("C02") < size("C01"));
}

#[test]
fn fingers_are_told_by_colour_code_and_rest_mark() {
    let (built, _) = Preset::Iso
        .build(Preset::Iso.letters(), Fingering::Traditional)
        .unwrap();
    let plain = svg::draw(&built, false);
    let with = svg::draw(&built, true);
    assert!(!plain.contains(">LP<") && !plain.contains("class=\"rest\""));
    for finger in Finger::ALL {
        assert!(with.contains(&format!(">{}<", finger.code())) || finger == Finger::Lt);
    }
    assert!(group(&with, "C01").contains("class=\"rest\""));
    assert!(!group(&with, "C05").contains("class=\"rest\""));
    // En la barra reposan los dos pulgares.
    assert!(
        group(&with, "A03").contains(">RT+LT<"),
        "{}",
        group(&with, "A03")
    );
    let fill = |id| {
        let from = group(&with, id).split("fill=\"").nth(1).unwrap();
        from.split('"').next().unwrap().to_owned()
    };
    assert_eq!(fill("C01"), fill("D01"));
    assert_ne!(fill("C01"), fill("C02"));
}
