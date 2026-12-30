//! El dibujo SVG.

mod u10_common;
use u10_common::{board, geometry, key};
use zka_core::keyboard::{svg, Finger, Fingering, Keyboard, Legend, Letters, Preset};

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
    let label = Legend::Label("</g><b>".to_owned());
    found.set_legend("C01", Some(text)).unwrap();
    found.set_legend("C02", Some(label)).unwrap();
    let drawing = svg::draw(&found, false);
    assert!(drawing.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(drawing.ends_with("</svg>\n"));
    assert!(drawing.contains("<title>a&lt;b&gt;&amp;&quot;&apos;\u{fffd}</title>"));
    assert!(group(&drawing, "C01").contains(">&lt;</text>"), "{drawing}");
    assert!(group(&drawing, "C02").contains("&lt;/g&gt;&lt;b&gt;</text>"));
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
    // Un dedo tiene dos colores: el de su reposo y el de sus demás teclas (Q162).
    assert_eq!(fill("D01"), fill("B01"));
    assert_ne!(fill("C01"), fill("D01"));
    assert_ne!(fill("C01"), fill("C02"));
}

#[test]
fn no_text_leaves_its_key() {
    let keys = ["C01", "C02", "C03", "C04"];
    let mut found = board((0..4).map(|at| key(keys[at], at as f64, 0.0)).collect());
    let long = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLM";
    assert_eq!(long.len(), 39);
    for (id, label) in [("C01", "半角/全角"), ("C02", "WWWWWWWW"), ("C03", long)] {
        let label = Legend::Label(label.to_owned());
        found.set_legend(id, Some(label)).unwrap();
    }
    let drawing = svg::draw(&found, false);
    assert!(!drawing.contains("dominant-baseline"), "{drawing}");
    // 46 unidades libres: 1 em por carácter ancho y 0,7 por los demás.
    for (id, size, content) in [
        ("C01", "9.787", "半角/全角"),
        ("C02", "8.214", "WWWWWWWW"),
        // A tamaño 7 caben 8 letras y los puntos.
        ("C03", "7", "abcdefgh…"),
    ] {
        let expected = format!("font-size=\"{size}\" dy=\"0.35em\">{content}</text>");
        assert!(
            group(&drawing, id).contains(&expected),
            "{}",
            group(&drawing, id)
        );
    }
    assert!(group(&drawing, "C03").contains(&format!("<title>{long}</title>")));
    assert!(!group(&drawing, "C02").contains("<title>"));

    // Lo que no cabe ni así no se escribe, pero queda en el título.
    let mut tiny = key("C01", 0.0, 0.0);
    (tiny.w, tiny.h) = (0.1, 0.1);
    let mut small = board(vec![tiny]);
    small
        .set_legend("C01", Some(Legend::Text("W".into())))
        .unwrap();
    small.assign("C01", Some(Finger::Lp)).unwrap();
    let drawing = svg::draw(&small, true);
    assert!(!drawing.contains("<text"), "{drawing}");
    assert!(
        group(&drawing, "C01").contains("<title>W LP</title>"),
        "{drawing}"
    );
}

/// Q130: los colores son los del tema claro de la ventana (valores en
/// `docs/ENCARGO-U13A.md`), uno por dedo.
#[test]
fn each_finger_has_the_colour_of_the_window() {
    let (keyboard, _) = Preset::Iso
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap();
    let drawn = svg::draw(&keyboard, true);
    let filled = |colour: &str| drawn.contains(&format!("fill=\"{colour}\""));
    for colour in [
        "#f8a49d", "#f1c781", "#c7f0ac", "#79daf7", "#caf1fe", "#bdbdc5",
    ] {
        assert!(filled(colour), "falta {colour}");
    }
    let window = include_str!("../ventana/ui/src/colores.ts");
    for colour in drawn
        .split("fill=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
    {
        let ink = matches!(colour, "#222222" | "#ffffff");
        assert!(
            ink || window.contains(colour),
            "no es de la ventana: {colour}"
        );
    }
}
