//! El modelo del teclado y sus invariantes.

mod u10_common;
use u10_common::{board, geometry, key};
use zka_core::keyboard::{Key, Keyboard, KeyboardError};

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
    let cases: [(fn(&mut Key), &str); 10] = [
        (|k| k.x = 1000.5, "x"),
        (|k| k.y = -1000.5, "y"),
        (|k| k.x = f64::NAN, "x"),
        (|k| k.w = 0.0, "w"),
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
    for angle in [361.0, f64::NAN] {
        let mut turned = geometry(vec![key("C01", 0.0, 0.0)]);
        turned.right_angle = angle;
        let error = Keyboard::new("n", turned).unwrap_err();
        assert_eq!(error, KeyboardError::HandAngle);
    }
}
