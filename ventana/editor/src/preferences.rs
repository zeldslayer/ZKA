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
#[serde(default)]
struct Preferences {
    letra: Font,
    /// El perfil de esfuerzo: el id de uno de fábrica o el nombre de uno propio.
    #[serde(skip_serializing_if = "Option::is_none")]
    esfuerzo: Option<String>,
}

fn file(home: &Path) -> std::path::PathBuf {
    home.join("preferencias.json")
}

/// Lo que hay guardado; si el archivo falta, está roto o trae otra cosa, nada.
fn kept(home: &Path) -> Preferences {
    let bytes = read(&file(home), 1 << 16).unwrap_or_default();
    // Algunos editores guardan con marca de orden de bytes.
    let json = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    serde_json::from_slice(json).unwrap_or_default()
}

fn keep(home: &Path, preferences: &Preferences) -> std::io::Result<()> {
    let bytes = serde_json::to_vec(preferences)?;
    fs::create_dir_all(home)?;
    write_atomic(&file(home), &bytes, true)
}

/// Si el archivo falta, está roto o trae otra cosa, vale Noto.
pub(crate) fn font(home: &Path) -> Font {
    kept(home).letra
}

/// Si no se puede escribir, devuelve lo que hay que decir: con qué letra
/// saldrá la próxima vez.
pub(crate) fn set_font(home: &Path, letra: Font) -> Option<String> {
    let saved = keep(
        home,
        &Preferences {
            letra,
            ..kept(home)
        },
    );
    saved.err().map(|_| {
        let next = match font(home) {
            Font::Noto => "Noto Sans",
            Font::Segoe => "Segoe UI",
        };
        format!("No se ha podido guardar la letra elegida: al volver a abrir saldrá {next}.")
    })
}

/// El perfil de esfuerzo recordado.
pub(crate) fn effort(home: &Path) -> Option<String> {
    kept(home).esfuerzo
}

/// Recuerda el perfil de esfuerzo; si no se puede, devuelve lo que hay que
/// decir.
pub(crate) fn set_effort(home: &Path, name: &str) -> Option<String> {
    let saved = keep(
        home,
        &Preferences {
            esfuerzo: Some(name.to_owned()),
            ..kept(home)
        },
    );
    saved.err().map(|_| {
        "No se ha podido guardar el perfil de esfuerzo elegido: al volver a abrir saldrá el de \
         antes."
            .to_owned()
    })
}
