//! Los cambios que pide la ventana. Cada uno deja el mismo teclado que la orden
//! de `zka keyboard` que le corresponde, o no cambia nada.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use unicode_normalization::UnicodeNormalization;
use zka_core::keyboard::{Finger, Function, Keyboard, KeyboardError, Legend, Level, Slot};
use zka_core::presentation::{foreign::cited, keyboard_error};

use crate::words::LANG;
use crate::Problem;

/// Un cambio. `layer` es `None` en la base.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    /// Intercambia dos teclas en una capa: los cuatro niveles o solo uno
    /// (`zka keyboard swap`).
    Swap {
        /// Una tecla.
        one: String,
        /// La otra.
        other: String,
        /// La capa a la vista.
        #[serde(default)]
        layer: Option<String>,
        /// Solo ese nivel.
        #[serde(default, deserialize_with = "optional_level")]
        only: Option<Level>,
    },
    /// Pone lo que escribe un nivel (`zka keyboard set`).
    SetText {
        /// La tecla.
        key: String,
        /// La capa.
        #[serde(default)]
        layer: Option<String>,
        /// El nivel.
        #[serde(deserialize_with = "level")]
        level: Level,
        /// Un solo grafema.
        text: String,
    },
    /// Pone una tecla muerta (`--dead`).
    SetDead {
        /// La tecla.
        key: String,
        /// La capa.
        #[serde(default)]
        layer: Option<String>,
        /// El nivel.
        #[serde(deserialize_with = "level")]
        level: Level,
        /// La marca suelta.
        mark: String,
    },
    /// Pone una función (`--function`, `--hold-layer`). Una capa nueva se crea
    /// poniendo en `base`/`plain` la función que la activa.
    SetFunction {
        /// La tecla.
        key: String,
        /// La capa.
        #[serde(default)]
        layer: Option<String>,
        /// El nivel.
        #[serde(deserialize_with = "level")]
        level: Level,
        /// Cuál: `"shift"`, `"altgr"`, `"caps"`, `"enter"` o `{"layer":"…"}`.
        #[serde(deserialize_with = "function")]
        function: Function,
    },
    /// Pone un rótulo (`--label`).
    SetLabel {
        /// La tecla.
        key: String,
        /// La capa.
        #[serde(default)]
        layer: Option<String>,
        /// El nivel.
        #[serde(deserialize_with = "level")]
        level: Level,
        /// El rótulo.
        label: String,
    },
    /// Deja un nivel sin escribir nada (`--clear`).
    Clear {
        /// La tecla.
        key: String,
        /// La capa.
        #[serde(default)]
        layer: Option<String>,
        /// El nivel.
        #[serde(deserialize_with = "level")]
        level: Level,
    },
    /// Da la tecla a un dedo o a ninguno (`zka keyboard finger`).
    SetFinger {
        /// La tecla.
        key: String,
        /// El dedo; `None` la deja sin dedo.
        #[serde(default, deserialize_with = "finger")]
        finger: Option<Finger>,
        /// Es además su reposo (`--rest`).
        #[serde(default)]
        rest: bool,
        /// La comparten los dos pulgares; sin ello, deja de compartirse.
        #[serde(default)]
        shared: bool,
    },
    /// Pone o quita el reposo de un dedo en una tecla que puede pulsar.
    SetRest {
        /// La tecla.
        key: String,
        /// El dedo; en una compartida, cualquiera de los dos pulgares.
        #[serde(deserialize_with = "one_finger")]
        finger: Finger,
        /// Reposa en ella; sin ello, deja de reposar.
        rest: bool,
    },
}

fn level<'de, D: Deserializer<'de>>(from: D) -> Result<Level, D::Error> {
    let name = String::deserialize(from)?;
    Level::from_name(&name).ok_or_else(|| D::Error::custom("nivel desconocido"))
}

pub(crate) fn optional_level<'de, D: Deserializer<'de>>(
    from: D,
) -> Result<Option<Level>, D::Error> {
    let name = Option::<String>::deserialize(from)?;
    let found = |name: String| Level::from_name(&name);
    name.map(|name| found(name).ok_or_else(|| D::Error::custom("nivel desconocido")))
        .transpose()
}

fn function<'de, D: Deserializer<'de>>(from: D) -> Result<Function, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Written {
        Name(String),
        Layer { layer: String },
    }
    match Written::deserialize(from)? {
        Written::Name(name) => {
            Function::from_name(&name).ok_or_else(|| D::Error::custom("función desconocida"))
        }
        Written::Layer { layer } => Ok(Function::Layer(layer)),
    }
}

fn one_finger<'de, D: Deserializer<'de>>(from: D) -> Result<Finger, D::Error> {
    finger(from)?.ok_or_else(|| D::Error::custom("falta el dedo"))
}

fn finger<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Finger>, D::Error> {
    let code = Option::<String>::deserialize(from)?;
    code.map(|code| Finger::from_code(&code).ok_or_else(|| D::Error::custom("dedo desconocido")))
        .transpose()
}

fn refused(error: KeyboardError) -> Problem {
    Problem::refused(keyboard_error(&error, LANG))
}

/// La capa pedida; `base` es la base.
pub(crate) fn layer_of(layer: Option<&str>) -> Option<&str> {
    layer.filter(|name| *name != "base")
}

/// Falla si el teclado no tiene esa capa.
pub(crate) fn existing(keyboard: &Keyboard, layer: Option<&str>) -> Result<(), Problem> {
    match layer.filter(|name| !keyboard.layers().contains(name)) {
        None => Ok(()),
        Some(name) => Err(Problem::refused(format!(
            "no hay ninguna capa: {}",
            cited(name)
        ))),
    }
}

/// Lo escrito, en NFC como en la consola.
fn composed(text: &str) -> String {
    text.nfc().collect()
}

impl Edit {
    /// El teclado cambiado.
    pub(crate) fn applied(&self, keyboard: &Keyboard) -> Result<Keyboard, Problem> {
        let mut changed = keyboard.clone();
        let put = |changed: &mut Keyboard, key: &str, layer: &Option<String>, level, legend| {
            let slot = Slot {
                layer: layer_of(layer.as_deref()),
                level,
            };
            changed.set_slot(key, slot, Some(legend)).map_err(refused)
        };
        match self {
            Self::Swap {
                one,
                other,
                layer,
                only,
            } => {
                let layer = layer_of(layer.as_deref());
                match *only {
                    Some(level) => changed.swap_slot(one, other, Slot { layer, level }),
                    None => changed.swap_layer(one, other, layer),
                }
                .map_err(refused)?;
                existing(keyboard, layer)?;
            }
            Self::SetText {
                key,
                layer,
                level,
                text,
            } => {
                let legend = Legend::Text(composed(text));
                put(&mut changed, key, layer, *level, legend)?;
            }
            Self::SetDead {
                key,
                layer,
                level,
                mark,
            } => {
                let mut marks = composed(mark).chars().collect::<Vec<_>>().into_iter();
                let (Some(mark), None) = (marks.next(), marks.next()) else {
                    return Err(refused(KeyboardError::Dead(key.clone())));
                };
                put(&mut changed, key, layer, *level, Legend::Dead(mark))?;
            }
            Self::SetFunction {
                key,
                layer,
                level,
                function,
            } => {
                let legend = Legend::Function(function.clone());
                put(&mut changed, key, layer, *level, legend)?;
            }
            Self::SetLabel {
                key,
                layer,
                level,
                label,
            } => {
                let legend = Legend::Label(composed(label));
                put(&mut changed, key, layer, *level, legend)?;
            }
            Self::Clear { key, layer, level } => {
                let slot = Slot {
                    layer: layer_of(layer.as_deref()),
                    level: *level,
                };
                changed.clear(key, slot).map_err(refused)?;
            }
            Self::SetFinger {
                key,
                finger,
                rest,
                shared,
            } => {
                if finger.is_none() && (*rest || *shared) {
                    return Err(Problem::refused("sin dedo no hay reposo ni se comparte"));
                }
                if *shared && !finger.is_some_and(Finger::is_thumb) {
                    return Err(Problem::refused(
                        "solo una tecla de un pulgar se puede compartir",
                    ));
                }
                let was_shared = changed
                    .position(key)
                    .is_some_and(|at| changed.keys()[at].shared_thumb);
                changed
                    .give(key, *finger, *rest, *shared)
                    .map_err(refused)?;
                // `give` no deja de compartir la tecla de un pulgar; aquí se pide.
                if !*shared {
                    changed.set_shared_thumb(key, false).map_err(refused)?;
                }
                // Al volver a compartirla queda como estaba: si su pulgar reposa
                // en ella y el otro en ninguna, reposa también.
                if let Some(thumb) = finger.filter(|_| *shared && !was_shared) {
                    let other = if thumb == Finger::Lt {
                        Finger::Rt
                    } else {
                        Finger::Lt
                    };
                    if changed.rest(thumb) == Some(key) && changed.rest(other).is_none() {
                        changed.set_rest(other, Some(key)).map_err(refused)?;
                    }
                }
            }
            Self::SetRest { key, finger, rest } => {
                if *rest {
                    changed.set_rest(*finger, Some(key)).map_err(refused)?;
                } else if changed.rest(*finger) == Some(key) {
                    changed.set_rest(*finger, None).map_err(refused)?;
                }
            }
        }
        Ok(changed)
    }
}
