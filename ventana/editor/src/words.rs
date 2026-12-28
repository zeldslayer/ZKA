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
