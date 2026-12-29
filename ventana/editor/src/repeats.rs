//! Los grafemas puestos en más de un sitio (Q127). La mayúscula implícita va
//! con su letra y no cuenta.

use std::collections::BTreeMap;

use serde::Serialize;
use zka_core::keyboard::{Keyboard, Legend, Level, Preset, Recipe, Slot};
use zka_core::presentation::foreign::visible;

/// Un sitio donde está puesto un grafema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    /// La tecla.
    pub key: String,
    /// La capa; `None` es la base.
    pub layer: Option<String>,
    /// El nivel.
    pub level: &'static str,
}

impl Place {
    /// `C01`, `C01 (Shift)`, `D09 (signos, Shift)`.
    fn written(&self) -> String {
        let level = match self.level {
            "shift" => Some("Shift"),
            "altgr" => Some("AltGr"),
            "shift-altgr" => Some("Shift+AltGr"),
            _ => None,
        };
        let more: Vec<&str> = self.layer.as_deref().into_iter().chain(level).collect();
        match more.is_empty() {
            true => self.key.clone(),
            false => format!("{} ({})", self.key, more.join(", ")),
        }
    }
}

/// Un grafema repetido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Repeat {
    /// El grafema como se lee.
    pub grapheme: String,
    /// La frase que lo dice.
    pub sentence: String,
    /// Tiene más sitios que en el teclado de fábrica de la misma forma.
    pub new: bool,
    /// Dónde está, en el orden de las teclas.
    pub places: Vec<Place>,
    /// La tecla que usan las rutas; `None` si no hay análisis que lo diga.
    pub in_use: Option<String>,
}

/// Dónde está puesto cada grafema. El teclado numérico no cuenta.
fn places(keyboard: &Keyboard) -> BTreeMap<&str, Vec<Place>> {
    let mut found: BTreeMap<&str, Vec<Place>> = BTreeMap::new();
    let layers: Vec<Option<&str>> = std::iter::once(None)
        .chain(keyboard.layers().into_iter().map(Some))
        .collect();
    for key in keyboard.keys().iter().filter(|key| !key.is_numpad()) {
        for &layer in &layers {
            for level in Level::ALL {
                let slot = Slot { layer, level };
                if let Some(Legend::Text(text)) = keyboard.explicit(&key.id, slot) {
                    found.entry(text).or_default().push(Place {
                        key: key.id.clone(),
                        layer: layer.map(str::to_owned),
                        level: level.name(),
                    });
                }
            }
        }
    }
    found
}

/// Las teclas distintas de unos sitios.
fn keys(places: &[Place]) -> Vec<&str> {
    let mut keys: Vec<&str> = places.iter().map(|place| place.key.as_str()).collect();
    keys.dedup();
    keys
}

fn sentence(grapheme: &str, places: &[Place], in_use: Option<&str>) -> String {
    let keys = keys(places);
    if let [only] = keys[..] {
        return format!("«{grapheme}» está {} veces en {only}.", places.len());
    }
    let mut written: Vec<String> = places.iter().map(Place::written).collect();
    let last = written.pop().unwrap_or_default();
    let mut sentence = format!(
        "«{grapheme}» está en {} teclas: {} y {last}.",
        keys.len(),
        written.join(", ")
    );
    if let Some(key) = in_use {
        sentence.push_str(&format!(" Se cuenta la de {key}."));
    }
    sentence
}

/// El teclado de fábrica de la misma forma y tamaño, con sus letras por
/// defecto. La forma son las teclas y su sitio; el dedo y quién la comparte, no.
fn factory(keyboard: &Keyboard) -> Option<Keyboard> {
    let shape = |keyboard: &Keyboard| {
        keyboard
            .keys()
            .iter()
            .map(|k| (k.id.clone(), [k.x, k.y, k.w, k.h, k.angle], k.extra))
            .collect::<Vec<_>>()
    };
    let wanted = shape(keyboard);
    let sizes = |shape: Preset| shape.sizes().iter().map(move |size| (shape, *size));
    Preset::ALL
        .into_iter()
        .flat_map(sizes)
        .find_map(|(shape_of, size)| {
            let recipe = Recipe {
                size,
                ..Recipe::of(shape_of)
            };
            let (built, _) = recipe.build().ok()?;
            (shape(&built) == wanted).then_some(built)
        })
}

/// Los repetidos de un teclado, los nuevos primero. `used` da la tecla que usan
/// las rutas de un grafema.
pub(crate) fn repeats(keyboard: &Keyboard, used: impl Fn(&str) -> Option<String>) -> Vec<Repeat> {
    // Sin forma de fábrica conocida, todo repetido es nuevo.
    let factory = factory(keyboard);
    let before = factory.as_ref().map(places).unwrap_or_default();
    let mut found: Vec<Repeat> = places(keyboard)
        .into_iter()
        .filter(|(_, places)| places.len() > 1)
        .map(|(text, places)| {
            let had = before.get(text).map_or(0, Vec::len);
            let grapheme = match text {
                " " => "␠".to_owned(),
                text => visible(text),
            };
            let in_use = used(text).filter(|used| places.iter().any(|place| place.key == *used));
            Repeat {
                sentence: sentence(&grapheme, &places, in_use.as_deref()),
                new: places.len() > had.max(1),
                grapheme,
                places,
                in_use,
            }
        })
        .collect();
    found.sort_by_key(|repeat| !repeat.new);
    found
}

/// Lo que se marca en una tecla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct KeyRepeat {
    /// En cuántos sitios está el grafema que se marca.
    pub places: usize,
    /// Si la tecla es la que usan las rutas; `None` si no se sabe.
    pub in_use: Option<bool>,
    /// Lo ha creado quien edita.
    pub new: bool,
}

/// La marca de una tecla: la de su primer grafema repetido, que si hay alguno
/// nuevo es nuevo.
pub(crate) fn marked(repeats: &[Repeat], id: &str) -> Option<KeyRepeat> {
    let mut held = repeats
        .iter()
        .filter(|repeat| repeat.places.iter().any(|place| place.key == id));
    let found = held.next()?;
    Some(KeyRepeat {
        places: found.places.len(),
        in_use: found.in_use.as_ref().map(|used| used == id),
        new: found.new,
    })
}
