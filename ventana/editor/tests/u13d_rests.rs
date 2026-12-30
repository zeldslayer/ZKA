//! U13-D, punto 4: cada tecla dice qué dedos reposan en ella.

mod common;

use common::{iso, key, session};
use zka_editor::{chooser, Level, LoadScope};

#[test]
fn each_key_says_which_fingers_rest_on_it() {
    let (mut session, _home) = session("reposos");
    session.open(iso()).unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(key(&view, "C01").rests, ["LP"]);
    assert_eq!(key(&view, "A03").rests, ["LT", "RT"]);
    assert!(key(&view, "D01").rests.is_empty());
    // También en el dibujo previo de «Nuevo teclado».
    let preview = chooser(None, None, "").preview;
    let found = preview.keys.iter().find(|k| k.id == "C07").unwrap();
    assert_eq!(found.rests, ["RI"]);
}
