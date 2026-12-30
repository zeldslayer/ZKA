//! U13-D, punto 7: la letra elegida queda en `preferencias.json`.

mod common;

use common::session;
use zka_editor::{Font, Session};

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
