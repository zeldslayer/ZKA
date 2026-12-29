//! «Nuevo teclado…»: lo que se puede elegir, lo que no combina y por qué, y el
//! teclado que saldría. Qué hay y qué combina lo dicen `catalogue` y `Recipe`.

use serde::{Deserialize, Serialize};
use zka_core::keyboard::{
    catalogue, Entry, Fingering, Item, Letters, Level, Preset, Recipe, Size, Slot,
};

use crate::view::{key_view, KeyView};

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
    /// El dibujo.
    pub preview: Preview,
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
        group: entry.group.title().es,
        chosen,
        refusal: None,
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

fn preview(recipe: &Recipe) -> Preview {
    // Lo elegido siempre combina: `recipe` y `choose` no dan otra cosa.
    let (keyboard, _) = recipe.build().expect("lo elegido combina");
    let slot = Slot {
        layer: None,
        level: Level::Plain,
    };
    let keys = keyboard.keys().iter();
    Preview {
        name: keyboard.name().to_owned(),
        bounds: keyboard.bounds(1.0),
        keys: keys.map(|key| key_view(&keyboard, key, slot)).collect(),
    }
}

/// Lo que se enseña partiendo de `from`, o del ISO si no hay de dónde, y tras
/// elegir `pick`.
pub fn chooser(from: Option<&Choice>, _pick: Option<&Pick>, _search: &str) -> Chooser {
    let current = from
        .and_then(recipe)
        .unwrap_or_else(|| Recipe::of(Preset::Iso));
    let entries = catalogue();
    let options: Vec<OptionView> = entries.iter().map(|e| option(e, &current)).collect();
    Chooser {
        choice: named(&current),
        line: line(&current),
        shapes: tab(&options, PickKind::Shape),
        sizes: tab(&options, PickKind::Size),
        letters: tab(&options, PickKind::Letters),
        preview: preview(&current),
    }
}
