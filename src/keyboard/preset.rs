//! Los teclados de fábrica. Sus tablas, en `presets/`, se incrustan tal cual.

use super::letters::{self, Source, Wanted};
use super::size::{self, Extra};
use super::{
    Finger, Function, Geometry, Key, Keyboard, KeyboardError, Legend, Letters, Level, Recipe, Size,
    Slot, Stagger,
};

/// Un teclado de fábrica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// Bloque principal ANSI.
    Ansi,
    /// Bloque principal ISO.
    Iso,
    /// Bloque principal ABNT2, el de Brasil: el ISO con una tecla más.
    Abnt2,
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

impl Preset {
    /// Los nueve.
    pub const ALL: [Self; 9] = [
        Self::Ansi,
        Self::Iso,
        Self::Abnt2,
        Self::Jis,
        Self::Corne,
        Self::Sofle,
        Self::Ferris,
        Self::Ergodox,
        Self::Ortho4x12,
    ];

    /// El nombre con que se pide.
    pub fn name(self) -> &'static str {
        const NAMES: [&str; 9] = [
            "ansi",
            "iso",
            "abnt2",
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
            Self::Abnt2 => include_str!("presets/abnt2.tsv"),
            Self::Jis => include_str!("presets/jis.tsv"),
            Self::Corne => include_str!("presets/corne.tsv"),
            Self::Sofle => include_str!("presets/sofle.tsv"),
            Self::Ferris => include_str!("presets/ferris.tsv"),
            Self::Ergodox => include_str!("presets/ergodox.tsv"),
            Self::Ortho4x12 => include_str!("presets/ortho4x12.tsv"),
        }
    }

    /// ANSI, ISO, ABNT2 o JIS: el bloque de una máquina de escribir.
    fn classic(self) -> bool {
        matches!(self, Self::Ansi | Self::Iso | Self::Abnt2 | Self::Jis)
    }

    /// Hacia dónde se escalona.
    pub fn stagger(self) -> Stagger {
        match self {
            Self::Ansi | Self::Iso | Self::Abnt2 | Self::Jis => Stagger::Row,
            Self::Ortho4x12 => Stagger::None,
            _ => Stagger::Column,
        }
    }

    /// Si las manos van separadas.
    pub fn split(self) -> bool {
        !self.classic() && self != Self::Ortho4x12
    }

    /// Admite la digitación simétrica: ansi, iso y jis (U10).
    pub fn symmetric(self) -> bool {
        matches!(self, Self::Ansi | Self::Iso | Self::Jis)
    }

    /// Los tamaños que tiene, de menor a mayor. Sin tamaño, 60.
    pub fn sizes(self) -> &'static [Size] {
        match self {
            Self::Ansi | Self::Iso => &Size::ALL,
            Self::Abnt2 => &[Size::S60, Size::Tkl, Size::Full],
            _ => &[Size::S60],
        }
    }

    /// Las letras si no se piden otras.
    pub fn letters(self) -> Letters {
        match self {
            Self::Ansi => Letters::Us,
            Self::Jis => Letters::Japanese,
            Self::Abnt2 => Letters::Brazilian,
            _ => Letters::Spanish,
        }
    }

    /// El teclado, y lo que escribe el clásico de esas letras (iso, ansi o
    /// jis) y este no lleva en ningún sitio: textos y teclas muertas.
    pub fn build(
        self,
        letters: Letters,
        fingering: Fingering,
    ) -> Result<(Keyboard, Vec<Legend>), KeyboardError> {
        let recipe = Recipe {
            letters,
            fingering,
            ..Recipe::of(self)
        };
        recipe.build()
    }

    /// Lo que construye [`Recipe::build`].
    pub(super) fn made(
        self,
        size: Size,
        letters: Letters,
        fingering: Fingering,
    ) -> Result<(Keyboard, Vec<Legend>), KeyboardError> {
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
        let added = size::added(size, self, letters.decimal_comma());
        let geometry = Geometry {
            stagger: Some(self.stagger()),
            split: Some(self.split()),
            left_angle: 0.0,
            right_angle: 0.0,
            keys: rows.iter().map(key).collect(),
        };
        let mut geometry = geometry;
        size::narrowed(size, &mut geometry.keys);
        geometry.keys.extend(added.iter().map(Extra::key));
        let mut built = Keyboard::new(self.name(), geometry)?;
        for row in &rows {
            let id = row[0];
            // El tamaño puede haberla quitado.
            if built.position(id).is_none() {
                continue;
            }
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
        self.write(&mut built, size, letters)?;
        if letters != Letters::None {
            for extra in &added {
                built.set_legend(&extra.id, Some(extra.legend.clone()))?;
            }
        }
        for extra in &added {
            built.assign(&extra.id, extra.finger)?;
        }
        let unplaced = self.unplaced(&built, letters)?;
        Ok((built, unplaced))
    }

    /// Lo que la distribución escribe en su teclado de origen, o solo con una
    /// muerta y espacio, y no está en este.
    fn unplaced(self, built: &Keyboard, letters: Letters) -> Result<Vec<Legend>, KeyboardError> {
        let origin = letters.origin();
        let mut wanted = match letters.source() {
            Source::Nothing => return Ok(Vec::new()),
            _ if origin == self => Vec::new(),
            _ => {
                let (origin, _) = origin.build(letters, Fingering::Traditional)?;
                written(&origin)
            }
        };
        if let Source::Table(table) = letters.source() {
            wanted.extend(letters::lost(table));
        }
        Ok(missing(wanted, built))
    }

    /// La tecla de la barra espaciadora.
    fn space(self) -> &'static str {
        match self {
            Self::Ansi | Self::Iso | Self::Abnt2 => "A03",
            Self::Jis => "A04",
            Self::Ortho4x12 => "A06",
            Self::Corne => "RT3",
            Self::Sofle => "RT5",
            Self::Ferris | Self::Ergodox => "RT1",
        }
    }

    /// Pone las letras, las funciones y, en los teclados pequeños, la capa de
    /// signos.
    fn write(
        self,
        keyboard: &mut Keyboard,
        size: Size,
        letters: Letters,
    ) -> Result<(), KeyboardError> {
        if letters == Letters::None {
            return Ok(());
        }
        let mut wanted = self.wanted(letters);
        let space = Legend::Text(" ".to_owned());
        wanted.push((Level::Plain, self.space().to_owned(), Some(space)));
        // Solo ansi, iso y abnt2 tienen tecla AltGr.
        if !matches!(self, Self::Ansi | Self::Iso | Self::Abnt2) {
            wanted.retain(|(level, ..)| matches!(level, Level::Plain | Level::Shift));
        }
        let mut small = self.small();
        if let Source::Maltron(_) = letters.source() {
            // La `e` va en la tecla de la capa, que pasa a la de al lado.
            if let Some(small) = small.as_mut() {
                letters::maltron(&mut wanted, small.signs, letters.is_spanish());
                small.beside(self);
            }
        }
        // Las teclas de la capa y de Shift no llevan letras.
        let held: Vec<&str> = small.iter().flat_map(Small::held).collect();
        let mut silenced = Vec::new();
        for (level, ids, legend) in wanted {
            // B11 solo escribe en ABNT2 y JIS, y E13 solo en JIS: en otro son
            // Shift y Retroceso.
            let exists = |id: &&str| {
                let shift = *id == "B11" && !matches!(self, Self::Abnt2 | Self::Jis);
                let back = *id == "E13" && self != Self::Jis;
                !shift && !back && keyboard.position(id).is_some()
            };
            // La primera de las alternativas que exista.
            let found = ids.split('/').find(exists);
            if let Some(id) = found.filter(|id| !held.contains(id)) {
                match legend {
                    Some(legend) => keyboard.set_slot(id, Slot::base(level), Some(legend))?,
                    None => silenced.push((id.to_owned(), Slot::base(level))),
                }
            }
        }
        // Con lo de debajo ya puesto, para saber si hay mayúscula que anular.
        for (id, slot) in silenced {
            if keyboard.effective(&id, slot).is_some() {
                keyboard.silence(&id, slot)?;
            }
        }
        if self.classic() {
            self.label_functions(keyboard, size)?;
        }
        if let Some(small) = small {
            small.write(keyboard, letters)?;
        }
        let maltron = matches!(letters.source(), Source::Maltron(_));
        if self == Self::Ferris && letters.is_spanish() && !maltron {
            for (level, mark) in [(Level::Plain, '´'), (Level::Shift, '¨')] {
                keyboard.set_slot("B10", Slot::base(level), Some(Legend::Dead(mark)))?;
            }
        }
        Ok(())
    }

    /// Lo que la distribución pone en cada tecla, antes de mirar cuáles hay.
    fn wanted(self, letters: Letters) -> Vec<Wanted> {
        match letters.source() {
            Source::Spanish => self.set(SPANISH, SPANISH_SHIFT, SPANISH_ALTGR),
            Source::Us => self.set(US, US_SHIFT, NONE),
            Source::Japanese => self.set(JAPANESE, JAPANESE_SHIFT, NONE),
            Source::Table(table) => letters::read(table),
            Source::Derived(base, rows) => {
                let mut wanted = self.wanted(base);
                letters::derived(&mut wanted, rows);
                wanted
            }
            Source::Maltron(base) => self.wanted(base),
            Source::Nothing => Vec::new(),
        }
    }

    /// Lo de un juego escrito aquí.
    fn set(self, own: Set, shifts: Shifts, altgr: Set) -> Vec<Wanted> {
        let text = |c: char| Some(Legend::Text(c.to_string()));
        let mut wanted: Vec<Wanted> = Vec::new();
        for (row, first, written) in ROWS {
            for (at, c) in written.chars().enumerate() {
                let id = format!("{row}{:02}", first + at);
                wanted.push((Level::Plain, id, text(c)));
            }
        }
        let (row, first, written) = shifts.0;
        for (at, c) in written.chars().enumerate() {
            let id = format!("{row}{:02}", first + at);
            wanted.push((Level::Shift, id, text(c)));
        }
        for (level, set) in [
            (Level::Plain, own),
            (Level::Shift, shifts.1),
            (Level::AltGr, altgr),
        ] {
            for (ids, legend) in set {
                wanted.push((level, (*ids).to_owned(), Some(letters::written_as(legend))));
            }
        }
        wanted
    }

    /// Dónde van la capa de signos y las funciones de un teclado pequeño.
    fn small(self) -> Option<Small> {
        let (signs, enter, shifts): (_, _, &[&str]) = match self {
            Self::Ansi | Self::Iso | Self::Abnt2 | Self::Jis => return None,
            Self::Corne => ("LT3", "RT2", &["B00", "B11"]),
            Self::Sofle => ("LT5", "RT4", &["B00", "B11"]),
            Self::Ferris => ("LT1", "LT2", &["RT2"]),
            Self::Ergodox => ("LT1", "RT2", &["B00", "B11"]),
            Self::Ortho4x12 => ("A05", "A07", &["B00", "B11"]),
        };
        Some(Small {
            signs,
            enter: Some(enter),
            enter_on_layer: None,
            shifts,
        })
    }

    /// Las funciones y los rótulos de las teclas que las letras no usan.
    fn label_functions(self, keyboard: &mut Keyboard, size: Size) -> Result<(), KeyboardError> {
        let last = |keyboard: &Keyboard, row: char| {
            let mut ids = keyboard.keys().iter().rev().map(|key| &key.id);
            // Solo las de fila: `END` no es de la fila E.
            let in_row = |id: &&String| {
                id.starts_with(row) && id[1..].bytes().all(|b| b.is_ascii_digit())
            };
            ids.find(in_row).cloned()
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
            _ if matches!(size, Size::S65 | Size::S75) => {
                &["Ctrl", "Win", "Alt", "", "AltGr", "Fn", "Ctrl"]
            }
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
                // El rótulo de una función pasa a hacerla.
                let legend = match Function::from_name(&label.to_ascii_lowercase()) {
                    Some(function) => Legend::Function(function),
                    None => Legend::Label(label.to_owned()),
                };
                keyboard.set_legend(&id, Some(legend))?;
            }
        }
        Ok(())
    }
}

/// Lo que se le pone a un teclado pequeño además de las letras.
struct Small {
    /// La tecla que se mantiene para la capa `signos`.
    signs: &'static str,
    enter: Option<&'static str>,
    /// La que escribe Enter en la capa `signos`.
    enter_on_layer: Option<&'static str>,
    shifts: &'static [&'static str],
}

impl Small {
    /// Con la `e` en la tecla de la capa, esta pasa a la de al lado. En
    /// Ferris ahí estaba Enter, que va a la capa, en la tecla del espacio.
    fn beside(&mut self, shape: Preset) {
        self.signs = match shape {
            Preset::Sofle => "LT4",
            _ => "LT2",
        };
        if self.enter == Some(self.signs) {
            self.enter = None;
            self.enter_on_layer = Some(shape.space());
        }
    }

    /// Las teclas que se mantienen.
    fn held(&self) -> impl Iterator<Item = &'static str> {
        self.shifts.iter().copied().chain([self.signs])
    }

    fn write(&self, keyboard: &mut Keyboard, letters: Letters) -> Result<(), KeyboardError> {
        let function = |function| Some(Legend::Function(function));
        let signs = Function::Layer(SIGNS.to_owned());
        keyboard.set_legend(self.signs, function(signs))?;
        if let Some(enter) = self.enter {
            keyboard.set_legend(enter, function(Function::Enter))?;
        }
        for id in self.shifts {
            keyboard.set_legend(id, function(Function::Shift))?;
        }
        for (row, plain) in LAYER {
            for (at, c) in plain.chars().enumerate() {
                let id = format!("{row}{:02}", at + 1);
                let slot = Slot::on(SIGNS, Level::Plain);
                keyboard.set_slot(&id, slot, Some(Legend::Text(c.to_string())))?;
            }
        }
        let more = match letters.is_spanish() {
            true => &[][..],
            false => LAYER_SHIFT_MORE,
        };
        for (id, text) in LAYER_SHIFT.iter().chain(more) {
            let slot = Slot::on(SIGNS, Level::Shift);
            keyboard.set_slot(id, slot, Some(Legend::Text((*text).to_owned())))?;
        }
        if let Some(id) = self.enter_on_layer {
            let slot = Slot::on(SIGNS, Level::Plain);
            keyboard.set_slot(id, slot, function(Function::Enter))?;
        }
        Ok(())
    }
}

/// La capa de signos de los teclados pequeños, desde la columna 01.
const SIGNS: &str = "signos";

const LAYER: [(char, &str); 3] = [
    ('D', "1234567890"),
    ('C', "@#€%&/()=+"),
    ('B', "<[]*\"'¿?¡!"),
];

#[rustfmt::skip]
const LAYER_SHIFT: &[(&str, &str)] = &[
    ("D05", "·"), ("D08", "ª"), ("D09", "º"), ("D10", "-"),
    ("C01", "|"), ("C02", "ç"), ("C03", "$"), ("C04", "¬"), ("C06", "\\"),
    ("C09", "Ç"), ("C10", "_"),
    ("B01", ">"), ("B02", "{"), ("B03", "}"),
];

/// Con `us` y `japanese`, además.
const LAYER_SHIFT_MORE: &[(&str, &str)] = &[("D01", "~"), ("D02", "`"), ("D03", "^")];

/// Lo que escriben los textos y las teclas muertas de un teclado, en cualquier
/// sitio.
fn written(keyboard: &Keyboard) -> Vec<Legend> {
    let keys = keyboard.keys().iter();
    keys.flat_map(|key| keyboard.slots(&key.id))
        .map(|(_, legend)| legend)
        .filter(|legend| matches!(legend, Legend::Text(_) | Legend::Dead(_)))
        .collect()
}

/// De lo que se quiere, lo que no está en `built`, una vez.
fn missing(wanted: Vec<Legend>, built: &Keyboard) -> Vec<Legend> {
    let mut there = written(built);
    let mut found = Vec::new();
    for legend in wanted {
        if !there.contains(&legend) {
            there.push(legend.clone());
            found.push(legend);
        }
    }
    found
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

/// Lo propio de cada uno. `/` separa alternativas, `label:` marca un rótulo y
/// `dead:`, una tecla muerta.
type Set = &'static [(&'static str, &'static str)];

const SPANISH: Set = &[
    ("E00", "º"),
    ("E11", "'"),
    ("E12", "¡"),
    ("D11", "dead:`"),
    ("D12", "+"),
    ("C10", "ñ"),
    ("C11", "dead:´"),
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

/// El nivel Shift: una fila seguida (fila, primera columna y lo que escribe) y
/// las teclas sueltas.
type Shifts = ((char, usize, &'static str), Set);

const NONE: Set = &[];

const SPANISH_SHIFT: Shifts = (
    ('E', 0, "ª!\"·$%&/()=?¿"),
    &[
        ("D11", "dead:^"),
        ("D12", "*"),
        ("C11", "dead:¨"),
        ("B00", ">"),
        ("B08", ";"),
        ("B09", ":"),
        ("B10", "_"),
    ],
);

const US_SHIFT: Shifts = (
    ('E', 0, "~!@#$%^&*()_+"),
    &[
        ("D11", "{"),
        ("D12", "}"),
        ("D13/C12", "|"),
        ("C10", ":"),
        ("C11", "\""),
        ("B08", "<"),
        ("B09", ">"),
        ("B10", "?"),
    ],
);

const JAPANESE_SHIFT: Shifts = (
    ('E', 1, "!\"#$%&'()"),
    &[
        ("E11", "="),
        ("E12", "~"),
        ("E13", "|"),
        ("D11", "`"),
        ("D12", "{"),
        ("C10", "+"),
        ("C11", "*"),
        ("C12/D13", "}"),
        ("B08", "<"),
        ("B09", ">"),
        ("B10", "?"),
        ("B11", "_"),
    ],
);

const SPANISH_ALTGR: Set = &[
    ("E00", "\\"),
    ("E01", "|"),
    ("E02", "@"),
    ("E03", "#"),
    ("E04", "dead:~"),
    ("E06", "¬"),
    ("D03", "€"),
    ("D11", "["),
    ("D12", "]"),
    ("C11", "{"),
    ("C12/D13", "}"),
];
