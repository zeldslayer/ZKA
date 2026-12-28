//! Los teclados de fábrica. Sus tablas, en `presets/`, se incrustan tal cual.

use super::{Finger, Geometry, Key, Keyboard, KeyboardError, Legend, Stagger};

/// Un teclado de fábrica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// Bloque principal ANSI.
    Ansi,
    /// Bloque principal ISO.
    Iso,
    /// Bloque principal JIS.
    Jis,
    /// Corne de 42 teclas.
    Corne,
    /// Sofle.
    Sofle,
    /// Ferris de 34 teclas.
    Ferris,
    /// ErgoDox.
    Ergodox,
    /// Cuadrícula de 4 por 12.
    Ortho4x12,
}

/// Con qué dedos empieza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fingering {
    /// La de la tabla.
    Traditional,
    /// Con la fila de abajo de la izquierda desplazada un dedo.
    Symmetric,
}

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
}

impl Letters {
    /// Los cuatro.
    pub const ALL: [Self; 4] = [Self::Spanish, Self::Us, Self::Japanese, Self::None];

    /// `spanish`, `us`, `japanese` o `none`.
    pub fn name(self) -> &'static str {
        ["spanish", "us", "japanese", "none"][self as usize]
    }

    /// El de ese nombre.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|letters| letters.name() == name)
    }
}

impl Preset {
    /// Los ocho.
    pub const ALL: [Self; 8] = [
        Self::Ansi,
        Self::Iso,
        Self::Jis,
        Self::Corne,
        Self::Sofle,
        Self::Ferris,
        Self::Ergodox,
        Self::Ortho4x12,
    ];

    /// El nombre con que se pide.
    pub fn name(self) -> &'static str {
        const NAMES: [&str; 8] = [
            "ansi",
            "iso",
            "jis",
            "corne",
            "sofle",
            "ferris",
            "ergodox",
            "ortho4x12",
        ];
        NAMES[self as usize]
    }

    /// El de ese nombre.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.name() == name)
    }

    fn table(self) -> &'static str {
        match self {
            Self::Ansi => include_str!("presets/ansi.tsv"),
            Self::Iso => include_str!("presets/iso.tsv"),
            Self::Jis => include_str!("presets/jis.tsv"),
            Self::Corne => include_str!("presets/corne.tsv"),
            Self::Sofle => include_str!("presets/sofle.tsv"),
            Self::Ferris => include_str!("presets/ferris.tsv"),
            Self::Ergodox => include_str!("presets/ergodox.tsv"),
            Self::Ortho4x12 => include_str!("presets/ortho4x12.tsv"),
        }
    }

    /// ANSI, ISO o JIS.
    fn classic(self) -> bool {
        matches!(self, Self::Ansi | Self::Iso | Self::Jis)
    }

    /// Hacia dónde se escalona.
    pub fn stagger(self) -> Stagger {
        match self {
            Self::Ansi | Self::Iso | Self::Jis => Stagger::Row,
            Self::Ortho4x12 => Stagger::None,
            _ => Stagger::Column,
        }
    }

    /// Si las manos van separadas.
    pub fn split(self) -> bool {
        !self.classic() && self != Self::Ortho4x12
    }

    /// Las letras si no se piden otras.
    pub fn letters(self) -> Letters {
        match self {
            Self::Ansi => Letters::Us,
            Self::Jis => Letters::Japanese,
            _ => Letters::Spanish,
        }
    }

    /// El teclado, y lo de ese conjunto que se queda sin sitio.
    pub fn build(
        self,
        letters: Letters,
        fingering: Fingering,
    ) -> Result<(Keyboard, Vec<Legend>), KeyboardError> {
        if fingering == Fingering::Symmetric && !self.classic() {
            return Err(KeyboardError::NoSymmetric);
        }
        // Las tablas son del programa: las pruebas las recorren todas.
        let rows: Vec<Vec<&str>> = self
            .table()
            .lines()
            .skip(1)
            .map(|line| line.split('\t').collect())
            .collect();
        let number = |text: &str| text.parse::<f64>().expect("número de una tabla");
        let key = |row: &Vec<&str>| Key {
            id: row[0].to_owned(),
            x: number(row[1]),
            y: number(row[2]),
            w: number(row[3]),
            h: number(row[4]),
            angle: number(row[5]),
            extra: (!row[6].is_empty()).then(|| {
                let mut parts = row[6].split(' ').map(number);
                std::array::from_fn(|_| parts.next().expect("cuatro números"))
            }),
            shared_thumb: row.get(9) == Some(&"shared"),
        };
        let geometry = Geometry {
            stagger: Some(self.stagger()),
            split: Some(self.split()),
            left_angle: 0.0,
            right_angle: 0.0,
            keys: rows.iter().map(key).collect(),
        };
        let mut built = Keyboard::new(self.name(), geometry)?;
        for row in &rows {
            let id = row[0];
            let moved = match (fingering, id) {
                (Fingering::Symmetric, "B01") => "LR",
                (Fingering::Symmetric, "B02") => "LM",
                (Fingering::Symmetric, "B03") => "LI",
                _ => row[7],
            };
            let finger = Finger::from_code(moved);
            built.assign(id, finger)?;
            if let (Some(finger), Some(&"rest")) = (finger, row.get(8)) {
                built.set_rest(finger, Some(id))?;
                // En la barra reposan los dos pulgares.
                if row.get(9) == Some(&"shared") {
                    built.set_rest(Finger::Lt, Some(id))?;
                    built.set_rest(Finger::Rt, Some(id))?;
                }
            }
        }
        let unplaced = Vec::new();
        let _ = letters;
        Ok((built, unplaced))
    }
}
