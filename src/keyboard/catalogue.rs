//! Lo que se puede elegir al crear un teclado: formas, tamaños y
//! distribuciones, con su grupo, su nombre en claro y con qué se buscan.

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use super::{Letters, Preset, Size};

/// Una elección.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// Una forma.
    Shape(Preset),
    /// Un tamaño.
    Size(Size),
    /// Una distribución.
    Letters(Letters),
}

/// Dónde se agrupa una elección.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// Formas de máquina de escribir.
    Classic,
    /// Formas partidas.
    Split,
    /// Formas en cuadrícula.
    Grid,
    /// Los tamaños.
    Sizes,
    /// Distribuciones de cada idioma.
    Languages,
    /// Distribuciones alternativas.
    Alternatives,
    /// Distribuciones que escriben con el pulgar.
    Thumbs,
    /// Sin letras.
    Blank,
}

impl Group {
    /// Cómo se llama.
    pub fn title(self) -> Words {
        match self {
            Self::Classic => words("Clásicos", "Classic"),
            Self::Split => words("Partidos", "Split"),
            Self::Grid => words("Cuadrícula", "Grid"),
            Self::Sizes => words("Tamaños", "Sizes"),
            Self::Languages => words("Idiomas", "Languages"),
            Self::Alternatives => words("Alternativas", "Alternatives"),
            Self::Thumbs => words("Con pulgar", "Thumb-operated"),
            Self::Blank => words("Sin letras", "Blank"),
        }
    }
}

/// Algo dicho en los dos idiomas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Words {
    /// En español.
    pub es: &'static str,
    /// En inglés.
    pub en: &'static str,
}

pub(super) const fn words(es: &'static str, en: &'static str) -> Words {
    Words { es, en }
}

/// Una elección del catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// Cuál.
    pub item: Item,
    /// El nombre con que se pide en la consola.
    pub name: &'static str,
    /// Cómo se llama.
    pub title: Words,
    /// Su grupo.
    pub group: Group,
    /// Otras palabras con que se busca, separadas por comas.
    pub aliases: &'static str,
}

impl Entry {
    /// Las formas con que va; una forma, consigo.
    pub fn shapes(&self) -> Vec<Preset> {
        let all = Preset::ALL.into_iter();
        match self.item {
            Item::Shape(shape) => vec![shape],
            Item::Size(size) => all.filter(|s| s.sizes().contains(&size)).collect(),
            Item::Letters(letters) => letters.shapes(),
        }
    }

    /// Cada palabra de lo buscado, ya plegada, está en su nombre, su título,
    /// su grupo o sus otras palabras.
    fn matches(&self, wanted: &[String]) -> bool {
        let Words { es, en } = self.title;
        let group = self.group.title();
        let all = folded(&format!(
            "{}\n{es}\n{en}\n{}\n{}\n{}",
            self.name, group.es, group.en, self.aliases
        ));
        wanted.iter().all(|word| all.contains(word))
    }
}

/// Sin tildes ni mayúsculas.
fn folded(text: &str) -> String {
    let plain = text.nfd().filter(|c| !is_combining_mark(*c));
    plain.flat_map(char::to_lowercase).collect()
}

/// Las palabras de lo buscado. «con» y «sin» van con la que les sigue, que si
/// no «con numérico» hallaría lo que dice «con flechas, sin numérico»; y
/// «con teclado numérico» es «con numérico».
fn terms(text: &str) -> Vec<String> {
    let mut words = text.split_whitespace().peekable();
    let mut terms = Vec::new();
    while let Some(word) = words.next() {
        if word != "con" && word != "sin" {
            terms.push(word.to_owned());
            continue;
        }
        words.next_if_eq(&"teclado");
        match words.next() {
            Some(next) => terms.push(format!("{word} {next}")),
            None => terms.push(word.to_owned()),
        }
    }
    terms
}

/// Todo lo que se puede elegir: formas, tamaños y distribuciones, en su orden.
pub fn catalogue() -> Vec<Entry> {
    let shapes = Preset::ALL.into_iter().map(Preset::entry);
    let sizes = Size::ALL.into_iter().map(Size::entry);
    let letters = Letters::ALL.into_iter().map(Letters::entry);
    shapes.chain(sizes).chain(letters).collect()
}

/// Lo del catálogo que contiene cada palabra de `text`.
pub fn search(text: &str) -> Vec<Entry> {
    let wanted = terms(&folded(text));
    let all = catalogue().into_iter();
    all.filter(|entry| entry.matches(&wanted)).collect()
}

impl Preset {
    /// Lo que de ella dice el catálogo.
    pub fn entry(self) -> Entry {
        use Group::{Classic, Grid, Split};
        let (title, group, aliases) = match self {
            Self::Ansi => (words("ANSI", "ANSI"), Classic, "americano, us"),
            Self::Iso => (words("ISO", "ISO"), Classic, "europeo, european"),
            Self::Abnt2 => (
                words("ABNT2 (Brasil)", "ABNT2 (Brazil)"),
                Classic,
                "brasileño, brazilian",
            ),
            Self::Jis => (
                words("JIS (Japón)", "JIS (Japan)"),
                Classic,
                "japonés, japanese",
            ),
            Self::Corne => (words("Corne", "Corne"), Split, "crkbd, partido, split"),
            Self::Sofle => (words("Sofle", "Sofle"), Split, "partido, split"),
            Self::Ferris => (words("Ferris", "Ferris"), Split, "sweep, partido, split"),
            Self::Ergodox => (words("ErgoDox", "ErgoDox"), Split, "partido, split"),
            Self::Ortho4x12 => (
                words("Cuadrícula 4 × 12", "4 × 12 grid"),
                Grid,
                "4x12, ortolineal, ortholinear, planck",
            ),
        };
        Entry {
            item: Item::Shape(self),
            name: self.name(),
            title,
            group,
            aliases,
        }
    }
}

impl Size {
    /// Lo que de él dice el catálogo.
    pub fn entry(self) -> Entry {
        let (title, aliases) = match self {
            Self::S60 => (words("60 %", "60%"), "compacto, compact, sin numérico"),
            Self::S65 => (words("65 %", "65%"), "con flechas, arrows, sin numérico"),
            Self::S75 => (
                words("75 %", "75%"),
                "con flechas, con funciones, sin numérico",
            ),
            Self::Tkl => (
                words("TKL (80 %)", "TKL (80%)"),
                "tenkeyless, con flechas, con funciones, sin numérico, no numpad, 87, 88",
            ),
            Self::Full => (
                words("Completo (100 %)", "Full size (100%)"),
                "con numérico, teclado numérico, con flechas, con funciones, numpad, 104, 105",
            ),
        };
        Entry {
            item: Item::Size(self),
            name: self.name(),
            title,
            group: Group::Sizes,
            aliases,
        }
    }
}
