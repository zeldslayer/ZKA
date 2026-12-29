//! Las distribuciones: qué escribe cada tecla en cada una.

use std::collections::HashMap;

use super::catalogue::words;
use super::{Entry, Group, Item, Legend, Level, Preset, DEAD_KEYS};

/// Con qué letras empieza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Letters {
    /// QWERTY de España.
    Spanish,
    /// QWERTY de Latinoamérica.
    Latam,
    /// QWERTY de Estados Unidos.
    Us,
    /// QWERTY de Estados Unidos, internacional.
    UsIntl,
    /// QWERTY del Reino Unido.
    Uk,
    /// AZERTY francesa.
    French,
    /// QWERTZ alemana.
    German,
    /// QWERTY italiana.
    Italian,
    /// QWERTY de Portugal.
    Portuguese,
    /// ABNT2 de Brasil.
    Brazilian,
    /// Japonesa.
    Japanese,
    /// Dvorak.
    Dvorak,
    /// Dvorak en español.
    DvorakEs,
    /// Dvorak latinoamericana.
    DvorakLatam,
    /// Colemak multilingüe.
    Colemak,
    /// Colemak en español.
    ColemakEs,
    /// Colemak latinoamericana.
    ColemakLatam,
    /// Norman.
    Norman,
    /// Norman en español.
    NormanEs,
    /// Norman latinoamericana.
    NormanLatam,
    /// Minimak de 4 teclas.
    Minimak4,
    /// Minimak de 4 teclas en español.
    Minimak4Es,
    /// Minimak de 4 teclas latinoamericana.
    Minimak4Latam,
    /// Minimak de 8 teclas.
    Minimak8,
    /// Minimak de 8 teclas en español.
    Minimak8Es,
    /// Minimak de 8 teclas latinoamericana.
    Minimak8Latam,
    /// Minimak de 12 teclas.
    Minimak12,
    /// Minimak de 12 teclas en español.
    Minimak12Es,
    /// Minimak de 12 teclas latinoamericana.
    Minimak12Latam,
    /// QWPR.
    Qwpr,
    /// QWPR en español.
    QwprEs,
    /// QWPR latinoamericana.
    QwprLatam,
    /// Maltron.
    Maltron,
    /// Maltron con la ñ y los signos de España.
    MaltronEs,
    /// Ninguna, tampoco rótulos.
    None,
}

/// Las letras de abajo de las derivadas, sobre D01–D10, C01–C10 y B01–B10.
const NORMAN: &str = "qwdfkjurl;asetgyniohzxcvbpm,./";
const COLEMAK: &str = "qwfpgjluy;arstdhneiozxcvbkm,./";
const MINIMAK_4: &str = "qwdrkyuiopastfghjel;zxcvbnm,./";
const MINIMAK_8: &str = "qwdrkyuilpastfghneo;zxcvbjm,./";
const MINIMAK_12: &str = "qwdfkyuil;astrghneopzxcvbjm,./";
const QWPR: &str = "qwprfyukl;asdtghnioezxcvbjm,./";

/// De dónde salen las letras.
#[derive(Debug, Clone, Copy)]
pub(super) enum Source {
    /// Los juegos escritos en `preset.rs`.
    Spanish,
    Us,
    Japanese,
    /// Una tabla de `letters/`, hecha por `scripts/distribuciones.py`.
    Table(&'static str),
    /// Las letras de otra, cambiadas de sitio.
    Derived(Letters, &'static str),
    /// Las letras de otra en el orden de Maltron, con la `e` en el pulgar.
    Maltron(Letters),
    Nothing,
}

impl Letters {
    /// Todas, en su orden.
    pub const ALL: [Self; 35] = [
        Self::Spanish,
        Self::Latam,
        Self::Us,
        Self::UsIntl,
        Self::Uk,
        Self::French,
        Self::German,
        Self::Italian,
        Self::Portuguese,
        Self::Brazilian,
        Self::Japanese,
        Self::Dvorak,
        Self::DvorakEs,
        Self::DvorakLatam,
        Self::Colemak,
        Self::ColemakEs,
        Self::ColemakLatam,
        Self::Norman,
        Self::NormanEs,
        Self::NormanLatam,
        Self::Minimak4,
        Self::Minimak4Es,
        Self::Minimak4Latam,
        Self::Minimak8,
        Self::Minimak8Es,
        Self::Minimak8Latam,
        Self::Minimak12,
        Self::Minimak12Es,
        Self::Minimak12Latam,
        Self::Qwpr,
        Self::QwprEs,
        Self::QwprLatam,
        Self::Maltron,
        Self::MaltronEs,
        Self::None,
    ];

    /// El nombre con que se pide.
    pub fn name(self) -> &'static str {
        const NAMES: [&str; 35] = [
            "spanish",
            "latam",
            "us",
            "us-intl",
            "uk",
            "french",
            "german",
            "italian",
            "portuguese",
            "brazilian",
            "japanese",
            "dvorak",
            "dvorak-es",
            "dvorak-latam",
            "colemak",
            "colemak-es",
            "colemak-latam",
            "norman",
            "norman-es",
            "norman-latam",
            "minimak-4",
            "minimak-4-es",
            "minimak-4-latam",
            "minimak-8",
            "minimak-8-es",
            "minimak-8-latam",
            "minimak-12",
            "minimak-12-es",
            "minimak-12-latam",
            "qwpr",
            "qwpr-es",
            "qwpr-latam",
            "maltron",
            "maltron-es",
            "none",
        ];
        NAMES[self as usize]
    }

    /// La de ese nombre.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|letters| letters.name() == name)
    }

    pub(super) fn source(self) -> Source {
        match self {
            Self::Spanish => Source::Spanish,
            Self::Us => Source::Us,
            Self::Japanese => Source::Japanese,
            Self::None => Source::Nothing,
            Self::Maltron => Source::Maltron(Self::Us),
            Self::MaltronEs => Source::Maltron(Self::Spanish),
            Self::Norman => Source::Derived(Self::Us, NORMAN),
            Self::NormanEs => Source::Derived(Self::Spanish, NORMAN),
            Self::NormanLatam => Source::Derived(Self::Latam, NORMAN),
            Self::Minimak4 => Source::Derived(Self::Us, MINIMAK_4),
            Self::Minimak4Es => Source::Derived(Self::Spanish, MINIMAK_4),
            Self::Minimak4Latam => Source::Derived(Self::Latam, MINIMAK_4),
            Self::Minimak8 => Source::Derived(Self::Us, MINIMAK_8),
            Self::Minimak8Es => Source::Derived(Self::Spanish, MINIMAK_8),
            Self::Minimak8Latam => Source::Derived(Self::Latam, MINIMAK_8),
            Self::Minimak12 => Source::Derived(Self::Us, MINIMAK_12),
            Self::Minimak12Es => Source::Derived(Self::Spanish, MINIMAK_12),
            Self::Minimak12Latam => Source::Derived(Self::Latam, MINIMAK_12),
            Self::Qwpr => Source::Derived(Self::Us, QWPR),
            Self::QwprEs => Source::Derived(Self::Spanish, QWPR),
            Self::QwprLatam => Source::Derived(Self::Latam, QWPR),
            Self::ColemakEs => Source::Derived(Self::Spanish, COLEMAK),
            Self::ColemakLatam => Source::Derived(Self::Latam, COLEMAK),
            Self::Latam => Source::Table(include_str!("letters/latam.tsv")),
            Self::UsIntl => Source::Table(include_str!("letters/us-intl.tsv")),
            Self::Uk => Source::Table(include_str!("letters/uk.tsv")),
            Self::French => Source::Table(include_str!("letters/french.tsv")),
            Self::German => Source::Table(include_str!("letters/german.tsv")),
            Self::Italian => Source::Table(include_str!("letters/italian.tsv")),
            Self::Portuguese => Source::Table(include_str!("letters/portuguese.tsv")),
            Self::Brazilian => Source::Table(include_str!("letters/brazilian.tsv")),
            Self::Dvorak => Source::Table(include_str!("letters/dvorak.tsv")),
            Self::DvorakEs => Source::Table(include_str!("letters/dvorak-es.tsv")),
            Self::DvorakLatam => Source::Table(include_str!("letters/dvorak-latam.tsv")),
            Self::Colemak => Source::Table(include_str!("letters/colemak.tsv")),
        }
    }

    /// Lo que de ella dice el catálogo.
    pub fn entry(self) -> Entry {
        use Group::{Alternatives, Blank, Languages, Thumbs};
        let (title, group, aliases) = match self {
            Self::Spanish => (
                words("Español de España (QWERTY)", "Spanish, Spain (QWERTY)"),
                Languages,
                "castellano",
            ),
            Self::Latam => (
                words(
                    "Español latinoamericano (QWERTY)",
                    "Latin American Spanish (QWERTY)",
                ),
                Languages,
                "latinoamérica, méxico",
            ),
            Self::Us => (
                words("Inglés de Estados Unidos (QWERTY)", "US English (QWERTY)"),
                Languages,
                "americano, american",
            ),
            Self::UsIntl => (
                words(
                    "Inglés de Estados Unidos, internacional",
                    "US English, international",
                ),
                Languages,
                "international, qwerty",
            ),
            Self::Uk => (
                words("Inglés del Reino Unido", "UK English"),
                Languages,
                "británico, british, gb, qwerty",
            ),
            Self::French => (
                words("Francés (AZERTY)", "French (AZERTY)"),
                Languages,
                "francia, france, français",
            ),
            Self::German => (
                words("Alemán (QWERTZ)", "German (QWERTZ)"),
                Languages,
                "alemania, germany, deutsch",
            ),
            Self::Italian => (
                words("Italiano", "Italian"),
                Languages,
                "italia, italy, qwerty",
            ),
            Self::Portuguese => (
                words("Portugués de Portugal", "Portuguese, Portugal"),
                Languages,
                "português, qwerty",
            ),
            Self::Brazilian => (
                words(
                    "Portugués de Brasil (ABNT2)",
                    "Brazilian Portuguese (ABNT2)",
                ),
                Languages,
                "brasileño, português, qwerty",
            ),
            Self::Japanese => (
                words("Japonés (JIS)", "Japanese (JIS)"),
                Languages,
                "japón, japan, nihongo, qwerty",
            ),
            Self::Dvorak => (
                words("Dvorak (inglés)", "Dvorak (English)"),
                Alternatives,
                "",
            ),
            Self::DvorakEs => (
                words("Dvorak en español de España", "Spanish Dvorak, Spain"),
                Alternatives,
                "castellano",
            ),
            Self::DvorakLatam => (
                words("Dvorak latinoamericano", "Latin American Dvorak"),
                Alternatives,
                "latinoamérica, español",
            ),
            Self::Colemak => (
                words("Colemak multilingüe", "Colemak, multilingual"),
                Alternatives,
                "inglés, english",
            ),
            Self::Norman => (
                words("Norman (inglés)", "Norman (English)"),
                Alternatives,
                "english",
            ),
            Self::NormanEs => (
                words("Norman en español de España", "Spanish Norman, Spain"),
                Alternatives,
                "castellano",
            ),
            Self::NormanLatam => (
                words("Norman latinoamericano", "Latin American Norman"),
                Alternatives,
                "latinoamérica, español",
            ),
            Self::Minimak4 => (
                words("Minimak de 4 teclas (inglés)", "Minimak, 4 keys (English)"),
                Alternatives,
                "english",
            ),
            Self::Minimak4Es => (
                words(
                    "Minimak de 4 teclas en español de España",
                    "Spanish Minimak, 4 keys, Spain",
                ),
                Alternatives,
                "castellano",
            ),
            Self::Minimak4Latam => (
                words(
                    "Minimak de 4 teclas latinoamericano",
                    "Latin American Minimak, 4 keys",
                ),
                Alternatives,
                "latinoamérica, español",
            ),
            Self::Minimak8 => (
                words("Minimak de 8 teclas (inglés)", "Minimak, 8 keys (English)"),
                Alternatives,
                "english",
            ),
            Self::Minimak8Es => (
                words(
                    "Minimak de 8 teclas en español de España",
                    "Spanish Minimak, 8 keys, Spain",
                ),
                Alternatives,
                "castellano",
            ),
            Self::Minimak8Latam => (
                words(
                    "Minimak de 8 teclas latinoamericano",
                    "Latin American Minimak, 8 keys",
                ),
                Alternatives,
                "latinoamérica, español",
            ),
            Self::Minimak12 => (
                words(
                    "Minimak de 12 teclas (inglés)",
                    "Minimak, 12 keys (English)",
                ),
                Alternatives,
                "english",
            ),
            Self::Minimak12Es => (
                words(
                    "Minimak de 12 teclas en español de España",
                    "Spanish Minimak, 12 keys, Spain",
                ),
                Alternatives,
                "castellano",
            ),
            Self::Minimak12Latam => (
                words(
                    "Minimak de 12 teclas latinoamericano",
                    "Latin American Minimak, 12 keys",
                ),
                Alternatives,
                "latinoamérica, español",
            ),
            Self::Qwpr => (
                words("QWPR (inglés)", "QWPR (English)"),
                Alternatives,
                "english",
            ),
            Self::QwprEs => (
                words("QWPR en español de España", "Spanish QWPR, Spain"),
                Alternatives,
                "castellano",
            ),
            Self::QwprLatam => (
                words("QWPR latinoamericano", "Latin American QWPR"),
                Alternatives,
                "latinoamérica, español",
            ),
            Self::ColemakEs => (
                words("Colemak en español de España", "Spanish Colemak, Spain"),
                Alternatives,
                "castellano",
            ),
            Self::ColemakLatam => (
                words("Colemak latinoamericano", "Latin American Colemak"),
                Alternatives,
                "latinoamérica, español",
            ),
            Self::Maltron => (
                words("Maltron (inglés)", "Maltron (English)"),
                Thumbs,
                "english, pulgar, thumb",
            ),
            Self::MaltronEs => (
                words("Maltron en español", "Spanish Maltron"),
                Thumbs,
                "castellano, pulgar, thumb",
            ),
            Self::None => (words("Sin letras", "Blank"), Blank, "vacío, empty"),
        };
        Entry {
            item: Item::Letters(self),
            name: self.name(),
            title,
            group,
            aliases,
        }
    }

    /// Las formas con que va: Maltron pide teclas de pulgar.
    pub fn shapes(self) -> Vec<Preset> {
        let thumbs = [
            Preset::Corne,
            Preset::Sofle,
            Preset::Ferris,
            Preset::Ergodox,
        ];
        match self.source() {
            Source::Maltron(_) => thumbs.to_vec(),
            _ => Preset::ALL.to_vec(),
        }
    }

    /// El teclado en que se piensa la distribución: lo que escribe en él y no
    /// en otro es lo que queda sin sitio.
    pub(super) fn origin(self) -> Preset {
        match self {
            Self::Us | Self::UsIntl | Self::Dvorak | Self::Colemak => Preset::Ansi,
            Self::Norman | Self::Minimak4 | Self::Minimak8 | Self::Minimak12 | Self::Qwpr => {
                Preset::Ansi
            }
            Self::Brazilian => Preset::Abnt2,
            Self::Japanese => Preset::Jis,
            Self::Maltron | Self::MaltronEs => Preset::Ergodox,
            _ => Preset::Iso,
        }
    }

    /// Alemania y Brasil escriben la coma en el teclado numérico.
    pub(super) fn decimal_comma(self) -> bool {
        matches!(self, Self::German | Self::Brazilian)
    }

    /// Sus signos son los de España.
    pub(super) fn is_spanish(self) -> bool {
        match self.source() {
            Source::Derived(base, _) | Source::Maltron(base) => base.is_spanish(),
            _ => matches!(self, Self::Spanish | Self::DvorakEs),
        }
    }
}

/// Las teclas de `us` que las derivadas cambian, y lo que escriben en él.
const US_ROWS: [(char, &str); 3] = [
    ('D', "qwertyuiop"),
    ('C', "asdfghjkl;"),
    ('B', "zxcvbnm,./"),
];

/// Dónde escribe `us` cada uno de esos caracteres.
fn places() -> Vec<(char, String)> {
    US_ROWS
        .iter()
        .flat_map(|(row, written)| {
            let keys = written.chars().enumerate();
            keys.map(move |(at, c)| (c, format!("{row}{:02}", at + 1)))
        })
        .collect()
}

/// Cambia de tecla lo que se quiere, cada par de `de` a `a`.
fn moved(wanted: &mut [Wanted], pairs: impl Iterator<Item = (String, String)>) {
    let pairs: HashMap<String, String> = pairs.collect();
    for (_, id, _) in wanted {
        if let Some(to) = pairs.get(id.as_str()) {
            id.clone_from(to);
        }
    }
}

/// Mueve cada letra, con todos sus niveles, adonde la pone `rows`: en cada una
/// de las 30 teclas, lo que en `us` escribe ese carácter. La ñ va donde el `;`.
pub(super) fn derived(wanted: &mut [Wanted], rows: &str) {
    let places = places();
    let pairs = rows.chars().zip(&places).filter_map(|(c, (_, to))| {
        let (_, from) = places.iter().find(|(written, _)| *written == c)?;
        Some((from.clone(), to.clone()))
    });
    moved(wanted, pairs);
}

/// D, C y B de Maltron en las columnas 01 a 10; el hueco es B05.
const MALTRON: &str = "qpycbvmuzlanisfdthor,.jg ;wkx";

/// Ordena las letras como Maltron y lleva la `e` a `thumb`. En la de `us`,
/// además, `-` y `/` cambian de sitio; la de España deja sus signos.
pub(super) fn maltron(wanted: &mut [Wanted], thumb: &str, spanish: bool) {
    let places = places();
    let source = |c: char| {
        let found = places.iter().find(|(written, _)| *written == c);
        found.map(|(_, id)| id.clone())
    };
    let letters = MALTRON
        .chars()
        .zip(&places)
        .filter_map(|(c, (_, to))| Some((source(c)?, to.clone())));
    let own = |from: &str, to: &str| (from.to_owned(), to.to_owned());
    let mut pairs: Vec<(String, String)> = letters.collect();
    pairs.push(own("D03", thumb));
    if !spanish {
        pairs.extend([own("E11", "B10"), own("B10", "E11")]);
    }
    moved(wanted, pairs.into_iter());
}

/// Lo que se pone en un sitio; `None` anula la mayúscula implícita.
pub(super) type Wanted = (Level, String, Option<Legend>);

/// Las celdas de una tabla. La tecla de la derecha de `'` es C12 o D13 según
/// el teclado.
pub(super) fn read(table: &str) -> Vec<Wanted> {
    let rows = table.lines().skip(1).map(|line| line.split('\t'));
    let mut wanted = Vec::new();
    for mut cells in rows {
        let id = match cells.next() {
            Some("sin") | None => continue,
            Some("C12") => "C12/D13",
            Some(id) => id,
        };
        for (level, cell) in Level::ALL.into_iter().zip(cells) {
            let legend = match cell {
                "" => continue,
                "none:" => None,
                cell => Some(written_as(cell)),
            };
            wanted.push((level, id.to_owned(), legend));
        }
    }
    wanted
}

/// Lo que la fuente de una tabla escribe solo con una tecla muerta y espacio.
pub(super) fn lost(table: &str) -> Vec<Legend> {
    let row = table.lines().find_map(|line| line.strip_prefix("sin\t"));
    let cells = row.into_iter().flat_map(|row| row.split('\t'));
    cells.map(|cell| Legend::Text(cell.to_owned())).collect()
}

/// Una entrada de las tablas: `label:` marca un rótulo y `dead:` una muerta.
pub(super) fn written_as(legend: &str) -> Legend {
    if let Some(label) = legend.strip_prefix("label:") {
        return Legend::Label(label.to_owned());
    }
    let dead = legend.strip_prefix("dead:").and_then(|d| d.chars().next());
    let known = dead.filter(|dead| DEAD_KEYS.iter().any(|known| known.0 == *dead));
    known.map_or_else(|| Legend::Text(legend.to_owned()), Legend::Dead)
}
