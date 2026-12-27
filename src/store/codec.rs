//! Entradas de un bloque: tuplas de identificadores y su conteo en LEB128.

use crate::statistics::Key;

/// Patrón, con ceros en las posiciones que la familia no usa, y su conteo.
pub(super) type Counted = (Key, u64);

/// Entradas en orden creciente de tupla, de `length` identificadores cada una.
/// El primero se escribe como diferencia con el de la entrada anterior.
pub(super) fn encode(entries: &[Counted], length: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut previous = 0;
    for (key, count) in entries {
        write(&mut bytes, u64::from(key[0] - previous));
        previous = key[0];
        for id in &key[1..length] {
            write(&mut bytes, u64::from(*id));
        }
        write(&mut bytes, *count);
    }
    bytes
}

fn write(bytes: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        bytes.push(value as u8 | 0x80);
        value >>= 7;
    }
    bytes.push(value as u8);
}

/// Lee un bloque cuyos identificadores son menores que `graphemes`. Solo admite
/// lo que [`encode`] escribe con conteos positivos y tuplas en orden creciente.
pub(super) fn decode(
    mut bytes: &[u8],
    length: usize,
    graphemes: u64,
) -> Result<Vec<Counted>, &'static str> {
    let mut entries: Vec<Counted> = Vec::new();
    while !bytes.is_empty() {
        let previous = entries.last().map(|(key, _)| *key);
        let mut key: Key = [0; 3];
        for (position, id) in key[..length].iter_mut().enumerate() {
            let mut value = read(&mut bytes)?;
            if position == 0 {
                let base = previous.map_or(0, |key| u64::from(key[0]));
                value = value.checked_add(base).ok_or("identificador fuera")?;
            }
            *id = u32::try_from(value)
                .ok()
                .filter(|_| value < graphemes)
                .ok_or("identificador fuera del diccionario")?;
        }
        if previous.is_some_and(|previous| previous >= key) {
            return Err("entradas sin orden creciente");
        }
        let count = read(&mut bytes)?;
        if count == 0 {
            return Err("conteo cero");
        }
        entries.push((key, count));
    }
    Ok(entries)
}

/// Un LEB128 sin signo de longitud mínima.
fn read(bytes: &mut &[u8]) -> Result<u64, &'static str> {
    let mut value = 0;
    for shift in (0..64).step_by(7) {
        let (byte, rest) = bytes.split_first().ok_or("entrada incompleta")?;
        *bytes = rest;
        let digit = u64::from(byte & 0x7f);
        if shift == 63 && digit > 1 {
            break;
        }
        value |= digit << shift;
        if byte & 0x80 == 0 {
            if shift > 0 && digit == 0 {
                return Err("LEB128 no mínimo");
            }
            return Ok(value);
        }
    }
    Err("número de más de 64 bits")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        let digit = |at| u8::from_str_radix(&text[at..at + 2], 16).unwrap();
        (0..text.len()).step_by(2).map(digit).collect()
    }

    /// Tabla de `docs/ENCARGO-U4B.md`: `banana` con a=0, b=1 y n=2.
    fn table() -> [(usize, Vec<Counted>, &'static str); 5] {
        [
            (
                1,
                vec![([0, 0, 0], 3), ([1, 0, 0], 1), ([2, 0, 0], 2)],
                "000301010102",
            ),
            (
                2,
                vec![([0, 2, 0], 2), ([1, 0, 0], 1), ([2, 0, 0], 2)],
                "000202010001010002",
            ),
            (
                3,
                vec![([0, 2, 0], 2), ([1, 0, 2], 1), ([2, 0, 2], 1)],
                "000200020100020101000201",
            ),
            (
                1,
                vec![([300, 0, 0], u64::MAX), ([u32::MAX, 0, 0], 128)],
                "ac02ffffffffffffffffff01d3fdffff0f8001",
            ),
            (2, vec![], ""),
        ]
    }

    #[test]
    fn blocks_are_written_as_in_the_table() {
        for (length, entries, expected) in table() {
            assert_eq!(encode(&entries, length), hex(expected));
        }
    }

    #[test]
    fn blocks_are_read_back() {
        for (length, entries, bytes) in table() {
            assert_eq!(decode(&hex(bytes), length, 1 << 32), Ok(entries));
        }
    }

    #[test]
    fn a_block_that_is_not_canonical_is_rejected() {
        let cases = [
            ("identificador fuera", 1, "0301"),
            ("segundo identificador fuera", 2, "000301"),
            ("tupla repetida", 1, "00010001"),
            ("segundo identificador decreciente", 2, "000201000101"),
            ("conteo cero", 1, "0000"),
            ("LEB128 no minimo", 1, "800001"),
            ("conteo no minimo", 1, "008100"),
            ("mas de 64 bits", 1, "00ffffffffffffffffff02"),
            ("once bytes", 1, "00808080808080808080800100"),
            ("sobra un byte", 1, "000100"),
            ("entrada a medias", 2, "0001"),
            ("numero sin fin", 1, "0080"),
            ("diferencia que desborda", 1, "0101ffffffffffffffffff0101"),
        ];
        for (name, length, bytes) in cases {
            assert!(decode(&hex(bytes), length, 3).is_err(), "{name}");
        }
    }
}
