//! U13-C, correcciones 1: cuándo un repetido es nuevo.

mod common;

use common::session;
use zka_core::keyboard::{Fingering, Letters, Preset, Size};
use zka_editor::{Edit, KeyView, LegendKind, Level, LoadScope, Origin, Session};

/// Todo lo que el catálogo deja construir.
fn combinations() -> Vec<(Preset, Size, Letters)> {
    let mut all = Vec::new();
    for preset in Preset::ALL {
        for &size in preset.sizes() {
            for letters in Letters::ALL {
                if letters.shapes().contains(&preset) {
                    all.push((preset, size, letters));
                }
            }
        }
    }
    all
}

fn open(session: &mut Session, (preset, size, letters): (Preset, Size, Letters)) {
    let origin = Origin::Preset {
        preset,
        size,
        letters,
        fingering: Fingering::Traditional,
    };
    session.open(origin).unwrap();
}

fn said((preset, size, letters): (Preset, Size, Letters)) -> String {
    format!("{} {} {}", preset.name(), size.name(), letters.name())
}

/// Los grafemas que la sesión da por repetidos por quien edita.
fn new_repeats(session: &Session) -> Vec<String> {
    let view = session.view(None, Level::Plain, LoadScope::All);
    let new = view.repeated.into_iter().filter(|repeat| repeat.new);
    new.map(|repeat| repeat.grapheme).collect()
}

/// Encargo U13-C, correcciones 1: ningún teclado recién creado enseña la señal
/// fuerte.
#[test]
fn no_keyboard_just_created_has_new_repeats() {
    let (mut session, _home) = session("u13c-recien");
    let mut found = Vec::new();
    for combination in combinations() {
        open(&mut session, combination);
        let new = new_repeats(&session);
        let marked = session.view(None, Level::Plain, LoadScope::All).keys;
        let marked = marked.iter().any(|key| key.repeated.is_some_and(|r| r.new));
        if !new.is_empty() || marked {
            found.push(format!("{}: {}", said(combination), new.join(" ")));
        }
    }
    assert!(found.is_empty(), "{}\n{}", found.len(), found.join("\n"));
}

/// Comparar con las 35 distribuciones no se repite en cada edición. El tope es
/// holgado: sin guardarlas, cada vista tarda varias veces más.
#[test]
fn editing_does_not_get_slow() {
    let (mut session, _home) = session("u13c-rapido");
    open(&mut session, (Preset::Iso, Size::Full, Letters::Spanish));
    session.view(None, Level::Plain, LoadScope::All);
    let started = std::time::Instant::now();
    for _ in 0..20 {
        session.edit(swap("C01", "C02")).unwrap();
        session.view(None, Level::Plain, LoadScope::All);
        session.key("C01", None).unwrap();
    }
    let taken = started.elapsed();
    assert!(taken.as_millis() < 1500, "{taken:?}");
}

fn swap(one: &str, other: &str) -> Edit {
    Edit::Swap {
        one: one.to_owned(),
        other: other.to_owned(),
        layer: None,
        only: None,
    }
}

/// Copia la primera letra de la base sobre la segunda tecla con letra; sin
/// letras, pone la misma en dos teclas. Devuelve la repetida.
fn repeat_a_letter(session: &mut Session) -> String {
    let view = session.view(None, Level::Plain, LoadScope::All);
    let letter =
        |key: &&KeyView| key.kind == LegendKind::Text && key.label.chars().all(char::is_alphabetic);
    let mut letters = view.keys.iter().filter(letter);
    let (text, targets) = match (letters.next(), letters.next()) {
        (Some(one), Some(other)) => (one.label.clone(), vec![other.id.clone()]),
        _ => {
            let empty = view.keys.iter().filter(|key| key.label.is_empty());
            let two = empty.take(2).map(|key| key.id.clone()).collect();
            ("q".to_owned(), two)
        }
    };
    for key in targets {
        let edit = Edit::SetText {
            key,
            layer: None,
            level: Level::Plain,
            text: text.clone(),
        };
        session.edit(edit).unwrap();
    }
    text
}

/// Encargo U13-C, correcciones 1: repetir a mano una letra enseña la señal.
#[test]
fn a_letter_repeated_by_hand_is_new_in_every_combination() {
    let (mut session, _home) = session("u13c-a-mano");
    let mut missed = Vec::new();
    for combination in combinations() {
        open(&mut session, combination);
        let letter = repeat_a_letter(&mut session);
        if !new_repeats(&session).contains(&letter) {
            missed.push(format!("{}: {letter}", said(combination)));
        }
    }
    assert!(missed.is_empty(), "{}\n{}", missed.len(), missed.join("\n"));
}

#[test]
fn it_is_still_new_after_saving_closing_and_opening() {
    let (mut first, home) = session("u13c-reabrir");
    open(&mut first, (Preset::Ergodox, Size::S60, Letters::Maltron));
    let letter = repeat_a_letter(&mut first);
    let path = home.join("mio.json");
    first.save_as(path.clone(), false).unwrap();
    drop(first);
    let (mut second, _other) = session("u13c-reabierto");
    second.open(Origin::File(path)).unwrap();
    assert_eq!(new_repeats(&second), [letter]);
}
