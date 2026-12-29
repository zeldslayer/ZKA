//! Las distribuciones: qué escribe cada tecla en cada una.

use super::{Legend, Level, Preset, DEAD_KEYS};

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
    /// Ninguna, tampoco rótulos.
    None,
}

/// De dónde salen las letras.
#[derive(Debug, Clone, Copy)]
pub(super) enum Source {
    /// Los juegos escritos en `preset.rs`.
    Spanish,
    Us,
    Japanese,
    /// Una tabla de `letters/`, hecha por `scripts/distribuciones.py`.
    Table(&'static str),
    Nothing,
}

impl Letters {
    /// Todas, en su orden.
    pub const ALL: [Self; 16] = [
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
        Self::None,
    ];

    /// El nombre con que se pide.
    pub fn name(self) -> &'static str {
        const NAMES: [&str; 16] = [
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

    /// El teclado en que se piensa la distribución: lo que escribe en él y no
    /// en otro es lo que queda sin sitio.
    pub(super) fn origin(self) -> Preset {
        match self {
            Self::Us | Self::UsIntl | Self::Dvorak | Self::Colemak => Preset::Ansi,
            Self::Brazilian => Preset::Abnt2,
            Self::Japanese => Preset::Jis,
            _ => Preset::Iso,
        }
    }

    /// Alemania y Brasil escriben la coma en el teclado numérico.
    pub(super) fn decimal_comma(self) -> bool {
        matches!(self, Self::German | Self::Brazilian)
    }

    /// Sus signos son los de España.
    pub(super) fn is_spanish(self) -> bool {
        matches!(self, Self::Spanish | Self::DvorakEs)
    }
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
