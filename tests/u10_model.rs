//! El modelo del teclado y sus invariantes.

mod u10_common;
use u10_common::{board, geometry, key};
use zka_core::keyboard::{Finger, Hand, Key, Keyboard, KeyboardError, Legend};

fn refused(name: &str, keys: Vec<Key>) -> KeyboardError {
    Keyboard::new(name, geometry(keys)).unwrap_err()
}

#[test]
fn a_keyboard_has_a_name_and_from_1_to_1000_keys_with_their_own_ids() {
    let found = board(vec![key("C01", 0.5, 0.5), key("A1234567", 1.5, 0.5)]);
    assert_eq!(found.name(), "Prueba");
    assert_eq!(found.keys().len(), 2);

    for name in ["", "a\tb", &"x".repeat(201)] {
        assert_eq!(
            refused(name, vec![key("C01", 0.0, 0.0)]),
            KeyboardError::Name
        );
    }
    assert_eq!(refused("n", vec![]), KeyboardError::KeyCount(0));
    let many: Vec<Key> = (0..1001)
        .map(|i| key(&format!("K{i:04}"), 0.0, 0.0))
        .collect();
    assert_eq!(refused("n", many), KeyboardError::KeyCount(1001));
    for id in ["C", "c01", "1C", "C-1", "A12345678", "CÑ"] {
        let error = refused("n", vec![key(id, 0.0, 0.0)]);
        assert_eq!(error, KeyboardError::Id(id.to_owned()));
    }
    assert_eq!(
        refused("n", vec![key("C01", 0.0, 0.0), key("C01", 1.0, 0.0)]),
        KeyboardError::RepeatedId("C01".to_owned())
    );
}

#[test]
fn numbers_are_finite_and_within_their_limits() {
    type Spoil = fn(&mut Key);
    let cases: [(Spoil, &str); 14] = [
        (|k| k.x = 1000.5, "x"),
        (|k| k.y = -1000.5, "y"),
        (|k| k.x = f64::NAN, "x"),
        (|k| k.w = 0.0, "w"),
        (|k| k.w = 0.009, "w"),
        (|k| k.h = 0.009, "h"),
        (|k| k.extra = Some([0.0, 0.0, 0.009, 1.0]), "extra"),
        (|k| k.extra = Some([0.0, 0.0, 1.0, 0.009]), "extra"),
        (|k| k.w = 100.5, "w"),
        (|k| k.h = -1.0, "h"),
        (|k| k.angle = 360.5, "angle"),
        (|k| k.angle = f64::INFINITY, "angle"),
        (|k| k.extra = Some([0.0, 0.0, 0.0, 1.0]), "extra"),
        (|k| k.extra = Some([f64::NAN, 0.0, 1.0, 1.0]), "extra"),
    ];
    for (spoil, field) in cases {
        let mut bad = key("C01", 0.0, 0.0);
        spoil(&mut bad);
        let id = "C01".to_owned();
        assert_eq!(refused("n", vec![bad]), KeyboardError::Number { id, field });
    }
    let mut limit = key("C01", -1000.0, 1000.0);
    (limit.w, limit.h, limit.angle) = (100.0, 100.0, -360.0);
    board(vec![limit]);
    let mut smallest = key("C01", 0.0, 0.0);
    (smallest.w, smallest.h) = (0.01, 0.01);
    board(vec![smallest]);
    for angle in [361.0, f64::NAN] {
        let mut turned = geometry(vec![key("C01", 0.0, 0.0)]);
        turned.right_angle = angle;
        let error = Keyboard::new("n", turned).unwrap_err();
        assert_eq!(error, KeyboardError::HandAngle);
    }
}

#[test]
fn a_finger_rests_on_its_own_key_or_a_thumb_on_a_shared_one_of_the_other() {
    let mut shared = key("A01", 2.0, 0.0);
    shared.shared_thumb = true;
    let mut found = board(vec![key("C01", 0.0, 0.0), key("A02", 1.0, 0.0), shared]);
    for (id, finger) in [
        ("C01", Finger::Lp),
        ("A01", Finger::Rt),
        ("A02", Finger::Rt),
    ] {
        assert_eq!(found.assign(id, Some(finger)).unwrap(), []);
        assert_eq!(found.finger(id), Some(finger));
    }
    found.set_rest(Finger::Lp, Some("C01")).unwrap();
    found.set_rest(Finger::Rt, Some("A01")).unwrap();
    found.set_rest(Finger::Lt, Some("A01")).unwrap();
    assert_eq!(found.rest(Finger::Lt), Some("A01"));
    assert_eq!(found.resting("A01"), [Finger::Lt, Finger::Rt]);
    // Ni un dedo que no es pulgar, ni un pulgar en una tecla sin compartir.
    for (finger, id) in [
        (Finger::Lr, "C01"),
        (Finger::Lt, "A02"),
        (Finger::Lp, "A01"),
    ] {
        let error = found.set_rest(finger, Some(id)).unwrap_err();
        let id = id.to_owned();
        assert_eq!(error, KeyboardError::Rest { finger, id });
    }
    let unknown = KeyboardError::UnknownKey("Z99".to_owned());
    assert_eq!(
        found.set_rest(Finger::Lp, Some("Z99")).unwrap_err(),
        unknown
    );
    assert_eq!(found.assign("Z99", None).unwrap_err(), unknown);

    // Lo que deja de cumplirse se retira y se dice.
    assert_eq!(found.set_shared_thumb("A01", false).unwrap(), [Finger::Lt]);
    assert_eq!(found.rest(Finger::Lt), None);
    assert_eq!(found.assign("C01", Some(Finger::Lr)).unwrap(), [Finger::Lp]);
    assert_eq!(found.assign("A01", None).unwrap(), [Finger::Rt]);
    assert_eq!(found.finger("A01"), None);
}

#[test]
fn a_key_writes_one_grapheme_wears_a_label_or_is_empty() {
    let mut found = board(vec![key("C01", 0.0, 0.0), key("C02", 1.0, 0.0)]);
    let text = |t: &str| Legend::Text(t.to_owned());
    let label = |t: &str| Legend::Label(t.to_owned());
    for good in [
        text("ñ"),
        text(" "),
        text("👩‍👩‍👦"),
        label("Enter"),
        label(&"é".repeat(40)),
    ] {
        found.set_legend("C01", Some(good.clone())).unwrap();
        assert_eq!(found.legend("C01"), Some(&good));
    }
    // Un grafema de hasta 64 puntos de código.
    let longest = format!("q{}", "\u{301}".repeat(63));
    found.set_legend("C01", Some(text(&longest))).unwrap();
    let longer = text(&format!("{longest}\u{301}"));
    let error = found.set_legend("C01", Some(longer)).unwrap_err();
    assert_eq!(error, KeyboardError::Text("C01".to_owned()));
    // La misma letra en dos teclas vale.
    found.set_legend("C01", Some(text("a"))).unwrap();
    found.set_legend("C02", Some(text("a"))).unwrap();
    for bad in ["", "ab", "\n", "n\u{303}"] {
        let error = found.set_legend("C01", Some(text(bad))).unwrap_err();
        assert_eq!(error, KeyboardError::Text("C01".to_owned()), "{bad:?}");
    }
    for bad in ["", "a\tb", &"x".repeat(41)] {
        let error = found.set_legend("C01", Some(label(bad))).unwrap_err();
        assert_eq!(error, KeyboardError::Label("C01".to_owned()), "{bad:?}");
    }
    found.set_legend("C02", Some(label("Tab"))).unwrap();
    found.swap("C01", "C02").unwrap();
    assert_eq!(found.legend("C01"), Some(&label("Tab")));
    assert_eq!(found.legend("C02"), Some(&text("a")));
    found.set_legend("C01", None).unwrap();
    assert_eq!(found.legend("C01"), None);
}

fn close(found: Option<(f64, f64)>, expected: (f64, f64)) {
    let (x, y) = found.unwrap();
    let off = (x - expected.0).abs().max((y - expected.1).abs());
    assert!(off < 1e-9, "{x} {y} {expected:?}");
}

#[test]
fn each_hand_measures_from_its_index_rest_towards_the_pinky_and_the_thumb() {
    let keys = vec![key("C04", 4.0, 2.0), key("C07", 7.0, 2.0)];
    let mut found = board(keys);
    assert_eq!(found.local(Hand::Left, (4.0, 2.0)), None);
    for (id, finger) in [("C04", Finger::Li), ("C07", Finger::Ri)] {
        found.assign(id, Some(finger)).unwrap();
        found.set_rest(finger, Some(id)).unwrap();
    }
    // A la izquierda del índice izquierdo está su meñique; hacia abajo, el pulgar.
    close(found.local(Hand::Left, (1.0, 3.0)), (3.0, 1.0));
    close(found.local(Hand::Right, (10.0, 1.0)), (3.0, -1.0));

    // Manos giradas 90 grados en el sentido del reloj y al revés: el meñique de
    // la izquierda queda arriba, y el de la derecha, también.
    let mut turned = geometry(vec![key("C04", 4.0, 2.0), key("C07", 7.0, 2.0)]);
    (turned.left_angle, turned.right_angle) = (90.0, -90.0);
    let mut found = Keyboard::new("n", turned).unwrap();
    for (id, finger) in [("C04", Finger::Li), ("C07", Finger::Ri)] {
        found.assign(id, Some(finger)).unwrap();
        found.set_rest(finger, Some(id)).unwrap();
    }
    close(found.local(Hand::Left, (4.0, 1.0)), (1.0, 0.0));
    close(found.local(Hand::Left, (3.0, 2.0)), (0.0, 1.0));
    close(found.local(Hand::Right, (7.0, 1.0)), (1.0, 0.0));
    close(found.local(Hand::Right, (8.0, 2.0)), (0.0, 1.0));
}
