//! Cómo quiere ver la ventana quien la usa: `preferencias.json`, en la carpeta
//! del programa. «Olvidar lo último usado» no lo toca.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::files::{read, write_atomic};

/// La letra de la ventana.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Font {
    /// Noto Sans, que va dentro del programa.
    #[default]
    Noto,
    /// Segoe UI, la de Windows.
    Segoe,
}

#[derive(Default, Serialize, Deserialize)]
struct Preferences {
    letra: Font,
}

fn file(home: &Path) -> std::path::PathBuf {
    home.join("preferencias.json")
}

/// Si el archivo falta, está roto o trae otra cosa, vale Noto.
pub(crate) fn font(home: &Path) -> Font {
    let bytes = read(&file(home), 1 << 16).unwrap_or_default();
    let found: Preferences = serde_json::from_slice(&bytes).unwrap_or_default();
    found.letra
}

/// Si no se puede escribir, no pasa nada más que no recordarlo.
pub(crate) fn set_font(home: &Path, letra: Font) {
    let _ = serde_json::to_vec(&Preferences { letra })
        .map_err(std::io::Error::from)
        .and_then(|bytes| {
            fs::create_dir_all(home)?;
            write_atomic(&file(home), &bytes, true)
        });
}
