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
        let unplaced = self.write(&mut built, letters)?;
        Ok((built, unplaced))
    }

    /// La tecla de la barra espaciadora.
    fn space(self) -> &'static str {
        match self {
            Self::Ansi | Self::Iso => "A03",
            Self::Jis => "A04",
            Self::Ortho4x12 => "A06",
            Self::Corne => "RT3",
            Self::Sofle => "RT5",
            Self::Ferris | Self::Ergodox => "RT1",
        }
    }

    /// Pone las letras y, en los clásicos, los rótulos de función. Devuelve lo
    /// que no tiene tecla.
    fn write(
        self,
        keyboard: &mut Keyboard,
        letters: Letters,
    ) -> Result<Vec<Legend>, KeyboardError> {
        let own = match letters {
            Letters::Spanish => SPANISH,
            Letters::Us => US,
            Letters::Japanese => JAPANESE,
            Letters::None => return Ok(Vec::new()),
        };
        let text = |c: char| Legend::Text(c.to_string());
        let mut wanted: Vec<(String, Legend)> = Vec::new();
        for (row, first, written) in ROWS {
            for (at, c) in written.chars().enumerate() {
                wanted.push((format!("{row}{:02}", first + at), text(c)));
            }
        }
        wanted.push((self.space().to_owned(), text(' ')));
        for (ids, legend) in own {
            let legend = match legend.strip_prefix("label:") {
                Some(label) => Legend::Label(label.to_owned()),
                None => Legend::Text((*legend).to_owned()),
            };
            wanted.push(((*ids).to_owned(), legend));
        }
        let mut unplaced = Vec::new();
        for (ids, legend) in wanted {
            // `¥` y `\` son teclas que solo tiene JIS: en otro, E13 y B11 son
            // Retroceso y Shift.
            let only_jis = letters == Letters::Japanese && ["E13", "B11"].contains(&&*ids);
            let exists =
                |id: &&str| !(only_jis && self != Self::Jis) && keyboard.position(id).is_some();
            // La primera de las alternativas que exista.
            match ids.split('/').find(exists) {
                Some(id) => keyboard.set_legend(id, Some(legend))?,
                None => unplaced.push(legend),
            }
        }
        if self.classic() {
            self.label_functions(keyboard)?;
        }
        Ok(unplaced)
    }

    /// Los rótulos de las teclas que las letras no usan.
    fn label_functions(self, keyboard: &mut Keyboard) -> Result<(), KeyboardError> {
        let last = |keyboard: &Keyboard, row: char| {
            let mut ids = keyboard.keys().iter().rev().map(|key| &key.id);
            ids.find(|id| id.starts_with(row)).cloned()
        };
        let bottom: &[&str] = match self {
            Self::Jis => &[
                "Ctrl",
                "Win",
                "Alt",
                "無変換",
                "",
                "変換",
                "かな",
                "Win",
                "Menu",
                "Ctrl",
            ],
            _ => &["Ctrl", "Win", "Alt", "", "AltGr", "Win", "Menu", "Ctrl"],
        };
        let mut labels = vec![
            ("D00".to_owned(), "Tab"),
            ("C00".to_owned(), "Caps"),
            ("B99".to_owned(), "Shift"),
            ("C13".to_owned(), "Enter"),
        ];
        labels.extend(last(keyboard, 'B').map(|id| (id, "Shift")));
        labels.extend(last(keyboard, 'E').map(|id| (id, "Backspace")));
        for (at, label) in bottom.iter().enumerate() {
            // El hueco es el de la barra.
            if !label.is_empty() {
                labels.push((format!("A{at:02}"), label));
            }
        }
        for (id, label) in labels {
            if keyboard.position(&id).is_some() && keyboard.legend(&id).is_none() {
                keyboard.set_legend(&id, Some(Legend::Label(label.to_owned())))?;
            }
        }
        Ok(())
    }
}

/// Lo común a todos los conjuntos: fila, primera columna y lo que se escribe.
const ROWS: [(char, usize, &str); 6] = [
    ('D', 1, "qwertyuiop"),
    ('C', 1, "asdfghjkl"),
    ('B', 1, "zxcvbnm"),
    ('B', 8, ",."),
    ('E', 1, "123456789"),
    ('E', 10, "0"),
];

/// Lo propio de cada uno. `/` separa alternativas y `label:` marca un rótulo.
type Set = &'static [(&'static str, &'static str)];

const SPANISH: Set = &[
    ("E00", "º"),
    ("E11", "'"),
    ("E12", "¡"),
    ("D11", "label:`"),
    ("D12", "+"),
    ("C10", "ñ"),
    ("C11", "label:´"),
    ("C12/D13", "ç"),
    ("B00", "<"),
    ("B10", "-"),
];

const US: Set = &[
    ("E00", "`"),
    ("E11", "-"),
    ("E12", "="),
    ("D11", "["),
    ("D12", "]"),
    ("D13/C12", "\\"),
    ("C10", ";"),
    ("C11", "'"),
    ("B10", "/"),
];

const JAPANESE: Set = &[
    ("E00", "label:半角/全角"),
    ("E11", "-"),
    ("E12", "^"),
    ("E13", "¥"),
    ("D11", "@"),
    ("D12", "["),
    ("C10", ";"),
    ("C11", ":"),
    ("C12/D13", "]"),
    ("B10", "/"),
    ("B11", "\\"),
];
