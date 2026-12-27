//! Hash de las tablas de patrones. Sus claves son identificadores, no texto.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::sync::OnceLock;

/// Constante impar: la parte fraccionaria de la razón áurea en 64 bits.
const MULTIPLIER: u64 = 0x9E37_79B9_7F4A_7C15;

/// Estado inicial de cada hash: una semilla aleatoria por proceso, para que un
/// texto no pueda preparar colisiones.
#[derive(Clone, Copy)]
pub(super) struct Seeded(u64);

impl Default for Seeded {
    fn default() -> Self {
        static SEED: OnceLock<u64> = OnceLock::new();
        Self(*SEED.get_or_init(|| RandomState::new().hash_one(0_u64)))
    }
}

impl BuildHasher for Seeded {
    type Hasher = Folding;

    fn build_hasher(&self) -> Folding {
        Folding(self.0)
    }
}

pub(super) struct Folding(u64);

impl Hasher for Folding {
    /// Las claves son matrices de `u32`, que llegan como sus bytes.
    fn write(&mut self, bytes: &[u8]) {
        for word in bytes.chunks(4) {
            let mut padded = [0; 4];
            padded[..word.len()].copy_from_slice(word);
            let mixed = self.0 ^ u64::from(u32::from_ne_bytes(padded));
            let product = u128::from(mixed) * u128::from(MULTIPLIER);
            self.0 = product as u64 ^ (product >> 64) as u64;
        }
    }

    /// La longitud de una matriz es la misma en todas las claves.
    fn write_usize(&mut self, _: usize) {}

    fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use std::hash::{BuildHasher, Hash};

    use super::*;

    /// Valores calculados aparte, en Python, con la fórmula del encargo U4-B.
    #[test]
    fn each_word_folds_the_128_bit_product_into_the_state() {
        let hashed = |seed, key: [u32; 3]| {
            let mut hasher = Seeded(seed).build_hasher();
            key.hash(&mut hasher);
            std::hash::Hasher::finish(&hasher)
        };
        assert_eq!(
            hashed(0x0123_4567_89ab_cdef, [1, 2, 3]),
            0x0301_71e3_e514_dc7e
        );
    }

    #[test]
    fn the_seed_is_one_per_process() {
        assert_eq!(Seeded::default().0, Seeded::default().0);
    }
}
