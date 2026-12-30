//! Cómo se escriben las cifras de un análisis.

use super::number::{self, Format, Value};
use super::Lang;
use crate::evaluation::{Amount, Fraction, Length};

/// Cómo se escriben las cifras.
#[derive(Debug, Clone, Copy)]
pub struct Writer {
    /// El idioma de las palabras.
    pub lang: Lang,
    /// Los decimales y el separador.
    pub format: Format,
}

impl Writer {
    /// La palabra del idioma elegido.
    pub fn pick<T>(self, es: T, en: T) -> T {
        self.lang.pick(es, en)
    }

    /// Lo que se dice cuando falta algo para calcular una cifra.
    pub fn unavailable(self) -> String {
        self.pick("no disponible", "not available").to_owned()
    }

    fn undefined(self) -> String {
        self.pick("indefinido", "undefined").to_owned()
    }

    /// La parte entre `hundred` veces el total, escrita como porcentaje y sin
    /// el signo.
    fn quotient(self, found: Option<Fraction>, hundred: u128) -> String {
        let Some(found) = found else {
            return self.unavailable();
        };
        let value = match (found.part, found.whole) {
            _ if found.whole.is_zero() => return self.undefined(),
            (Amount::Count(part), Amount::Count(whole)) => Value::Exact(part, whole * hundred),
            (part, whole) => Value::Float(part.value() / (whole.value() * hundred as f64)),
        };
        self.format.percent(value)
    }

    /// La parte del total como porcentaje, con su signo.
    pub fn percent(self, found: Option<Fraction>) -> String {
        let defined = found.is_some_and(|found| !found.whole.is_zero());
        let mut text = self.quotient(found, 1);
        // Lo que no llega al total no se escribe como el total.
        let short = found.is_some_and(|found| match (found.part, found.whole) {
            (Amount::Count(part), Amount::Count(whole)) => part < whole,
            (part, whole) => number::significant(part.value() / whole.value()) < 1.0,
        });
        if defined && short && text == self.format.percent(Value::Exact(1, 1)) {
            // La mayor cantidad por debajo de 100 que se puede escribir.
            let nines = "9".repeat(self.format.decimals);
            text = match self.format.decimals {
                0 => ">99".to_owned(),
                _ => format!(">99{}{nines}", self.format.separator),
            };
        }
        if defined {
            text.push_str(self.pick(" %", "%"));
        }
        text
    }

    /// La parte entre el total, sin multiplicar. Con
    /// [`Analysis::per_thousand`](crate::evaluation::Analysis::per_thousand) es
    /// el «por mil».
    pub fn plain_quotient(self, found: Option<Fraction>) -> String {
        self.quotient(found, 100)
    }

    /// Un conteo; una mezcla no los tiene.
    pub fn amount(self, amount: Option<Amount>) -> String {
        match amount {
            None => self.unavailable(),
            Some(Amount::Count(count)) => count.to_string(),
            Some(Amount::Rate(_)) => "—".to_owned(),
        }
    }

    /// Las `u` por cada uno.
    pub fn length(self, found: Option<Length>) -> String {
        let Some(found) = found else {
            return self.unavailable();
        };
        match found.mean() {
            // `percent` multiplica por cien.
            Some(u) => self.format.percent(Value::Float(u / 100.0)),
            None => self.undefined(),
        }
    }

    /// `12 de 14` y su porcentaje.
    pub(super) fn covered(self, found: Option<Fraction>) -> [String; 2] {
        let of = self.pick("de", "of");
        let counted = match found.map(|found| (found.part, found.whole)) {
            None => self.unavailable(),
            Some((Amount::Count(produced), Amount::Count(required))) => {
                format!("{produced} {of} {required}")
            }
            Some(_) => "—".to_owned(),
        };
        [counted, self.percent(found)]
    }
}
