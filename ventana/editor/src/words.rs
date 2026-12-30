//! Las frases propias de la ventana. Lo demás lo dice `presentation`.

use zka_core::presentation::number::Format;
use zka_core::presentation::{Lang, Writer};

/// La ventana está en español (Q123).
pub(crate) const LANG: Lang = Lang::Es;

/// Cómo escribe las cifras: como `zka` sin más opciones.
pub(crate) const WRITER: Writer = Writer {
    lang: LANG,
    format: Format {
        decimals: 2,
        separator: ',',
    },
};

/// Cómo se llama un nivel en la ventana (`textos/es.ts`).
pub(crate) fn level_name(level: zka_core::keyboard::Level) -> &'static str {
    use zka_core::keyboard::Level;
    match level {
        Level::Plain => "Normal",
        Level::Shift => "Shift",
        Level::AltGr => "AltGr",
        Level::ShiftAltGr => "Shift + AltGr",
    }
}
