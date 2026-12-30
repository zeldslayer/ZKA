//! U13-D, punto 7: la letra elegida queda en `preferencias.json`.

mod common;

use common::{iso, session, Folder};
use zka_editor::{Font, Level, LoadScope, Session};

#[test]
fn the_font_is_remembered_and_forgetting_the_recent_keeps_it() {
    let (mut session, home) = session("letra");
    assert_eq!(session.font(), Font::Noto);
    session.set_font(Font::Segoe);
    assert_eq!(home.files(), ["preferencias.json"]);
    session.forget_recent();
    assert_eq!(Session::new(home.0.clone()).font(), Font::Segoe);
}

#[test]
fn a_missing_broken_or_strange_file_means_noto() {
    let (session, home) = session("letra-rota");
    for written in ["", "{", "[]", "{\"letra\":\"comic\"}", "{\"letra\":3}"] {
        std::fs::write(home.join("preferencias.json"), written).unwrap();
        assert_eq!(session.font(), Font::Noto, "{written}");
    }
}

#[test]
fn a_font_that_cannot_be_saved_is_said() {
    let folder = Folder::new("letra-sin-carpeta");
    let file = folder.join("ocupado");
    std::fs::write(&file, "").unwrap();
    let mut session = Session::new(file);
    session.open(iso()).unwrap();
    let warning = |session: &Session| session.view(None, Level::Plain, LoadScope::All).warning;
    assert_eq!(warning(&session), None);
    session.set_font(Font::Segoe);
    assert_eq!(
        warning(&session).as_deref(),
        Some("No se ha podido guardar la letra elegida: al volver a abrir saldrá Noto Sans.")
    );
}

#[test]
fn a_saved_font_says_nothing() {
    let (mut session, _home) = session("letra-guardada");
    session.open(iso()).unwrap();
    session.set_font(Font::Segoe);
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(view.warning, None);
}

#[test]
fn a_file_with_a_byte_order_mark_is_read() {
    let (session, home) = session("letra-bom");
    let written = "\u{feff}{\"letra\":\"segoe\"}";
    std::fs::write(home.join("preferencias.json"), written).unwrap();
    assert_eq!(session.font(), Font::Segoe);
}
