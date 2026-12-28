//! KLE: se lee como el editor y se escribe para que lo abra.

use zka_core::keyboard::kle::{self, Imported};
use zka_core::keyboard::{Key, Keyboard, KeyboardError, Legend, ReadError, ReadProblem};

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
    assert_eq!(worn(&found), ["q", "w", "[Enter]"]);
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
        ("!\n1", 4, "1", 1),
        ("\n\n\n\n\n\n\n\n+\n\n*", 4, "*", 1),
        ("!\n1\n\"", 4, "1", 2),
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
