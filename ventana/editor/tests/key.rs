//! La tecla elegida.

mod common;

use common::{iso, session};
use zka_editor::{Edit, Level, LevelOrigin, ProblemKind};

#[test]
fn the_chosen_key_tells_its_four_levels_finger_and_repeats() {
    let (mut session, _home) = session("tecla");
    session.open(iso()).unwrap();
    // `zka keyboard show` de un ISO: C01 es «a A», sin AltGr.
    let detail = session.key("C01", None).unwrap();
    let levels: Vec<(&str, &str, LevelOrigin)> = detail
        .levels
        .iter()
        .map(|level| (level.level, level.label.as_str(), level.origin))
        .collect();
    assert_eq!(
        levels,
        [
            ("plain", "a", LevelOrigin::Explicit),
            ("shift", "A", LevelOrigin::Implicit),
            ("altgr", "", LevelOrigin::Empty),
            ("shift-altgr", "", LevelOrigin::Empty),
        ]
    );
    assert_eq!(detail.finger.unwrap().code, "LP");
    assert_eq!(detail.rests, ["LP"]);
    assert!(!detail.shared_thumb && detail.repeated.is_empty());

    for edit in [
        Edit::Clear {
            key: "C01".into(),
            layer: None,
            level: Level::Shift,
        },
        Edit::SetText {
            key: "C10".into(),
            layer: None,
            level: Level::Plain,
            text: "a".into(),
        },
    ] {
        session.edit(edit).unwrap();
    }
    let detail = session.key("C01", None).unwrap();
    assert_eq!(detail.levels[1].origin, LevelOrigin::Silenced);
    assert_eq!(detail.repeated, ["«a» está en 2 teclas: C01 y C10."]);
    let problem = session.key("Z99", None).unwrap_err();
    assert_eq!(problem.kind, ProblemKind::Refused);
    assert_eq!(problem.message, "no hay ninguna tecla: Z99");
}
