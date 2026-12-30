//! Lo que la ventana dibuja: ya escrito y medido, sin nada que calcular.

use serde::{Deserialize, Serialize};
use zka_core::effort::Profile;
use zka_core::evaluation::{key_effort, Analysis, Fraction};
use zka_core::keyboard::{Finger, Function, Key, Keyboard, Legend, Level, Slot};
use zka_core::presentation::foreign::visible;
use zka_core::presentation::number::Value;
use zka_core::presentation::{finger_name, profile_name};

use crate::words::{level_name, WRITER};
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

/// Los diez dedos, de izquierda a derecha, para elegir uno.
pub fn fingers() -> Vec<FingerView> {
    Finger::ALL.into_iter().map(finger_view).collect()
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
    /// La pulsan los dos pulgares.
    pub shared_thumb: bool,
    /// Los dedos que reposan en ella.
    pub rests: Vec<&'static str>,
    /// Lleva algo que está también en otro sitio.
    pub repeated: Option<KeyRepeat>,
    /// Sus pulsaciones; `None` si no hay cifras.
    pub load: Option<KeyLoad>,
    /// Lo que cuesta pulsarla; `None` sin dedo o si su dedo no tiene reposo.
    /// Aquí `ratio` y `heat` van de la tecla que menos a la que más.
    pub effort: Option<KeyLoad>,
}

/// La parte de las pulsaciones que hace una tecla.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KeyLoad {
    /// Su porcentaje, escrito.
    pub text: String,
    /// Frente a la tecla que más, de 0 a 1.
    pub ratio: f64,
    /// Su raíz, que es el paso de la escala de color.
    pub heat: f64,
}

/// La carga de cada tecla, en su orden, y los porcentajes de la leyenda.
pub(crate) struct Loads {
    pub keys: Vec<Option<KeyLoad>>,
    pub scale: Vec<String>,
    /// Lo que suma lo que se ve, escrito, y si es cero; `None` si se mira todo.
    pub visible: Option<(String, bool)>,
}

/// Los pasos de la escala de color.
const STEPS: usize = 8;

/// Qué pulsaciones se miran.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadScope {
    /// Todas.
    #[default]
    All,
    /// Solo las de la capa y el nivel a la vista.
    Visible,
}

/// La frase de lo que se ve: su sitio y lo que suma, o que no hay nada.
pub(crate) fn visible_note(slot: Slot, (share, none): &(String, bool)) -> String {
    let layer = slot.layer.unwrap_or("base");
    let place = format!("Solo {layer}, {}", level_name(slot.level));
    match none {
        true => format!("{place}: ninguna pulsación"),
        false => format!("{place}: {share} de las pulsaciones"),
    }
}

/// Con `only`, la parte de lo que cuenta en ese sitio; sin él, la de todo. El
/// denominador es siempre el mismo: todas las pulsaciones.
pub(crate) fn loads(keyboard: &Keyboard, analysis: Option<&Analysis>, only: Option<Slot>) -> Loads {
    let shares: Vec<Option<Fraction>> = keyboard
        .keys()
        .iter()
        .map(|key| {
            let found = analysis?;
            match only {
                Some(slot) => found.key_share_in(&key.id, slot),
                None => found.key_share(&key.id),
            }
        })
        .collect();
    let visible = only.and_then(|_| {
        let mut shares = shares.iter().flatten();
        let first = *shares.next()?;
        let sum = shares.fold(first, |mut sum, share| {
            sum.part = sum.part.plus(share.part);
            sum
        });
        Some(sum)
    });
    let share = |fraction: &Fraction| fraction.ratio().unwrap_or(0.0);
    let most = shares
        .iter()
        .flatten()
        .copied()
        .max_by(|one, other| share(one).total_cmp(&share(other)))
        .filter(|most| share(most) > 0.0);
    // El paso es la raíz de la parte entre la mayor: el `i` es (i/8)² de ella.
    let scale = most.map_or_else(Vec::new, |most| {
        (0..=STEPS)
            .map(|step| {
                let square = step * step;
                let mut of = most;
                of.part = most.part.times(square);
                of.whole = most.whole.times(STEPS * STEPS);
                WRITER.percent(Some(of))
            })
            .collect()
    });
    let keys = shares
        .iter()
        .map(|found| {
            let found = (*found)?;
            let ratio = most.map_or(0.0, |most| share(&found) / share(&most));
            Some(KeyLoad {
                text: WRITER.percent(Some(found)),
                ratio,
                heat: ratio.sqrt(),
            })
        })
        .collect();
    let none = visible.is_some_and(|sum| sum.part.is_zero());
    let visible = visible.map(|sum| (WRITER.percent(Some(sum)), none));
    Loads {
        keys,
        scale,
        visible,
    }
}

/// El esfuerzo de cada tecla, en su orden, y lo que se dice de él.
pub(crate) struct Efforts {
    pub keys: Vec<Option<KeyLoad>>,
    pub scale: Vec<String>,
    pub title: String,
    /// Que alguna tecla va sin cifra, y por qué.
    pub missing: Option<String>,
}

/// No depende del texto ni de la capa.
pub(crate) fn efforts(keyboard: &Keyboard, profile: &Profile) -> Efforts {
    let found: Vec<Option<f64>> = keyboard
        .keys()
        .iter()
        .map(|key| key_effort(keyboard, profile, &key.id))
        .collect();
    let least = found.iter().flatten().copied().reduce(f64::min);
    // El color se reparte entre las que escriben: si no, Ctrl o Enter se
    // llevan toda la escala y las letras no se distinguen.
    let writes = |key: &Key| {
        let slot = |level| Slot { layer: None, level };
        let legends = Level::ALL.map(|level| keyboard.effective(&key.id, slot(level)));
        legends
            .iter()
            .flatten()
            .any(|legend| matches!(legend, Legend::Text(_)))
    };
    let typed = keyboard.keys().iter().zip(&found);
    let typed = typed.filter_map(|(key, value)| value.filter(|_| writes(key)));
    let top = found.iter().flatten().copied().reduce(f64::max);
    let most = typed.reduce(f64::max).or(top);
    let written = |value: f64| WRITER.format.percent(Value::Float(value / 100.0));
    let ends = least.zip(most);
    let scale = ends.map_or_else(Vec::new, |(least, most)| {
        (0..=STEPS)
            .map(|step| {
                let value = written(least + (most - least) * step as f64 / STEPS as f64);
                match step == STEPS && top > Some(most) {
                    true => format!("{value} o más"),
                    false => value,
                }
            })
            .collect()
    });
    let missing = found
        .iter()
        .any(Option::is_none)
        .then(|| "Sin cifra, las teclas sin dedo o cuyo dedo no tiene reposo.".to_owned());
    let keys = found
        .into_iter()
        .map(|value| {
            let (value, (least, most)) = value.zip(ends)?;
            let heat = if most > least {
                ((value - least) / (most - least)).min(1.0)
            } else {
                0.0
            };
            Some(KeyLoad {
                text: written(value),
                ratio: heat,
                heat,
            })
        })
        .collect();
    let title = format!(
        "Esfuerzo de pulsar cada tecla con el perfil «{}», de lo menor a lo mayor de las que escriben",
        profile_name(WRITER, profile)
    );
    Efforts {
        keys,
        scale,
        title,
        missing,
    }
}

/// El teclado como se dibuja en una capa y un nivel.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct View {
    /// El nombre del teclado.
    pub name: String,
    /// El archivo en que se guarda, si tiene.
    pub path: Option<String>,
    /// Tiene teclado numérico.
    pub has_numpad: bool,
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
    /// La carga de las teclas es la del teclado de ahora.
    pub load_current: bool,
    /// Los porcentajes de los nueve pasos de la escala de carga, del 0 al
    /// máximo; vacía si no hay cifras.
    pub scale: Vec<String>,
    /// Con solo lo que se ve, la frase que dice qué es y cuánto suma.
    pub visible_note: Option<String>,
    /// El esfuerzo de los nueve pasos de su escala, del menor al mayor; vacía
    /// si ninguna tecla tiene cifra.
    pub effort_scale: Vec<String>,
    /// Qué dice la escala del esfuerzo, con su perfil.
    pub effort_title: String,
    /// Que alguna tecla va sin esfuerzo, y por qué.
    pub effort_missing: Option<String>,
    /// La carpeta del programa no se puede escribir.
    pub warning: Option<String>,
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
        shared_thumb: key.shared_thumb && keyboard.finger(&key.id).is_some_and(Finger::is_thumb),
        rests: keyboard
            .resting(&key.id)
            .into_iter()
            .map(Finger::code)
            .collect(),
        repeated: None,
        load: None,
        effort: None,
    }
}

/// De dónde sale lo de un nivel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LevelOrigin {
    /// Puesto.
    Explicit,
    /// La mayúscula de su letra, sin ponerla.
    Implicit,
    /// Anulado: ni la mayúscula.
    Silenced,
    /// Nada.
    Empty,
}

/// Un nivel de la tecla elegida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LevelDetail {
    /// `plain`, `shift`, `altgr` o `shift-altgr`.
    pub level: &'static str,
    /// Lo que se lee; vacío si nada.
    pub label: String,
    /// De qué clase es.
    pub kind: LegendKind,
    /// De dónde sale.
    pub origin: LevelOrigin,
    /// Lo escrito tal cual, para editarlo.
    pub value: Option<String>,
}

/// Todo lo de una tecla en una capa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyDetail {
    /// Su id.
    pub id: String,
    /// El dedo que la pulsa.
    pub finger: Option<FingerView>,
    /// La comparten los dos pulgares.
    pub shared_thumb: bool,
    /// Los dedos que reposan en ella.
    pub rests: Vec<&'static str>,
    /// Los cuatro niveles.
    pub levels: Vec<LevelDetail>,
    /// Las frases de lo que lleva y está también en otro sitio.
    pub repeated: Vec<String>,
}

fn level_detail(keyboard: &Keyboard, id: &str, slot: Slot) -> LevelDetail {
    let found = keyboard.effective(id, slot);
    let origin = match &found {
        Some(_) if keyboard.explicit(id, slot).is_some() => LevelOrigin::Explicit,
        Some(_) => LevelOrigin::Implicit,
        None if keyboard.is_silenced(id, slot) => LevelOrigin::Silenced,
        None => LevelOrigin::Empty,
    };
    let value = found.as_ref().map(|legend| match legend {
        Legend::Text(text) | Legend::Label(text) => text.clone(),
        Legend::Dead(mark) => mark.to_string(),
        Legend::Function(function) => function.name().to_owned(),
    });
    let (label, kind) = found
        .as_ref()
        .map_or((String::new(), LegendKind::Empty), face);
    LevelDetail {
        level: slot.level.name(),
        label,
        kind,
        origin,
        value,
    }
}

pub(crate) fn key_detail(
    keyboard: &Keyboard,
    key: &Key,
    layer: Option<&str>,
    repeats: &[Repeat],
) -> KeyDetail {
    let id = &key.id;
    let held = |repeat: &&Repeat| repeat.places.iter().any(|place| place.key == *id);
    KeyDetail {
        id: id.clone(),
        finger: keyboard.finger(id).map(finger_view),
        shared_thumb: key.shared_thumb,
        rests: keyboard.resting(id).into_iter().map(Finger::code).collect(),
        levels: Level::ALL
            .into_iter()
            .map(|level| level_detail(keyboard, id, Slot { layer, level }))
            .collect(),
        repeated: repeats
            .iter()
            .filter(held)
            .map(|repeat| repeat.sentence.clone())
            .collect(),
    }
}
