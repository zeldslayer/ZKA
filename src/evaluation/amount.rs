//! Cantidades: conteos exactos o tasas por grafema.

/// Un número de sucesos: exacto con conteos, entero o con una mitad, o por
/// grafema del texto con una mezcla.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Amount {
    /// Un conteo.
    Count(u128),
    /// Un conteo que no es entero: esas mitades, siempre un número impar. Sale
    /// de repartir un texto entre los dos pulgares.
    Halves(u128),
    /// Sucesos por grafema.
    Rate(f64),
}

impl Amount {
    /// El conteo, si es exacto.
    pub fn count(self) -> Option<u128> {
        match self {
            Self::Count(count) => Some(count),
            Self::Halves(_) | Self::Rate(_) => None,
        }
    }

    /// El doble del conteo, que siempre es entero; `None` en una tasa.
    pub fn doubled(self) -> Option<u128> {
        match self {
            // Conteos de 64 bits por unas pocas pulsaciones caben de sobra.
            Self::Count(count) => Some(2 * count),
            Self::Halves(halves) => Some(halves),
            Self::Rate(_) => None,
        }
    }

    /// El conteo de esas mitades, escrito de una sola manera.
    fn of_halves(halves: u128) -> Self {
        match halves % 2 {
            0 => Self::Count(halves / 2),
            _ => Self::Halves(halves),
        }
    }

    /// La media de dos cantidades de la misma clase. Solo se hace con dos
    /// conteos enteros, los de un análisis sin repartir.
    pub(super) fn mean(self, other: Self) -> Self {
        match (self, other) {
            (Self::Count(one), Self::Count(other)) => Self::of_halves(one + other),
            (one, other) => Self::Rate((one.value() + other.value()) / 2.0),
        }
    }

    /// El valor, para mostrarlo.
    pub fn value(self) -> f64 {
        match self {
            Self::Count(count) => count as f64,
            Self::Halves(halves) => halves as f64 / 2.0,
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
            Self::Count(_) | Self::Halves(_) => Self::Count(0),
            Self::Rate(_) => Self::Rate(0.0),
        }
    }

    /// La suma con otra cantidad de la misma clase.
    pub fn plus(self, other: Self) -> Self {
        match (self, other) {
            (Self::Count(one), Self::Count(other)) => Self::Count(one + other),
            (one, other) => match (one.doubled(), other.doubled()) {
                (Some(one), Some(other)) => Self::of_halves(one + other),
                _ => Self::Rate(one.value() + other.value()),
            },
        }
    }

    /// Suma otra cantidad de la misma clase.
    pub(super) fn add(&mut self, other: Self) {
        *self = self.plus(other);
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
    pub fn times(self, times: usize) -> Self {
        match self {
            Self::Count(count) => Self::Count(count * times as u128),
            Self::Halves(halves) => Self::of_halves(halves * times as u128),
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
