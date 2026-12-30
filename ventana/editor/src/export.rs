//! Lo que se saca del teclado para otros programas.

use serde::Deserialize;
use zka_core::keyboard::{kle, svg, Keyboard, Level};
use zka_core::presentation::foreign::visible;

use crate::edit::{existing, layer_of, optional_level};
use crate::{Notice, Problem};

/// Qué se exporta.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Export {
    /// Un archivo de KLE con una capa.
    Kle {
        /// `None` es la base.
        #[serde(default)]
        layer: Option<String>,
    },
    /// El dibujo de una capa.
    Svg {
        /// `None` es la base.
        #[serde(default)]
        layer: Option<String>,
        /// Con los dedos.
        #[serde(default)]
        fingers: bool,
    },
    /// El dibujo de una capa por carga, con las cifras al día.
    LoadSvg {
        /// `None` es la base.
        #[serde(default)]
        layer: Option<String>,
        /// Solo lo que cuenta en ese nivel; sin él, todo.
        #[serde(default, deserialize_with = "optional_level")]
        level: Option<Level>,
    },
    /// El dibujo de una capa por esfuerzo.
    EffortSvg {
        /// `None` es la base.
        #[serde(default)]
        layer: Option<String>,
    },
    /// Los bytes de la imagen que la ventana ha hecho con el SVG.
    Png(Vec<u8>),
}

pub(crate) fn drawn(
    keyboard: &Keyboard,
    layer: Option<&str>,
    fingers: bool,
) -> Result<String, Problem> {
    let layer = layer_of(layer);
    existing(keyboard, layer)?;
    Ok(svg::draw_layer(keyboard, fingers, layer))
}

/// Los bytes del archivo y lo que se pierde en él.
pub(crate) fn exported(
    keyboard: &Keyboard,
    export: Export,
) -> Result<(Vec<u8>, Vec<Notice>), Problem> {
    match export {
        Export::Png(bytes) => Ok((bytes, Vec::new())),
        Export::Svg { layer, fingers } => {
            let drawn = drawn(keyboard, layer.as_deref(), fingers)?;
            Ok((drawn.into_bytes(), Vec::new()))
        }
        // La sesión la dibuja: hacen falta sus cifras.
        Export::LoadSvg { .. } => Err(Problem::refused("la imagen por carga necesita las cifras")),
        Export::EffortSvg { .. } => Err(Problem::refused(
            "la imagen por esfuerzo necesita el perfil",
        )),
        Export::Kle { layer } => {
            let layer = layer_of(layer.as_deref());
            existing(keyboard, layer)?;
            let written = kle::export_layer(keyboard, layer);
            Ok((written.into_bytes(), losses(keyboard, layer)))
        }
    }
}

fn losses(keyboard: &Keyboard, layer: Option<&str>) -> Vec<Notice> {
    let mut notices =
        vec!["KLE no guarda los dedos, los reposos ni el pulgar compartido".to_owned()];
    if layer.is_none() && !keyboard.layers().is_empty() {
        let layers = visible(&keyboard.layers().join(" "));
        notices.push(format!("las capas no caben en KLE: {layers}"));
    }
    for (loss, keys) in kle::losses(keyboard, layer) {
        let what = match loss {
            kle::Loss::DeadKeys => "KLE no conserva las teclas muertas, que vuelven como letras",
            kle::Loss::LayerKeys => {
                "KLE no conserva qué tecla activa cada capa; vuelve como rótulo en"
            }
            kle::Loss::SilencedCapitals => "KLE no conserva las mayúsculas anuladas",
            kle::Loss::UnpairedLevels => {
                "KLE no conserva los niveles sin pareja (algo solo y con Shift)"
            }
        };
        notices.push(format!("{what}: {}", keys.join(" ")));
    }
    notices
}
