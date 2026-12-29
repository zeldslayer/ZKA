//! Los separadores con que Windows escribe listas y decimales, y con cuáles se
//! escribe el CSV.

use serde::{Deserialize, Serialize};

/// Lo que dice el sistema: separador de listas y signo decimal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Separators {
    /// `sList`.
    pub list: String,
    /// `sDecimal`.
    pub decimal: String,
}

impl Separators {
    /// Con esos dos.
    pub fn new(list: &str, decimal: &str) -> Self {
        Self {
            list: list.to_owned(),
            decimal: decimal.to_owned(),
        }
    }
}

/// Con qué se escribe un CSV.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CsvLayout {
    /// Entre campos.
    pub delimiter: char,
    /// En las cifras.
    pub decimal: char,
    /// Los del sistema no se podían combinar.
    pub replaced: bool,
}

/// `zka` escribe `;` o `,` entre campos y `.` o `,` en las cifras. Lo demás, y
/// la coma para las dos cosas, se cambia por `;` y el decimal del sistema, o la
/// coma si tampoco vale.
pub fn csv_layout(system: &Separators) -> CsvLayout {
    let decimal = match system.decimal.as_str() {
        "." => Some('.'),
        "," => Some(','),
        _ => None,
    };
    let delimiter = match (system.list.as_str(), decimal) {
        (";", Some(_)) => Some(';'),
        (",", Some('.')) => Some(','),
        _ => None,
    };
    CsvLayout {
        delimiter: delimiter.unwrap_or(';'),
        decimal: decimal.unwrap_or(','),
        replaced: delimiter.is_none(),
    }
}

/// Los de la configuración regional de quien usa la ventana.
#[cfg(windows)]
pub fn system_separators() -> Separators {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Control Panel\\International");
    let read = |name: &str, otherwise: &str| {
        let found = key.as_ref().ok();
        let found = found.and_then(|key| key.get_value::<String, _>(name).ok());
        found.unwrap_or_else(|| otherwise.to_owned())
    };
    Separators {
        list: read("sList", ";"),
        decimal: read("sDecimal", ","),
    }
}

/// Fuera de Windows, `;` y coma.
#[cfg(not(windows))]
pub fn system_separators() -> Separators {
    Separators::new(";", ",")
}
