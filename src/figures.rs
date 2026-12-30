//! Las cifras de un `f64` que valen: con ellas se ordenan y se escriben las
//! tasas de las mezclas, cuyo error relativo es menor que 1e-14.

/// Las 14 cifras significativas de un `f64`, como entero, y el exponente de la
/// primera.
pub(crate) fn figures(value: f64) -> (u64, i32) {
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
