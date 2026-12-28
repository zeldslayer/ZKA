//! Los sitios de una tecla (U11): cada uno de sus cuatro niveles.

/// Un nivel: lo que se escribe solo, con Shift, con AltGr o con los dos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    /// Sin mantener nada.
    Plain,
    /// Con Shift.
    Shift,
    /// Con AltGr.
    AltGr,
    /// Con Shift y AltGr.
    ShiftAltGr,
}

impl Level {
    /// Los cuatro, en su orden.
    pub const ALL: [Self; 4] = [Self::Plain, Self::Shift, Self::AltGr, Self::ShiftAltGr];

    /// `plain`, `shift`, `altgr` o `shift-altgr`.
    pub fn name(self) -> &'static str {
        ["plain", "shift", "altgr", "shift-altgr"][self as usize]
    }

    /// El de ese nombre.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.name() == name)
    }
}

/// Un sitio: una capa y un nivel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot<'a> {
    /// `None` es la capa base.
    pub layer: Option<&'a str>,
    /// El nivel.
    pub level: Level,
}

impl<'a> Slot<'a> {
    /// `base`/`plain`.
    pub const PLAIN: Slot<'static> = Slot::base(Level::Plain);

    /// Un nivel de la capa base.
    pub const fn base(level: Level) -> Slot<'static> {
        Slot { layer: None, level }
    }

    /// Un nivel de una capa con nombre.
    pub const fn on(layer: &'a str, level: Level) -> Self {
        Slot {
            layer: Some(layer),
            level,
        }
    }
}
