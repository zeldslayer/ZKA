//! Identidad documental: la huella `KLS-FP/1`.

use std::num::NonZeroU64;

use sha2::{Digest, Sha256};

use crate::corpus::base_chars;

/// Nombre del esquema de huella.
pub const SCHEME: &str = "KLS-FP/1";

/// Versión que se serializa.
const VERSION: u16 = 1;

/// Huella de un documento: SHA-256 de sus segmentos con sus longitudes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fingerprint([u8; 32]);

impl Fingerprint {
    /// Huella de un documento formado por esos segmentos, en orden.
    ///
    /// Cada segmento recibe la normalización base (LF y NFC). No retira U+FEFF:
    /// la marca inicial es cosa de la importación.
    pub fn of_segments<S: AsRef<str>>(segments: &[S]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(b"KLS-FP");
        hasher.update(VERSION.to_be_bytes());
        hasher.update((segments.len() as u64).to_be_bytes());
        for segment in segments {
            let segment: String = base_chars(segment.as_ref().chars()).collect();
            hasher.update((segment.len() as u64).to_be_bytes());
            hasher.update(segment.as_bytes());
        }
        Self(hasher.finalize().into())
    }

    /// Los 32 bytes del SHA-256.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Partición de 0 a `partitions - 1`: los primeros 8 bytes, big-endian, módulo K.
    pub fn partition(&self, partitions: NonZeroU64) -> u64 {
        let first = self.0.first_chunk().expect("la huella tiene 32 bytes");
        u64::from_be_bytes(*first) % partitions
    }
}

impl std::fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl std::fmt::Debug for Fingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
