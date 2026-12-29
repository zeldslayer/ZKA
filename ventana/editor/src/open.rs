//! De dónde sale un teclado: de fábrica, un archivo de ZKA o uno de KLE.

use std::path::{Path, PathBuf};

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use zka_core::keyboard::{
    kle, Fingering, Keyboard, KeyboardError, Legend, Letters, Preset, ReadError, Recipe, Size,
    MAX_BYTES,
};
use zka_core::presentation::{foreign::visible, keyboard_error, read_error};

use crate::files::{read, shown};
use crate::words::LANG;
use crate::{Notice, Problem};

/// Un teclado de fábrica que se puede abrir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct PresetChoice {
    /// El nombre con que se pide en [`Origin::Preset`].
    pub preset: &'static str,
    /// El que se lee.
    pub name: &'static str,
}

/// Los de fábrica, en su orden.
pub fn presets() -> Vec<PresetChoice> {
    Preset::ALL
        .into_iter()
        .map(|preset| PresetChoice {
            preset: preset.name(),
            name: match preset {
                Preset::Ansi => "ANSI",
                Preset::Iso => "ISO",
                Preset::Abnt2 => "ABNT2",
                Preset::Jis => "JIS",
                Preset::Corne => "Corne",
                Preset::Sofle => "Sofle",
                Preset::Ferris => "Ferris",
                Preset::Ergodox => "ErgoDox",
                Preset::Ortho4x12 => "Cuadrícula 4 × 12",
            },
        })
        .collect()
}

/// De dónde sale un teclado.
#[derive(Debug, Clone, PartialEq)]
pub enum Origin {
    /// Uno de fábrica.
    Preset {
        /// Cuál.
        preset: Preset,
        /// En qué tamaño.
        size: Size,
        /// Con qué letras.
        letters: Letters,
        /// Con qué dedos.
        fingering: Fingering,
    },
    /// Un teclado de ZKA o un archivo de KLE.
    File(PathBuf),
}

/// `{"preset":{"preset":"iso","size":"tkl","letters":"spanish",
/// "fingering":"traditional"}}` o `{"file":"…"}`. Sin tamaño, 60; sin letras ni
/// dedos, los de la forma y la tradicional.
impl<'de> Deserialize<'de> for Origin {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case", deny_unknown_fields)]
        enum Written {
            Preset {
                preset: String,
                size: Option<String>,
                letters: Option<String>,
                fingering: Option<String>,
            },
            File(PathBuf),
        }
        let unknown = |what| D::Error::custom(format!("{what} desconocido"));
        Ok(match Written::deserialize(from)? {
            Written::File(path) => Self::File(path),
            Written::Preset {
                preset,
                size,
                letters,
                fingering,
            } => {
                let size = match size {
                    Some(name) => Size::from_name(&name).ok_or_else(|| unknown("tamaño"))?,
                    None => Size::default(),
                };
                let preset = Preset::from_name(&preset).ok_or_else(|| unknown("teclado"))?;
                let letters = match letters {
                    Some(name) => Letters::from_name(&name).ok_or_else(|| unknown("juego"))?,
                    None => preset.letters(),
                };
                let fingering = match fingering.as_deref() {
                    None | Some("traditional") => Fingering::Traditional,
                    Some("symmetric") => Fingering::Symmetric,
                    Some(_) => return Err(unknown("dedeo")),
                };
                Self::Preset {
                    preset,
                    size,
                    letters,
                    fingering,
                }
            }
        })
    }
}

/// El archivo en que se guarda el teclado y lo que tenía al leerlo o
/// escribirlo.
#[derive(Debug, Clone)]
pub(crate) struct Saved {
    pub path: PathBuf,
    pub disk: Vec<u8>,
}

/// Lo que se abre.
pub(crate) struct Opened {
    pub keyboard: Keyboard,
    pub file: Option<Saved>,
    /// El KLE del que se importó, que no se pisa.
    pub source: Option<PathBuf>,
    pub notices: Vec<Notice>,
}

pub(crate) fn open(origin: Origin) -> Result<Opened, Problem> {
    match origin {
        Origin::Preset {
            preset,
            size,
            letters,
            fingering,
        } => built(Recipe {
            shape: preset,
            size,
            letters,
            fingering,
        }),
        Origin::File(path) => file(path),
    }
}

fn built(recipe: Recipe) -> Result<Opened, Problem> {
    let (keyboard, unplaced) = recipe.build().map_err(|error| match error {
        KeyboardError::NoSymmetric => {
            Problem::refused("la digitación simétrica es solo de los teclados ansi, iso y jis")
        }
        error => Problem::refused(keyboard_error(&error, LANG)),
    })?;
    let notices = unplaced_said(&unplaced).into_iter().collect();
    Ok(Opened {
        keyboard,
        file: None,
        source: None,
        notices,
    })
}

/// La frase de lo que un teclado de fábrica no lleva en ningún sitio.
pub(crate) fn unplaced_said(unplaced: &[Legend]) -> Option<Notice> {
    let listed: Vec<String> = unplaced.iter().map(unplaced_words).collect();
    (!listed.is_empty()).then(|| {
        let listed = listed.join(", ");
        format!("este teclado no tiene sitio para: {listed}")
    })
}

fn unplaced_words(legend: &Legend) -> String {
    match legend {
        Legend::Text(text) => visible(text),
        Legend::Dead(mark) => format!("{mark} (tecla muerta)"),
        Legend::Label(label) => visible(label),
        Legend::Function(function) => visible(function.name()),
    }
}

fn failed(path: &Path, what: impl std::fmt::Display) -> Problem {
    Problem::refused(format!("{}: {what}", shown(path)))
}

fn file(path: PathBuf) -> Result<Opened, Problem> {
    let bytes = read(&path, MAX_BYTES).map_err(|error| failed(&path, error))?;
    let mut notices = Vec::new();
    let (keyboard, file, source) = match Keyboard::read_json(&bytes) {
        Ok((keyboard, version)) => {
            if version == 1 {
                notices.push(
                    "el archivo es de la versión 1; al guardarlo pasará a la 2 y un ZKA \
                     anterior no lo abrirá"
                        .to_owned(),
                );
            }
            let idle = keyboard.idle_function_labels();
            if !idle.is_empty() {
                notices.push(idle_words(&idle));
            }
            let saved = Saved {
                path: path.clone(),
                disk: bytes,
            };
            (keyboard, Some(saved), None)
        }
        Err(error) => {
            // Lo que no dice ser de ZKA se lee como KLE.
            let ours = bytes.windows(12).any(|w| w == b"ZKA-KEYBOARD");
            let imported = match error {
                ReadError::Kle => kle::import(&bytes, None),
                _ if !ours => kle::import(&bytes, None).map_err(|_| error),
                _ => Err(error),
            };
            let imported = imported.map_err(|error| failed(&path, read_error(&error, LANG)))?;
            notices = imported_words(&imported);
            (imported.keyboard, None, Some(path.clone()))
        }
    };
    Ok(Opened {
        keyboard,
        file,
        source,
        notices,
    })
}

/// Los rótulos que nombran una función sin hacerla.
pub(crate) fn idle_words(keys: &[&str]) -> String {
    format!(
        "hay rótulos Shift, Enter, AltGr o Caps que no hacen nada y ninguna tecla con esa \
         función; para analizarlo, ponlos como función en: {}",
        keys.join(" ")
    )
}

fn imported_words(imported: &kle::Imported) -> Vec<Notice> {
    let mut notices = Vec::new();
    for (what, count) in [
        ("adornos que no son teclas", imported.decals),
        ("teclas fantasma que no se traen", imported.ghosts),
        ("leyendas no conservadas", imported.lost),
    ] {
        if count > 0 {
            notices.push(format!("{what}: {count}"));
        }
    }
    if imported.renamed {
        notices.push(
            "el nombre del archivo de KLE se ha ajustado (sin controles y 200 caracteres \
             como mucho)"
                .to_owned(),
        );
    }
    let mut missing =
        "importado de KLE: faltan los dedos y los reposos; asigna el dedo de cada tecla".to_owned();
    if imported.digits_repeat() {
        missing
            .push_str("; hay cifras repetidas y KLE no dice qué teclas son del numérico (id NUM…)");
    }
    notices.push(missing);
    notices
}
