//! Los tamaños: lo que se añade al bloque principal, con centros en `u`.

use super::{Finger, Key};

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
    pub label: String,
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
            label: label.to_owned(),
            finger: None,
        }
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

/// Las teclas que un tamaño añade.
pub(super) fn added(size: Size) -> Vec<Extra> {
    match size {
        Size::Tkl => tenkeyless(),
        _ => Vec::new(),
    }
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
