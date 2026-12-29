//! Los tamaños: lo que se añade al bloque principal, con centros en `u`.

use super::{Finger, Function, Key, Legend, Preset};

/// Un tamaño.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Size {
    /// El bloque principal, o el teclado tal cual.
    #[default]
    S60,
    /// Con flechas y una columna de navegación.
    S65,
    /// Como el de 65, con la fila de funciones.
    S75,
    /// Sin numérico.
    Tkl,
    /// Completo.
    Full,
}

impl Size {
    /// Los cinco.
    pub const ALL: [Self; 5] = [Self::S60, Self::S65, Self::S75, Self::Tkl, Self::Full];

    /// `60`, `65`, `75`, `tkl` o `100`.
    pub fn name(self) -> &'static str {
        ["60", "65", "75", "tkl", "100"][self as usize]
    }

    /// El de ese nombre.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|size| size.name() == name)
    }
}

/// Una tecla de fuera del bloque principal.
pub(super) struct Extra {
    pub id: String,
    /// Centro.
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// Lo que lleva si la distribución no es `none`.
    pub legend: Legend,
    pub finger: Option<Finger>,
}

impl Extra {
    fn new(id: &str, x: f64, y: f64, label: &str) -> Self {
        Self {
            id: id.to_owned(),
            x,
            y,
            w: 1.0,
            h: 1.0,
            legend: Legend::Label(label.to_owned()),
            finger: None,
        }
    }

    fn sized(mut self, w: f64, h: f64) -> Self {
        (self.w, self.h) = (w, h);
        self
    }

    pub fn key(&self) -> Key {
        Key {
            id: self.id.clone(),
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
            angle: 0.0,
            extra: None,
            shared_thumb: false,
        }
    }
}

/// Si algún tamaño añade una tecla con ese id.
pub(super) fn is_added(id: &str) -> bool {
    // El 100 de ABNT2 tiene todo lo del TKL y el numérico, y el 75, todo lo
    // del 65.
    let all = added(Size::Full, Preset::Abnt2, false);
    let compact = added(Size::S75, Preset::Ansi, false);
    all.iter().chain(&compact).any(|extra| extra.id == id)
}

/// Lo que 65 y 75 cambian del bloque principal: su esquina de abajo a la
/// derecha, para que quepan las flechas. A07 desaparece.
pub(super) fn narrowed(size: Size, keys: &mut Vec<Key>) {
    if !matches!(size, Size::S65 | Size::S75) {
        return;
    }
    keys.retain(|key| key.id != "A07");
    for key in keys {
        (key.x, key.w) = match key.id.as_str() {
            "B11" => (13.125, 1.75),
            "A04" => (10.5, 1.0),
            "A05" => (11.5, 1.0),
            "A06" => (12.5, 1.0),
            _ => (key.x, key.w),
        };
    }
}

/// Las teclas que un tamaño añade a una forma.
pub(super) fn added(size: Size, shape: Preset, comma: bool) -> Vec<Extra> {
    match size {
        Size::S65 => compact(false),
        Size::S75 => compact(true),
        Size::Tkl => tenkeyless(),
        Size::Full => {
            let pad = numpad(shape, comma);
            tenkeyless().into_iter().chain(pad).collect()
        }
        Size::S60 => Vec::new(),
    }
}

/// Las flechas y la columna de la derecha del 65 y, en el 75, la fila de
/// funciones: entonces Supr sube a ella y su sitio es el de Inicio.
fn compact(functions: bool) -> Vec<Extra> {
    let mut keys = Vec::new();
    let top = if functions { "HOME" } else { "DEL" };
    if functions {
        keys.push(Extra::new("F00", 0.5, -0.5, "Esc"));
        for number in 1..=12 {
            let label = format!("F{number}");
            let id = format!("F{number:02}");
            keys.push(Extra::new(&id, 0.5 + f64::from(number), -0.5, &label));
        }
        keys.push(Extra::new("PSCR", 13.5, -0.5, "Impr"));
        keys.push(Extra::new("INS", 14.5, -0.5, "Insert"));
        keys.push(Extra::new("DEL", 15.5, -0.5, "Supr"));
    }
    let label = if functions { "Inicio" } else { "Supr" };
    for (id, x, y, label) in [
        (top, 15.5, 0.5, label),
        ("PGUP", 15.5, 1.5, "Re Pág"),
        ("PGDN", 15.5, 2.5, "Av Pág"),
        ("END", 15.5, 3.5, "Fin"),
        ("UP", 14.5, 3.5, "↑"),
        ("LEFT", 13.5, 4.5, "←"),
        ("DOWN", 14.5, 4.5, "↓"),
        ("RGHT", 15.5, 4.5, "→"),
    ] {
        keys.push(Extra::new(id, x, y, label));
    }
    keys
}

/// El teclado numérico, en las columnas 19 a 22.
fn numpad(shape: Preset, comma: bool) -> Vec<Extra> {
    let abnt2 = shape == Preset::Abnt2;
    let written = |id: &str, x: f64, y: f64, text: &str, finger| Extra {
        legend: Legend::Text(text.to_owned()),
        finger: Some(finger),
        ..Extra::new(id, x, y, "")
    };
    let (index, middle, ring, little) = (Finger::Ri, Finger::Rm, Finger::Rr, Finger::Rp);
    let mut keys = vec![
        Extra {
            finger: Some(index),
            ..Extra::new("NUMLCK", 19.0, 0.5, "Bloq Num")
        },
        written("NUMDIV", 20.0, 0.5, "/", middle),
        written("NUMMUL", 21.0, 0.5, "*", ring),
        written("NUMSUB", 22.0, 0.5, "-", little),
    ];
    for (first, y) in [(7, 1.5), (4, 2.5), (1, 3.5)] {
        for (at, (x, finger)) in [(19.0, index), (20.0, middle), (21.0, ring)]
            .into_iter()
            .enumerate()
        {
            let digit = (first + at).to_string();
            keys.push(written(&format!("NUM{digit}"), x, y, &digit, finger));
        }
    }
    keys.push(written("NUM0", 19.5, 4.5, "0", Finger::Rt).sized(2.0, 1.0));
    let decimal = if comma { "," } else { "." };
    keys.push(written("NUMDEC", 21.0, 4.5, decimal, ring));
    // En ABNT2 el `+` es de una tecla y deja sitio al separador.
    if abnt2 {
        keys.push(written("NUMADD", 22.0, 1.5, "+", little));
        keys.push(written("NUMSEP", 22.0, 2.5, ".", little));
    } else {
        keys.push(written("NUMADD", 22.0, 2.0, "+", little).sized(1.0, 2.0));
    }
    let enter = Extra {
        legend: Legend::Function(Function::Enter),
        finger: Some(little),
        ..Extra::new("NUMENT", 22.0, 4.0, "")
    };
    keys.push(enter.sized(1.0, 2.0));
    keys
}

/// La fila de funciones, la navegación y las flechas.
fn tenkeyless() -> Vec<Extra> {
    let mut keys = vec![Extra::new("F00", 0.5, -0.75, "Esc")];
    // De cuatro en cuatro, con medio hueco entre grupos.
    for (at, x) in [
        2.5, 3.5, 4.5, 5.5, 7.0, 8.0, 9.0, 10.0, 11.5, 12.5, 13.5, 14.5,
    ]
    .into_iter()
    .enumerate()
    {
        let number = at + 1;
        keys.push(Extra::new(
            &format!("F{number:02}"),
            x,
            -0.75,
            &format!("F{number}"),
        ));
    }
    for (id, x, y, label) in [
        ("PSCR", 15.75, -0.75, "Impr"),
        ("SLCK", 16.75, -0.75, "Bloq Despl"),
        ("PAUS", 17.75, -0.75, "Pausa"),
        ("INS", 15.75, 0.5, "Insert"),
        ("HOME", 16.75, 0.5, "Inicio"),
        ("PGUP", 17.75, 0.5, "Re Pág"),
        ("DEL", 15.75, 1.5, "Supr"),
        ("END", 16.75, 1.5, "Fin"),
        ("PGDN", 17.75, 1.5, "Av Pág"),
        ("UP", 16.75, 3.5, "↑"),
        ("LEFT", 15.75, 4.5, "←"),
        ("DOWN", 16.75, 4.5, "↓"),
        ("RGHT", 17.75, 4.5, "→"),
    ] {
        keys.push(Extra::new(id, x, y, label));
    }
    keys
}
