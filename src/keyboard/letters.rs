//! Las distribuciones: qué escribe cada tecla en cada una.

use super::{Legend, Level, Preset, DEAD_KEYS};

/// Con qué letras empieza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Letters {
    /// QWERTY de España.
    Spanish,
    /// QWERTY de Estados Unidos.
    Us,
    /// Japonesa.
    Japanese,
    /// Ninguna, tampoco rótulos.
    None,
    /// QWERTY de Latinoamérica.
    Latam,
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
    pub const ALL: [Self; 5] = [
        Self::Spanish,
        Self::Us,
        Self::Japanese,
        Self::None,
        Self::Latam,
    ];

    /// El nombre con que se pide.
    pub fn name(self) -> &'static str {
        ["spanish", "us", "japanese", "none", "latam"][self as usize]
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
        }
    }

    /// El teclado en que se piensa la distribución: lo que escribe en él y no
    /// en otro es lo que queda sin sitio.
    pub(super) fn origin(self) -> Preset {
        match self {
            Self::Us => Preset::Ansi,
            Self::Japanese => Preset::Jis,
            Self::Spanish | Self::None | Self::Latam => Preset::Iso,
        }
    }

    /// Sus signos son los de España.
    pub(super) fn is_spanish(self) -> bool {
        self == Self::Spanish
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
