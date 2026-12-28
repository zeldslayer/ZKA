//! Cantidades: conteos exactos o tasas por grafema.

/// Un número de sucesos: entero exacto con conteos, o por grafema del texto con
/// una mezcla.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Amount {
    /// Un conteo.
    Count(u128),
    /// Sucesos por grafema.
    Rate(f64),
}

impl Amount {
    /// El conteo, si es exacto.
    pub fn count(self) -> Option<u128> {
        match self {
            Self::Count(count) => Some(count),
            Self::Rate(_) => None,
        }
    }

    /// El valor, para mostrarlo.
    pub fn value(self) -> f64 {
        match self {
            Self::Count(count) => count as f64,
            Self::Rate(rate) => rate,
        }
    }

    /// Cero observado.
    pub fn is_zero(self) -> bool {
        self.value() == 0.0
    }

    /// Cero de la misma clase.
    pub(super) fn zero(self) -> Self {
        match self {
            Self::Count(_) => Self::Count(0),
            Self::Rate(_) => Self::Rate(0.0),
        }
    }

    /// Suma otra cantidad de la misma clase.
    pub(super) fn add(&mut self, other: Self) {
        *self = match (*self, other) {
            // Conteos de 64 bits por unas pocas pulsaciones caben de sobra.
            (Self::Count(one), Self::Count(other)) => Self::Count(one + other),
            (one, other) => Self::Rate(one.value() + other.value()),
        };
    }

    /// Resta otra que es parte de ella. En las tasas, lo que no llega a un
    /// resto de redondeo es cero.
    pub(super) fn subtract(&mut self, other: Self) {
        *self = match (*self, other) {
            (Self::Count(one), Self::Count(other)) => Self::Count(one.saturating_sub(other)),
            (one, other) => {
                let (one, other) = (one.value(), other.value());
                let left = one - other;
                let noise = one.abs() * 1e-12;
                Self::Rate(if left > noise { left } else { 0.0 })
            }
        };
    }

    /// Repetida unas veces.
    pub(super) fn times(self, times: usize) -> Self {
        match self {
            Self::Count(count) => Self::Count(count * times as u128),
            Self::Rate(rate) => Self::Rate(rate * times as f64),
        }
    }
}

/// Unos sucesos sobre su total. Solo los da el análisis: quien lo presenta no
/// calcula cocientes (`ARCHITECTURE.md`).
///
/// ```compile_fail
/// use zka_core::evaluation::{Amount, Fraction};
/// let _ = Fraction { part: Amount::Count(1), whole: Amount::Count(2) };
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Fraction {
    /// Los sucesos.
    pub part: Amount,
    /// Aquello en lo que se buscan.
    pub whole: Amount,
}

impl Fraction {
    pub(super) fn new(part: Amount, whole: Amount) -> Self {
        Self { part, whole }
    }

    /// El cociente; `None`, indefinido, si el total es cero.
    pub fn ratio(self) -> Option<f64> {
        (!self.whole.is_zero()).then(|| self.part.value() / self.whole.value())
    }
}
