//! Particiones de documentos completos (D-095, D-104).

/// Número de particiones de un perfil (K): de 1 a 65.536.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartitionCount(u32);

impl PartitionCount {
    /// `None` si no está entre 1 y 65.536.
    pub fn new(count: u32) -> Option<Self> {
        (1..=65_536).contains(&count).then_some(Self(count))
    }

    /// El número de particiones.
    pub fn get(self) -> u32 {
        self.0
    }
}

impl Default for PartitionCount {
    fn default() -> Self {
        Self(256)
    }
}
