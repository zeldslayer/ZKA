//! KLE: se lee como el editor y se escribe para que lo abra.

mod u10_common;
use u10_common::{geometry, key};
use zka_core::keyboard::kle::{self, Imported};
use zka_core::keyboard::{
    Fingering, Key, Keyboard, KeyboardError, Legend, Preset, ReadError, ReadProblem,
};

fn import(text: &str) -> Imported {
    kle::import(text.as_bytes(), None).unwrap()
}

fn close(key: &Key, x: f64, y: f64) {
    let off = (key.x - x).abs().max((key.y - y).abs());
    assert!(off < 5e-7, "{}: {} {}", key.id, key.x, key.y);
}

/// Lo que lleva cada tecla, con los rótulos entre corchetes y `-` si nada.
fn worn(keyboard: &Keyboard) -> Vec<String> {
    let keys = keyboard.keys().iter();
    keys.map(|key| match keyboard.legend(&key.id) {
        Some(Legend::Text(text)) => text.clone(),
        Some(Legend::Label(label)) => format!("[{label}]"),
        Some(Legend::Dead(mark)) => format!("‹{mark}›"),
        Some(Legend::Function(function)) => format!("{{{}}}", function.name()),
        None => "-".to_owned(),
    })
    .collect()
}

#[test]
fn a_rotation_group_starts_again_at_its_origin() {
    let found = import(r#"[[{"r":30,"rx":6.5,"ry":4.25,"y":-1,"x":1},"",""]]"#).keyboard;
    let [one, two] = found.keys() else {
        panic!("dos teclas");
    };
    close(one, 8.049038, 4.566987);
    close(two, 8.915064, 5.066987);
    assert_eq!((one.angle, two.angle), (30.0, 30.0));
    assert_eq!((one.id.as_str(), two.id.as_str()), ("K001", "K002"));
    // Cada fila baja una unidad y vuelve a `rx`, con el mismo giro.
    let found = import(r#"[[{"r":30,"rx":1,"ry":1},"a"],["b"]]"#).keyboard;
    close(&found.keys()[1], 0.683013, 2.549038);
}

#[test]
fn widths_are_for_one_key_and_offsets_add_up() {
    let imported = import(r##"[["Q",{"w":2},"!\n1"],[{"x":0.5},"A"]]"##);
    let found = imported.keyboard;
    assert_eq!(worn(&found), ["q", "1", "a"]);
    let places = [(0.5, 0.5, 1.0), (2.0, 0.5, 2.0), (1.0, 1.5, 1.0)];
    for (key, (x, y, w)) in found.keys().iter().zip(places) {
        close(key, x, y);
        assert_eq!((key.w, key.h), (w, 1.0));
    }
    assert_eq!(found.name(), "KLE");
    let geometry = found.geometry();
    assert_eq!((geometry.stagger, geometry.split), (None, None));
    assert!(found
        .keys()
        .iter()
        .all(|key| found.finger(&key.id).is_none()));
}

#[test]
fn the_raw_data_of_the_web_is_read_with_its_second_rectangle() {
    let raw = "[\"Q\",\"W\"],\n[{x:0.25,w:1.25,h:2,w2:1.5,h2:1,x2:-0.25},\"Enter\"]";
    let found = import(raw).keyboard;
    assert_eq!(worn(&found), ["q", "w", "{Enter}"]);
    let enter = &found.keys()[2];
    close(enter, 0.875, 2.0);
    assert_eq!(enter.extra, Some([-0.25, 0.0, 1.5, 1.0]));
    // Un segundo rectángulo igual al primero no es nada.
    let same = import(r#"[[{"w":2,"w2":2,"h2":1},"a"]]"#).keyboard;
    assert_eq!(same.keys()[0].extra, None);
    // Una sola fila cruda, y los metadatos.
    assert_eq!(worn(&import(r#"["a","b"]"#).keyboard), ["a", "b"]);
    let named = import("{name:\"Mío\",author:\"x\"},\n[\"a\"]").keyboard;
    assert_eq!(named.name(), "Mío");
    let given = kle::import(br#"[{"name":"suyo"},["a"]]"#, Some("otro")).unwrap();
    assert_eq!(given.keyboard.name(), "otro");
}

/// La leyenda que queda de una sola tecla y cuántas no se conservan.
fn legend(written: &str, alignment: u8) -> (String, usize) {
    let written = written.replace('"', "\\\"").replace('\n', "\\n");
    let found = import(&format!(r#"[[{{"a":{alignment}}},"{written}"]]"#));
    (worn(&found.keyboard).remove(0), found.lost)
}

#[test]
fn the_legend_of_a_key_is_chosen_by_where_the_editor_shows_it() {
    // Con la alineación 4: 0 arriba a la izquierda, 1 abajo a la izquierda,
    // 2 arriba a la derecha, 3 abajo a la derecha, 4 delante, 8 arriba al
    // centro y 10 abajo al centro.
    for (written, alignment, expected, lost) in [
        // Superior e inferior, a la izquierda o al centro: vale la inferior.
        ("!\n1", 4, "1", 0),
        ("\n\n\n\n\n\n\n\n+\n\n*", 4, "*", 0),
        ("!\n1\n\"", 4, "1", 0),
        // Una sola, esté donde esté.
        ("\n\n\nX", 4, "x", 0),
        ("Ñ", 7, "ñ", 0),
        // Varias sin pareja: un rótulo con todas, en el orden en que se ven.
        ("A\n\n€", 4, "[A €]", 0),
        ("a\n\n\nb", 4, "[a b]", 0),
        // Lo de delante no cuenta.
        ("\n\n\n\nfront", 4, "-", 1),
        ("x\n\n\n\nfront", 4, "x", 1),
        // Lo que no es un solo grafema, las flechas, los símbolos técnicos y
        // los de uso privado son rótulos.
        ("F1", 4, "[F1]", 0),
        ("←", 4, "[←]", 0),
        ("⌘", 4, "[⌘]", 0),
        ("⬆", 4, "[⬆]", 0),
        ("\u{f8ff}", 4, "[\u{f8ff}]", 0),
        ("é", 4, "é", 0),
        ("e\u{301}", 4, "é", 0),
        ("", 4, "-", 0),
    ] {
        let found = legend(written, alignment);
        assert_eq!(found, (expected.to_owned(), lost), "{written:?}");
    }
    let long = "x".repeat(45);
    assert_eq!(legend(&long, 4), (format!("[{}]", "x".repeat(40)), 1));
    // `a` dura hasta que se cambia: con la 7, el segundo trozo no se ve.
    let found = import(r#"[[{"a":7},"a"],["\nb"]]"#);
    assert_eq!(
        (worn(&found.keyboard), found.lost),
        (vec!["a".into(), "-".into()], 1)
    );
}

/// La minúscula de `İ` son dos caracteres, `i` y un punto suelto, que ningún
/// texto lleva así: se deja como está.
#[test]
fn a_capital_whose_lowercase_is_not_one_character_stays() {
    for (written, expected) in [("İ", "İ"), ("Ñ", "ñ"), ("ẞ", "ß")] {
        let read = import(&format!("[[\"{written}\"]]"));
        assert_eq!(worn(&read.keyboard), [expected]);
    }
}

#[test]
fn a_legend_of_only_controls_is_not_kept() {
    for (written, expected, lost) in [
        ("\\t", "-", 1),
        ("\\r", "-", 1),
        ("\\t \\t", "-", 1),
        ("1\\n\\t", "1", 1),
        // Un espacio de verdad sigue siendo una letra.
        (" ", " ", 0),
    ] {
        let found = import(&format!("[[\"{written}\"]]"));
        assert_eq!(worn(&found.keyboard), [expected], "{written}");
        assert_eq!(found.lost, lost, "{written}");
    }
}

#[test]
fn decals_and_ghosts_are_counted_and_are_not_keys() {
    let found = import(r#"[[{"d":true},"nota","a",{"g":true},"b"],["c",{"g":false},"d"]]"#);
    assert_eq!(worn(&found.keyboard), ["a", "d"]);
    assert_eq!((found.decals, found.ghosts), (1, 2));
    // Ocupan su sitio.
    close(&found.keyboard.keys()[0], 1.5, 0.5);
    close(&found.keyboard.keys()[1], 1.5, 1.5);
}

fn refused(text: &str) -> ReadError {
    kle::import(text.as_bytes(), None).unwrap_err()
}

fn invalid(place: &str, problem: ReadProblem) -> ReadError {
    let place = place.to_owned();
    ReadError::Invalid { place, problem }
}

#[test]
fn what_the_editor_would_not_read_is_said_where() {
    use ReadProblem::{Model, Rotation, Type, Value};
    for (text, expected) in [
        (r#"[["a"],"b"]"#, invalid("[1]", Type)),
        (r#"[["a",1]]"#, invalid("[0][1]", Type)),
        (r#"[["a",{"r":10},"b"]]"#, invalid("[0][1]", Rotation)),
        (r#"[["a",{"ry":1},"b"]]"#, invalid("[0][1]", Rotation)),
        (r#"[[{"w":"2"},"a"]]"#, invalid("[0][0].w", Type)),
        (r#"[[{"d":1},"a"]]"#, invalid("[0][0].d", Type)),
        (r#"[[{"a":8},"a"]]"#, invalid("[0][0].a", Value)),
        (r#"[[{"a":1.5},"a"]]"#, invalid("[0][0].a", Value)),
        ("[]", invalid("", Model(KeyboardError::KeyCount(0)))),
        (
            r#"[[{"d":true},"a"]]"#,
            invalid("", Model(KeyboardError::KeyCount(0))),
        ),
    ] {
        assert_eq!(refused(text), expected, "{text}");
    }
    let number = |field| {
        let id = "K001".to_owned();
        invalid("", Model(KeyboardError::Number { id, field }))
    };
    for (text, field) in [
        (r#"[[{"x":1e300},"a"]]"#, "x"),
        (r#"[[{"w":-1},"a"]]"#, "w"),
        (r#"[[{"r":1e308},"a"]]"#, "angle"),
    ] {
        assert_eq!(refused(text), number(field), "{text}");
    }
    let many = format!("[[{}\"a\"]]", "\"a\",".repeat(5000));
    assert_eq!(
        refused(&many),
        invalid("", Model(KeyboardError::KeyCount(1001)))
    );
    for text in ["", "[", "[[\"a\",]]", "[{x:}]", "[[\"a\"]] x", "[\"a\"],"] {
        assert!(matches!(refused(text), ReadError::Syntax { .. }), "{text}");
    }
    let deep = "[".repeat(100_000);
    assert!(matches!(
        refused(&deep),
        ReadError::Syntax {
            problem: ReadProblem::Depth,
            ..
        }
    ));
    let huge = r#"[[{"x":1e999},"a"]]"#;
    assert!(matches!(
        refused(huge),
        ReadError::Syntax {
            problem: ReadProblem::Range,
            ..
        }
    ));
    let large = " ".repeat((4 << 20) + 1);
    assert_eq!(refused(&large), ReadError::TooLarge { max_bytes: 4 << 20 });
}

#[test]
fn a_keyboard_is_written_as_the_editor_opens_it() {
    let mut wide = key("C02", 2.0, 0.5);
    wide.w = 2.0;
    let mut turned = key("LT1", 5.0, 3.0);
    turned.angle = 15.0;
    // El orden de las teclas no importa: se escriben por filas.
    let keys = vec![turned, wide, key("C01", 0.5, 0.5), key("B01", 1.25, 1.5)];
    let mut found = Keyboard::new("Mi \"KLE\"", geometry(keys)).unwrap();
    found
        .set_legend("C01", Some(Legend::Text("q".into())))
        .unwrap();
    found
        .set_legend("C02", Some(Legend::Label("Tab".into())))
        .unwrap();
    let expected = r#"[{"name":"Mi \"KLE\""},
["q",{"w":2},"Tab"],
[{"x":0.75},""],
[{"r":15,"rx":5,"ry":3,"y":-0.5,"x":-0.5},""]]
"#;
    assert_eq!(kle::export(&found), expected);
}

/// Cada tecla de `one` está en `other`, en el mismo sitio y con lo mismo.
fn same_keys(one: &Keyboard, other: &Keyboard) {
    assert_eq!(one.keys().len(), other.keys().len());
    // Al releer, un rótulo de un solo grafema es lo mismo que una letra.
    let shown = |keyboard: &Keyboard, id: &str| match keyboard.legend(id) {
        Some(Legend::Text(text) | Legend::Label(text)) => text.clone(),
        Some(Legend::Dead(mark)) => mark.to_string(),
        Some(Legend::Function(function)) => function.name().to_owned(),
        None => String::new(),
    };
    for key in one.keys() {
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-6;
        let found = other.keys().iter().find(|found| {
            near(found.x, key.x) && near(found.y, key.y) && near(found.angle, key.angle)
        });
        let found = found.unwrap_or_else(|| panic!("{key:?}"));
        assert!(
            near(found.w, key.w) && near(found.h, key.h),
            "{key:?} {found:?}"
        );
        assert_eq!(found.extra, key.extra, "{}", key.id);
        assert_eq!(shown(other, &found.id), shown(one, &key.id), "{}", key.id);
    }
}

#[test]
fn what_is_exported_is_imported_in_the_same_places() {
    for preset in Preset::ALL {
        let (built, _) = preset
            .build(preset.letters(), Fingering::Traditional)
            .unwrap();
        let read = import(&kle::export(&built));
        assert_eq!(read.lost, 0);
        assert_eq!(read.keyboard.name(), preset.name());
        same_keys(&built, &read.keyboard);
    }
    // Medidas que no son redondas, muchas seguidas.
    let keys = (0..900).map(|at| {
        let (column, row) = (f64::from(at % 30), f64::from(at / 30));
        let mut made = key(
            &format!("K{at:03}"),
            column * 1.3333333333 - 7.1,
            row * 1.0000007,
        );
        made.w = 1.0 + f64::from(at % 7) / 7.0;
        if at % 5 == 0 {
            made.angle = f64::from(at % 70) - 33.3;
        }
        made
    });
    let odd = Keyboard::new("raro", geometry(keys.collect())).unwrap();
    let read = import(&kle::export(&odd)).keyboard;
    for key in odd.keys() {
        let near =
            |found: &&Key| (found.x - key.x).abs() <= 1e-6 && (found.y - key.y).abs() <= 1e-6;
        assert!(read.keys().iter().any(|found| near(&found)), "{key:?}");
    }
}

#[test]
fn the_html_entities_of_the_editor_are_read() {
    for (written, expected) in [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&amp;", "&"),
        ("&quot;", "\\\""),
        ("&nbsp;", "\u{a0}"),
        // Se descifra una vez.
        ("&amp;lt;", "[&lt;]"),
        ("&lt;b&gt;", "[<b>]"),
        // Las demás se quedan como están.
        ("&copy;", "[&copy;]"),
    ] {
        let found = import(&format!("[[\"{written}\"]]"));
        let expected = expected.replace('\\', "");
        assert_eq!(worn(&found.keyboard), [expected], "{written}");
        assert_eq!(found.lost, 0);
    }
}

#[test]
fn what_could_be_html_is_escaped_when_written() {
    let legends = [
        "<b>", "</p", "<!--", "<?x", "< 1", "<", "a<", "&lt;", "&amp;", "&#65;", "&1", "& x", "&",
        "<<a",
    ];
    let keys = legends.iter().enumerate();
    let keys = keys.map(|(at, _)| key(&format!("K{at:03}"), at as f64, 0.0));
    let mut found = Keyboard::new("n", geometry(keys.collect())).unwrap();
    for (at, legend) in legends.iter().enumerate() {
        let legend = Legend::Label((*legend).to_owned());
        found
            .set_legend(&format!("K{at:03}"), Some(legend))
            .unwrap();
    }
    let written = kle::export(&found);
    for escaped in [
        "\"&lt;b>\"",
        "\"&amp;lt;\"",
        "\"&amp;#65;\"",
        "\"< 1\"",
        "\"& x\"",
        "\"<&lt;a\"",
    ] {
        assert!(written.contains(escaped), "{escaped}: {written}");
    }
    same_keys(&found, &import(&written).keyboard);
}
