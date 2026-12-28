//! Lo que la ventana dibuja: ya escrito y medido, sin nada que calcular.

use serde::Serialize;
use zka_core::keyboard::{Finger, Function, Key, Keyboard, Legend, Level, Slot};
use zka_core::presentation::finger_name;
use zka_core::presentation::foreign::visible;

use crate::words::WRITER;
use crate::{KeyRepeat, Repeat};

/// Qué es lo que se rotula en una tecla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LegendKind {
    /// Escribe ese grafema.
    Text,
    /// Un rótulo que no escribe nada.
    Label,
    /// Una tecla muerta.
    Dead,
    /// Una función.
    Function,
    /// Nada.
    Empty,
}

/// Un dedo, con su nombre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FingerView {
    /// `LP`, `LR`…
    pub code: &'static str,
    /// Su nombre, con el código.
    pub name: String,
}

pub(crate) fn finger_view(finger: Finger) -> FingerView {
    FingerView {
        code: finger.code(),
        name: finger_name(WRITER, finger),
    }
}

/// Una tecla como se dibuja. `x` e `y` son su centro, en teclas; gira `angle`
/// grados sobre él.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KeyView {
    /// Su id.
    pub id: String,
    /// Centro.
    pub x: f64,
    /// Centro, hacia abajo.
    pub y: f64,
    /// Ancho.
    pub w: f64,
    /// Alto.
    pub h: f64,
    /// Giro en el sentido del reloj, en grados.
    pub angle: f64,
    /// Segundo rectángulo `[x, y, ancho, alto]`, desde la esquina superior
    /// izquierda del primero.
    pub extra: Option<[f64; 4]>,
    /// Lo que se rotula; vacío si nada.
    pub label: String,
    /// De qué clase es.
    pub kind: LegendKind,
    /// Es la mayúscula implícita de su letra.
    pub implicit: bool,
    /// El dedo que la pulsa.
    pub finger: Option<FingerView>,
    /// Lleva algo que está también en otro sitio.
    pub repeated: Option<KeyRepeat>,
}

/// El teclado como se dibuja en una capa y un nivel.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct View {
    /// El nombre del teclado.
    pub name: String,
    /// El archivo en que se guarda, si tiene.
    pub path: Option<String>,
    /// `[x mínima, y mínima, x máxima, y máxima]`, en teclas.
    pub bounds: [f64; 4],
    /// Las capas, sin la base.
    pub layers: Vec<String>,
    /// La capa que se ve; `None` es la base.
    pub layer: Option<String>,
    /// El nivel que se ve: `plain`, `shift`, `altgr` o `shift-altgr`.
    pub level: &'static str,
    /// Las teclas.
    pub keys: Vec<KeyView>,
    /// Hay cambios sin guardar.
    pub dirty: bool,
    /// Se puede deshacer.
    pub can_undo: bool,
    /// Se puede rehacer.
    pub can_redo: bool,
    /// Los grafemas que están en más de un sitio, los nuevos primero.
    pub repeated: Vec<Repeat>,
}

/// Lo que se lee de un [`Legend`].
pub(crate) fn face(legend: &Legend) -> (String, LegendKind) {
    match legend {
        Legend::Text(text) if text == " " => ("␠".to_owned(), LegendKind::Text),
        Legend::Text(text) => (visible(text), LegendKind::Text),
        Legend::Label(label) => (visible(label), LegendKind::Label),
        Legend::Dead(mark) => (mark.to_string(), LegendKind::Dead),
        Legend::Function(function) => (visible(function.name()), LegendKind::Function),
    }
}

/// Lo que se rotula en una tecla: lo del sitio o, si no hay nada, la función
/// que se mantiene o el rótulo de la tecla, que valen en cualquier nivel.
fn shown(keyboard: &Keyboard, id: &str, slot: Slot) -> (String, LegendKind, bool) {
    if let Some(found) = keyboard.effective(id, slot) {
        let (label, kind) = face(&found);
        return (label, kind, keyboard.explicit(id, slot).is_none());
    }
    let everywhere = match keyboard.legend(id) {
        Some(found @ Legend::Function(function)) if Function::holds(function) => Some(found),
        Some(found @ Legend::Label(_)) if slot.layer.is_none() => Some(found),
        _ => None,
    };
    let (label, kind) = everywhere.map_or((String::new(), LegendKind::Empty), face);
    (label, kind, false)
}

pub(crate) fn key_view(keyboard: &Keyboard, key: &Key, slot: Slot) -> KeyView {
    let (label, kind, implicit) = shown(keyboard, &key.id, slot);
    KeyView {
        id: key.id.clone(),
        x: key.x,
        y: key.y,
        w: key.w,
        h: key.h,
        angle: key.angle,
        extra: key.extra,
        label,
        kind,
        implicit,
        finger: keyboard.finger(&key.id).map(finger_view),
        repeated: None,
    }
}

pub(crate) fn level_name(level: Level) -> &'static str {
    level.name()
}
