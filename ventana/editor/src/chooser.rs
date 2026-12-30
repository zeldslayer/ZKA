//! «Nuevo teclado…»: lo que se puede elegir, lo que no combina y por qué, y el
//! teclado que saldría. Qué hay y qué combina lo dicen `catalogue` y `Recipe`.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use zka_core::keyboard::{
    catalogue, search, Entry, Fingering, Geometry, Item, Keyboard, Legend, Letters, Level, Preset,
    Recipe, Refusal, Size, Slot,
};
use zka_core::presentation::refusal_words;

use crate::open::unplaced_said;
use crate::view::{key_view, KeyView};
use crate::words::LANG;

/// Lo elegido, por los nombres con que se pide en la consola.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    /// La forma.
    pub shape: String,
    /// El tamaño.
    pub size: String,
    /// La distribución.
    pub letters: String,
}

/// De qué es una opción.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PickKind {
    /// Una forma.
    Shape,
    /// Un tamaño.
    Size,
    /// Una distribución.
    Letters,
}

/// La opción que se acaba de elegir.
#[derive(Debug, Clone, Deserialize)]
pub struct Pick {
    /// De qué.
    pub kind: PickKind,
    /// Cuál.
    pub name: String,
}

/// Una opción como se ofrece.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OptionView {
    /// De qué.
    pub kind: PickKind,
    /// Su nombre en la consola.
    pub name: &'static str,
    /// Cómo se llama.
    pub title: &'static str,
    /// El nombre en la consola, si dice algo que el título no.
    pub hint: Option<&'static str>,
    /// El título de su grupo.
    pub group: &'static str,
    /// Es la elegida.
    pub chosen: bool,
    /// Por qué no se puede elegir con lo demás, si no se puede.
    pub refusal: Option<String>,
}

/// Las opciones de un grupo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OptionGroup {
    /// Su título.
    pub title: &'static str,
    /// Sus opciones.
    pub options: Vec<OptionView>,
}

/// El teclado que saldría.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Preview {
    /// Su nombre.
    pub name: String,
    /// `[x mínima, y mínima, x máxima, y máxima]`, en teclas.
    pub bounds: [f64; 4],
    /// Las teclas, en la base y sin Shift.
    pub keys: Vec<KeyView>,
}

/// Todo lo que enseña el diálogo.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Chooser {
    /// Lo elegido.
    pub choice: Choice,
    /// Lo elegido, en una línea.
    pub line: String,
    /// La pestaña «Forma».
    pub shapes: Vec<OptionGroup>,
    /// La pestaña «Tamaño».
    pub sizes: Vec<OptionGroup>,
    /// La pestaña «Distribución».
    pub letters: Vec<OptionGroup>,
    /// Lo que contiene lo buscado; `None` si no se busca nada.
    pub found: Option<Vec<OptionView>>,
    /// La frase de lo que queda sin sitio, si algo queda.
    pub unplaced: Option<String>,
    /// El dibujo.
    pub preview: Preview,
    /// Qué ha tenido que cambiar al elegir, o por qué no se ha elegido.
    pub changed: Option<String>,
}

/// La receta de unos nombres; `None` si alguno no existe o no combinan.
pub(crate) fn recipe(choice: &Choice) -> Option<Recipe> {
    let recipe = Recipe {
        shape: Preset::from_name(&choice.shape)?,
        size: Size::from_name(&choice.size)?,
        letters: Letters::from_name(&choice.letters)?,
        fingering: Fingering::Traditional,
    };
    recipe.refusal().is_none().then_some(recipe)
}

fn named(recipe: &Recipe) -> Choice {
    Choice {
        shape: recipe.shape.name().to_owned(),
        size: recipe.size.name().to_owned(),
        letters: recipe.letters.name().to_owned(),
    }
}

/// La forma, sin mirar qué teclas comparten los pulgares.
fn form(keyboard: &Keyboard) -> Geometry {
    let mut geometry = keyboard.geometry().clone();
    for key in &mut geometry.keys {
        key.shared_thumb = false;
    }
    geometry
}

/// Lo que hace un sitio de una tecla.
type Filled = ((Option<String>, Level), Legend);

fn filled(keyboard: &Keyboard, id: &str) -> Vec<Filled> {
    let slots = keyboard.slots(id).into_iter();
    slots
        .map(|(slot, legend)| ((slot.layer.map(str::to_owned), slot.level), legend))
        .collect()
}

/// Un teclado del catálogo, ya construido.
struct Made {
    recipe: Recipe,
    form: Geometry,
    /// Por tecla, en el orden de la forma.
    keys: Vec<Vec<Filled>>,
}

/// Todos los que combinan, con las distribuciones en el orden del catálogo. Se
/// construyen una vez.
fn made() -> &'static [Made] {
    static MADE: OnceLock<Vec<Made>> = OnceLock::new();
    MADE.get_or_init(|| {
        let entries = catalogue();
        let letters = entries.iter().filter_map(|entry| match entry.item {
            Item::Letters(letters) => Some(letters),
            _ => None,
        });
        let letters: Vec<Letters> = letters.collect();
        let shapes = Preset::ALL.into_iter();
        let sized = shapes.flat_map(|shape| shape.sizes().iter().map(move |size| (shape, *size)));
        sized
            .flat_map(|(shape, size)| {
                letters.iter().map(move |letters| Recipe {
                    size,
                    letters: *letters,
                    ..Recipe::of(shape)
                })
            })
            .filter_map(|recipe| {
                let (keyboard, _) = recipe.build().ok()?;
                let keys = keyboard.keys().iter();
                Some(Made {
                    recipe,
                    form: form(&keyboard),
                    keys: keys.map(|key| filled(&keyboard, &key.id)).collect(),
                })
            })
            .collect()
    })
}

/// En cuántos sitios llevan cosas distintas. Uno vacío en los dos es un sitio
/// que comparten: menos distintos es compartir más.
fn differing(mine: &[Vec<Filled>], theirs: &[Vec<Filled>]) -> usize {
    let keys = mine.iter().zip(theirs);
    keys.map(|(mine, theirs)| {
        let changed = mine.iter().filter(|slot| !theirs.contains(slot)).count();
        let added = theirs
            .iter()
            .filter(|(slot, _)| mine.iter().all(|(own, _)| own != slot));
        changed + added.count()
    })
    .sum()
}

/// Lo elegido para un teclado: la forma y el tamaño que tienen su geometría y,
/// de sus distribuciones, la que más sitios comparte con él; si empatan, la
/// primera del catálogo. `None` si ninguna forma coincide.
pub(crate) fn of_keyboard(keyboard: &Keyboard) -> Option<Choice> {
    let wanted = form(keyboard);
    let keys = keyboard.keys().iter();
    let mine: Vec<Vec<Filled>> = keys.map(|key| filled(keyboard, &key.id)).collect();
    let same = made().iter().filter(|made| made.form == wanted);
    // `min_by_key` se queda con la primera de las que empatan.
    let found = same.min_by_key(|made| differing(&mine, &made.keys))?;
    Some(named(&found.recipe))
}

/// `60 %`, `TKL`, `100 %`.
fn short(size: Size) -> String {
    match size {
        Size::Tkl => "TKL".to_owned(),
        size => format!("{} %", size.name()),
    }
}

fn line(recipe: &Recipe) -> String {
    let shape = recipe.shape.entry().title.es.to_owned();
    // Una forma de un solo tamaño no dice cuál.
    let size = (recipe.shape.sizes().len() > 1).then(|| short(recipe.size));
    let letters = recipe.letters.entry().title.es.to_owned();
    let said: Vec<String> = [Some(shape), size, Some(letters)]
        .into_iter()
        .flatten()
        .collect();
    said.join(" · ")
}

/// Cómo se llama el teclado creado: como la línea, sin el 60 % ni la
/// distribución si es la de su forma.
pub(crate) fn name(recipe: &Recipe) -> String {
    let shape = recipe.shape.entry().title.es.to_owned();
    let size = (recipe.size != Size::S60).then(|| short(recipe.size));
    let letters = (recipe.letters != recipe.shape.letters())
        .then(|| recipe.letters.entry().title.es.to_owned());
    let said: Vec<String> = [Some(shape), size, letters].into_iter().flatten().collect();
    said.join(" · ")
}

/// Por qué no combina, con los nombres que se leen en la ventana.
fn why(refusal: &Refusal) -> String {
    let title = |shape: Preset| shape.entry().title.es;
    match *refusal {
        Refusal::Size { shape, size } => {
            let sizes: Vec<String> = shape.sizes().iter().copied().map(short).collect();
            format!(
                "{} no tiene el tamaño {}; tiene: {}.",
                title(shape),
                short(size),
                sizes.join(", ")
            )
        }
        Refusal::Letters { shape, letters } => {
            let fits: Vec<&str> = letters.shapes().into_iter().map(title).collect();
            format!(
                "{} no va en {}; va en: {}.",
                letters.entry().title.es,
                title(shape),
                fits.join(", ")
            )
        }
        // La ventana no ofrece la digitación simétrica.
        Refusal::Symmetric { .. } => refusal_words(refusal, LANG),
    }
}

/// Elige `item`; con lo que ha tenido que cambiar o, si no se puede, por qué.
fn chosen(current: Recipe, item: Item) -> (Recipe, Option<String>) {
    let (next, refused) = current.choose(item);
    let said = refused.iter().map(|refusal| {
        let now = match refusal {
            _ if next == current => None,
            Refusal::Size { .. } => Some(short(next.size)),
            Refusal::Letters { .. } => Some(next.letters.entry().title.es.to_owned()),
            Refusal::Symmetric { .. } => None,
        };
        match now {
            Some(now) => format!("{} Se pone {now}.", why(refusal)),
            None => why(refusal),
        }
    });
    let said: Vec<String> = said.collect();
    (next, (!said.is_empty()).then(|| said.join(" ")))
}

/// El nombre no dice nada más que el título: `ANSI` y `ansi`, `60 %` y `60`.
fn said_by(title: &str, name: &str) -> bool {
    let bare = |text: &str| {
        let kept = text.chars().filter(|c| !c.is_whitespace() && *c != '%');
        kept.flat_map(char::to_lowercase).collect::<String>()
    };
    bare(title) == bare(name)
}

fn option(entry: &Entry, current: &Recipe) -> OptionView {
    let (kind, chosen) = match entry.item {
        Item::Shape(shape) => (PickKind::Shape, shape == current.shape),
        Item::Size(size) => (PickKind::Size, size == current.size),
        Item::Letters(letters) => (PickKind::Letters, letters == current.letters),
    };
    OptionView {
        kind,
        name: entry.name,
        title: entry.title.es,
        hint: (!said_by(entry.title.es, entry.name)).then_some(entry.name),
        group: entry.group.title().es,
        chosen,
        // Una forma se puede elegir siempre: cambia lo que no combine.
        refusal: match entry.item {
            Item::Shape(_) => None,
            item => current.with(item).refusal().as_ref().map(why),
        },
    }
}

/// Las opciones de una pestaña, en sus grupos y en el orden del catálogo.
fn tab(options: &[OptionView], kind: PickKind) -> Vec<OptionGroup> {
    let mut groups: Vec<OptionGroup> = Vec::new();
    for option in options.iter().filter(|option| option.kind == kind) {
        match groups.iter_mut().find(|group| group.title == option.group) {
            Some(group) => group.options.push(option.clone()),
            None => groups.push(OptionGroup {
                title: option.group,
                options: vec![option.clone()],
            }),
        }
    }
    groups
}

/// El dibujo de lo que saldría y lo que se queda sin sitio.
fn preview(recipe: &Recipe) -> (Preview, Option<String>) {
    // Lo elegido siempre combina: `recipe` y `choose` no dan otra cosa.
    let (keyboard, unplaced) = recipe.build().expect("lo elegido combina");
    let slot = Slot {
        layer: None,
        level: Level::Plain,
    };
    let keys = keyboard.keys().iter();
    let preview = Preview {
        name: keyboard.name().to_owned(),
        bounds: keyboard.bounds(1.0),
        keys: keys.map(|key| key_view(&keyboard, key, slot)).collect(),
    };
    (preview, unplaced_said(&unplaced))
}

/// Lo que se enseña partiendo de `from`, o del ISO si no hay de dónde, y tras
/// elegir `pick`.
pub fn chooser(from: Option<&Choice>, pick: Option<&Pick>, written: &str) -> Chooser {
    let current = from
        .and_then(recipe)
        .unwrap_or_else(|| Recipe::of(Preset::Iso));
    let entries = catalogue();
    let picked = pick.and_then(|pick| {
        let named = |entry: &&Entry| {
            let kind = option(entry, &current).kind;
            kind == pick.kind && entry.name == pick.name
        };
        entries.iter().find(named)
    });
    let (current, changed) = match picked {
        Some(entry) => chosen(current, entry.item),
        None => (current, None),
    };
    let options: Vec<OptionView> = entries.iter().map(|e| option(e, &current)).collect();
    let (preview, unplaced) = preview(&current);
    Chooser {
        choice: named(&current),
        line: line(&current),
        shapes: tab(&options, PickKind::Shape),
        sizes: tab(&options, PickKind::Size),
        letters: tab(&options, PickKind::Letters),
        found: (!written.trim().is_empty()).then(|| {
            let found = search(written);
            found.iter().map(|entry| option(entry, &current)).collect()
        }),
        unplaced,
        preview,
        changed,
    }
}
