//! Teclados y textos pequeños para las pruebas del cálculo (U11-B).
#![allow(dead_code)]

use std::num::NonZeroUsize;

use zka_core::corpus::{process, Document, Profile};
use zka_core::evaluation::{analyze, Analysis, Fraction, Frequencies, Metric, Options};
use zka_core::keyboard::{Finger, Function, Geometry, Key, Keyboard, Legend, Slot};
use zka_core::statistics::{count, Counts, Family};

/// Una tecla por cada entrada: id, dedo y lo que lleva en `base`/`plain`.
pub fn board(keys: &[(&str, Finger, Legend)]) -> Keyboard {
    let geometry = Geometry {
        stagger: None,
        split: None,
        left_angle: 0.0,
        right_angle: 0.0,
        keys: keys
            .iter()
            .enumerate()
            .map(|(at, (id, _, _))| Key {
                id: (*id).to_owned(),
                x: at as f64,
                y: 0.0,
                w: 1.0,
                h: 1.0,
                angle: 0.0,
                extra: None,
                shared_thumb: false,
            })
            .collect(),
    };
    let mut board = Keyboard::new("Prueba", geometry).unwrap();
    for (id, finger, legend) in keys {
        board.assign(id, Some(*finger)).unwrap();
        board
            .set_slot(id, Slot::PLAIN, Some(legend.clone()))
            .unwrap();
    }
    board
}

pub fn text(value: &str) -> Legend {
    Legend::Text(value.to_owned())
}

pub fn shift() -> Legend {
    Legend::Function(Function::Shift)
}

pub fn skip(distance: usize) -> Family {
    Family::Skipgrams(NonZeroUsize::new(distance).unwrap())
}

pub fn all_families() -> [Family; 6] {
    [
        Family::Unigrams,
        Family::Bigrams,
        Family::Trigrams,
        skip(1),
        skip(2),
        skip(3),
    ]
}

/// Cada texto, un documento.
pub fn counts_of(texts: &[&str], families: &[Family]) -> Counts {
    let documents: Vec<Document> = texts
        .iter()
        .map(|t| Document::from_segments([*t]))
        .collect();
    count(&process(&documents, &Profile::default()), families).unwrap()
}

pub fn evaluate(board: &Keyboard, written: &str, options: &Options) -> Analysis {
    let counts = counts_of(&[written], &all_families());
    analyze(board, &Frequencies::from_counts(&counts), options).unwrap()
}

/// `(parte, total)` de un cociente con conteos exactos.
pub fn exact(found: Option<Fraction>) -> (u128, u128) {
    let found = found.expect("disponible");
    (found.part.count().unwrap(), found.whole.count().unwrap())
}

pub fn metric(found: &Analysis, metric: Metric) -> (u128, u128) {
    exact(found.metric(metric))
}
