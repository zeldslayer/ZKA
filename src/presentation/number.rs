//! Porcentajes: redondeo al más cercano con empate al par, sobre la fracción
//! exacta si hay conteos y sobre las 14 cifras significativas del `f64` en las
//! mezclas, cuyo error relativo es menor que 1e-14.

/// Las 14 cifras significativas de un `f64`, como entero, y el exponente de la
/// primera.
fn figures(value: f64) -> (u64, i32) {
    let text = format!("{value:.13e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let digits = mantissa.bytes().filter(u8::is_ascii_digit);
    let digits = digits.fold(0, |all, digit| all * 10 + u64::from(digit - b'0'));
    (digits, exponent.parse().unwrap_or(0))
}

/// El valor con que se ordena una tasa de mezcla: sus 14 cifras.
pub fn significant(value: f64) -> f64 {
    let (digits, exponent) = figures(value);
    format!("{digits}e{}", exponent - 13)
        .parse()
        .unwrap_or(value)
}

/// Las cifras de `value × 10^places` redondeado, con empate al par sobre sus 14
/// cifras significativas.
fn scaled_float(value: f64, places: usize) -> String {
    let (digits, exponent) = figures(value);
    let shift = i64::from(exponent) - 13 + places as i64;
    if shift >= 0 {
        return format!("{digits}{}", "0".repeat(shift as usize));
    }
    // Más allá de 15 cifras sobrantes no queda ni medio.
    let unit = 10u128.pow((-shift).min(15) as u32);
    let (kept, rest) = (u128::from(digits) / unit, u128::from(digits) % unit);
    let up = 2 * rest > unit || (2 * rest == unit && kept % 2 == 1);
    (kept + u128::from(up)).to_string()
}

/// Una fracción sin redondear.
#[derive(Debug, Clone, Copy)]
pub enum Value {
    /// Cociente de enteros, con denominador positivo.
    Exact(u128, u128),
    /// La proporción de una mezcla, que no tiene conteos.
    Float(f64),
}

impl Value {
    /// El cociente como `f64`, sin redondear a los decimales que se escriben.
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
    /// Cuántos decimales se escriben.
    pub decimals: usize,
    /// Lo que separa los decimales.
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
            Value::Float(value) => (value == 0.0, scaled_float(value, self.decimals + 2)),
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
