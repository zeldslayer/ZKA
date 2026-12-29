//! Los grafemas puestos en más de un sitio (Q127). La mayúscula implícita va
//! con su letra y no cuenta.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use serde::Serialize;
use zka_core::keyboard::{Keyboard, Legend, Letters, Level, Preset, Recipe, Size, Slot};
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
    /// Tiene más sitios que en el teclado de fábrica que más se parece.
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

/// Las teclas y su sitio: lo que hace de dos teclados la misma forma y tamaño.
/// El dedo y quién la comparte, no.
type Shape = Vec<(String, [f64; 5], Option<[f64; 4]>)>;

fn shape(keyboard: &Keyboard) -> Shape {
    let keys = keyboard.keys().iter();
    keys.map(|k| (k.id.clone(), [k.x, k.y, k.w, k.h, k.angle], k.extra))
        .collect()
}

/// Lo puesto en cada sitio: tecla, capa y nivel.
type Sites<'a> = BTreeMap<(&'a str, Option<&'a str>, &'static str), &'a Legend>;

fn sites(keyboard: &Keyboard) -> Sites<'_> {
    let layers: Vec<Option<&str>> = std::iter::once(None)
        .chain(keyboard.layers().into_iter().map(Some))
        .collect();
    let mut found = Sites::new();
    for key in keyboard.keys() {
        for &layer in &layers {
            for level in Level::ALL {
                if let Some(legend) = keyboard.explicit(&key.id, Slot { layer, level }) {
                    found.insert((key.id.as_str(), layer, level.name()), legend);
                }
            }
        }
    }
    found
}

/// En cuántos sitios difieren dos teclados de la misma forma.
fn distance(one: &Sites, other: &Sites) -> usize {
    let shared = one.keys().filter(|site| other.contains_key(*site));
    let shared = shared.count();
    let same = one
        .iter()
        .filter(|(site, legend)| other.get(*site) == Some(legend));
    one.len() + other.len() - shared - same.count()
}

/// Las distribuciones de fábrica de una forma y un tamaño.
type Factories = Arc<Vec<Keyboard>>;

/// Las de la forma y el tamaño de un teclado; ninguna si no es de fábrica. Se
/// construyen una vez: al editar solo se comparan.
fn factories(keyboard: &Keyboard) -> Factories {
    static SHAPES: OnceLock<Vec<(Shape, Preset, Size)>> = OnceLock::new();
    static BUILT: Mutex<BTreeMap<(&str, &str), Factories>> = Mutex::new(BTreeMap::new());
    let built = |recipe: Recipe| recipe.build().ok().map(|(built, _)| built);
    let shapes = SHAPES.get_or_init(|| {
        let sizes = |of: Preset| of.sizes().iter().map(move |size| (of, *size));
        let all = Preset::ALL.into_iter().flat_map(sizes);
        all.filter_map(|(of, size)| {
            let recipe = Recipe {
                size,
                ..Recipe::of(of)
            };
            Some((shape(&built(recipe)?), of, size))
        })
        .collect()
    });
    let wanted = shape(keyboard);
    let Some(&(_, of, size)) = shapes.iter().find(|(found, ..)| *found == wanted) else {
        return Factories::default();
    };
    // Lo guardado está entero aunque otro hilo haya caído con el cerrojo.
    let mut cache = BUILT.lock().unwrap_or_else(PoisonError::into_inner);
    let entry = cache.entry((of.name(), size.name())).or_insert_with(|| {
        let recipes = Letters::ALL.into_iter().map(|letters| Recipe {
            size,
            letters,
            ..Recipe::of(of)
        });
        Arc::new(recipes.filter_map(built).collect())
    });
    Arc::clone(entry)
}

/// Los repetidos de un teclado, los nuevos primero. `used` da la tecla que usan
/// las rutas de un grafema.
pub(crate) fn repeats(keyboard: &Keyboard, used: impl Fn(&str) -> Option<String>) -> Vec<Repeat> {
    // Se compara con la distribución de fábrica que más se parece a lo que hay.
    // Sin forma de fábrica conocida, todo repetido es nuevo.
    let factories = factories(keyboard);
    let held = sites(keyboard);
    let closest = factories
        .iter()
        .min_by_key(|factory| distance(&held, &sites(factory)));
    let before = closest.map(places).unwrap_or_default();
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
