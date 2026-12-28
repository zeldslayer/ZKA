//! Porcentajes: redondeo al más cercano con empate al par, sobre la fracción
//! exacta si hay conteos y sobre el `f64` en las mezclas.

/// Una fracción sin redondear.
#[derive(Debug, Clone, Copy)]
pub enum Value {
    /// Cociente de enteros, con denominador positivo.
    Exact(u128, u128),
    #[allow(dead_code)]
    Float(f64),
}

impl Value {
    pub fn approximate(self) -> f64 {
        match self {
            Self::Exact(numerator, denominator) => numerator as f64 / denominator as f64,
            Self::Float(value) => value,
        }
    }
}

/// Cómo se escriben los porcentajes.
#[derive(Debug, Clone, Copy)]
pub struct Format {
    pub decimals: usize,
    pub separator: char,
}

impl Format {
    /// La fracción como porcentaje. El cero es `0`; un positivo que se
    /// redondea a cero, `<` seguido de la menor cantidad que se escribe.
    pub fn percent(self, value: Value) -> String {
        let (zero, mut digits) = match value {
            Value::Exact(numerator, denominator) => (
                numerator == 0,
                scaled(numerator, denominator, self.decimals + 2),
            ),
            Value::Float(value) => {
                let text = format!("{:.*}", self.decimals, value * 100.0);
                (value == 0.0, text.replace('.', ""))
            }
        };
        if zero {
            return "0".to_owned();
        }
        let below = digits.bytes().all(|digit| digit == b'0');
        if below {
            digits = "1".to_owned();
        }
        // Al menos una cifra entera, y solo una si es cero.
        let digits = digits.trim_start_matches('0');
        let mut text = format!("{digits:0>width$}", width = self.decimals + 1);
        if self.decimals > 0 {
            text.insert(text.len() - self.decimals, self.separator);
        }
        if below {
            text.insert(0, '<');
        }
        text
    }
}

/// Las cifras de `numerator / denominator × 10^places` redondeado. Cifra a
/// cifra, sin productos que puedan desbordar.
fn scaled(numerator: u128, denominator: u128, places: usize) -> String {
    let mut digits = (numerator / denominator).to_string().into_bytes();
    let mut rest = numerator % denominator;
    for _ in 0..places {
        // `rest * 10` dividido entre el denominador, sumando diez veces.
        let (mut digit, mut next) = (b'0', 0);
        for _ in 0..10 {
            if next >= denominator - rest {
                next -= denominator - rest;
                digit += 1;
            } else {
                next += rest;
            }
        }
        digits.push(digit);
        rest = next;
    }
    let odd = digits.last().is_some_and(|digit| digit % 2 == 1);
    if rest > denominator - rest || (rest == denominator - rest && odd) {
        increment(&mut digits);
    }
    digits.into_iter().map(char::from).collect()
}

fn increment(digits: &mut Vec<u8>) {
    for digit in digits.iter_mut().rev() {
        if *digit < b'9' {
            *digit += 1;
            return;
        }
        *digit = b'0';
    }
    digits.insert(0, b'1');
}

#[cfg(test)]
mod tests {
    //! Proporciones que ningún texto de prueba alcanza.
    use super::*;

    fn format(decimals: usize) -> Format {
        Format {
            decimals,
            separator: ',',
        }
    }

    #[test]
    fn a_positive_value_below_the_last_decimal_is_marked() {
        // 1 de 20.000.000.000 es un 0,000000005 %: empate, y el par es cero.
        for value in [Value::Exact(1, 20_000_000_000), Value::Float(1e-11)] {
            assert_eq!(format(8).percent(value), "<0,00000001");
        }
        assert_eq!(
            format(8).percent(Value::Exact(3, 20_000_000_000)),
            "0,00000002"
        );
        assert_eq!(format(8).percent(Value::Exact(0, 7)), "0");
        assert_eq!(format(8).percent(Value::Float(0.0)), "0");
    }

    #[test]
    fn the_largest_numbers_do_not_overflow() {
        let largest = u128::MAX;
        assert_eq!(
            format(8).percent(Value::Exact(largest, largest)),
            "100,00000000"
        );
        assert_eq!(format(0).percent(Value::Exact(largest / 2, largest)), "50");
        assert_eq!(
            format(2).percent(Value::Exact(largest - 1, largest)),
            "100,00"
        );
    }
}
