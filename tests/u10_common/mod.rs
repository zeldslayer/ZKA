//! Teclados pequeños para las pruebas de U10.
#![allow(dead_code)]

use zka_core::keyboard::{Geometry, Key, Keyboard};

pub fn key(id: &str, x: f64, y: f64) -> Key {
    Key {
        id: id.to_owned(),
        x,
        y,
        w: 1.0,
        h: 1.0,
        angle: 0.0,
        extra: None,
        shared_thumb: false,
    }
}

pub fn geometry(keys: Vec<Key>) -> Geometry {
    Geometry {
        stagger: None,
        split: None,
        left_angle: 0.0,
        right_angle: 0.0,
        keys,
    }
}

pub fn board(keys: Vec<Key>) -> Keyboard {
    Keyboard::new("Prueba", geometry(keys)).unwrap()
}
