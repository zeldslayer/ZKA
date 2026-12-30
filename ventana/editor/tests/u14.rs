//! U14-A en la ventana: el umbral de LSB, las tres cifras nuevas y el aviso de
//! reposo. Las cifras esperadas salen de las del encargo.

mod common;

use common::{iso, session, Folder};
use zka_core::corpus::Profile;
use zka_core::import::Limits;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;
use zka_editor::{Edit, Finger, Options, Results, Session, Target, TargetKind};

fn corpus(text: &str) -> CorpusProfile {
    let skip = Family::Skipgrams(std::num::NonZeroUsize::MIN);
    let configuration = Configuration {
        processing: Profile::default(),
        families: vec![Family::Unigrams, Family::Bigrams, Family::Trigrams, skip],
    };
    let limits = Limits {
        max_grapheme_bytes: 65_536,
        max_entries: 20_000_000,
    };
    let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
    builder.add_text(&[text]).unwrap().finish()
}

/// Con el ISO y un corpus `c` de ese texto, ya calculado.
fn ready(name: &str, written: &str) -> (Session, Folder) {
    let (mut session, home) = session(name);
    session.open(iso()).unwrap();
    let path = home.join("p.zka");
    let mut store = Store::create(&path).unwrap();
    store.publish("c", &corpus(written)).unwrap();
    drop(store);
    session.open_project(path).unwrap();
    session.choose(Some(Target::new(TargetKind::Corpus, "c", 1)));
    session.wait();
    (session, home)
}

fn value(results: &Results, id: &str) -> (String, Option<String>) {
    let figure = results.main.iter().find(|figure| figure.id == id);
    let figure = figure.unwrap_or_else(|| panic!("{id}"));
    (figure.value.clone(), figure.delta.clone())
}

fn said(value: &str, delta: &str) -> (String, Option<String>) {
    (value.to_owned(), Some(delta.to_owned()))
}

fn options(written: &str) -> Result<Options, serde_json::Error> {
    serde_json::from_str(written)
}

/// El umbral llega en centésimas de `u`.
#[test]
fn the_lsb_threshold_is_an_option_of_the_calculation() {
    let (mut session, _home) = ready("u14-umbral", "be");
    assert_eq!(value(&session.results(), "lsb"), said("100,00 %", "0 pp"));
    session.set_options(options(r#"{"lsb":200}"#).unwrap());
    session.wait();
    assert_eq!(value(&session.results(), "lsb"), said("0 %", "0 pp"));
    assert_eq!(options("{}").unwrap(), Options::default());
    assert_eq!(options(r#"{"lsb":100}"#).unwrap(), Options::default());
    for refused in [r#"{"lsb":24}"#, r#"{"lsb":301}"#, r#"{"lsb":1.5}"#] {
        assert!(options(refused).is_err(), "{refused}");
    }
}

/// Tras Redirects van LSB, tijeras de 2 filas y recorrido, cuya diferencia va
/// en `u`. `be`: 5,6671039 u en dos grafemas; con la `b` en la tecla de la `g`,
/// 4,0615528.
#[test]
fn the_short_list_has_lsb_two_row_scissors_and_travel() {
    let (mut session, _home) = ready("u14-cifras", "be");
    let results = session.results();
    let ids: Vec<&str> = results.main.iter().map(|figure| figure.id).collect();
    assert_eq!(ids[6..10], ["redirect", "lsb", "scissors_two", "travel"]);
    assert_eq!(value(&results, "scissors_two"), said("100,00 %", "0 pp"));
    assert_eq!(value(&results, "travel"), said("2,83 u/car.", "0 u"));
    let swap = Edit::Swap {
        one: "B05".to_owned(),
        other: "C05".to_owned(),
        layer: None,
        only: None,
    };
    session.edit(swap).unwrap();
    session.wait();
    let results = session.results();
    assert_eq!(value(&results, "scissors_two"), said("0 %", "−100,00 pp"));
    assert_eq!(value(&results, "travel"), said("2,03 u/car.", "−0,80 u"));
}

/// Cada reposo solo se mueve; cambiar el dedo de su tecla sí deja sin él, y se
/// avisa.
#[test]
fn a_finger_left_without_rest_is_warned_and_nothing_is_shown_as_zero() {
    let (mut session, _home) = ready("u14-aviso", "de");
    assert_eq!(session.results().warning, None);
    let give = Edit::SetFinger {
        key: "C03".to_owned(),
        finger: Some(Finger::Lr),
        rest: false,
        shared: false,
    };
    session.edit(give).unwrap();
    session.wait();
    let results = session.results();
    assert_eq!(
        results.warning.as_deref(),
        Some(
            "El medio izquierdo no tiene reposo: márcalo en una de sus teclas. Sin él no hay \
             recorrido, LSB, tijeras ni filas."
        )
    );
    for id in ["lsb", "scissors_two", "travel"] {
        let unavailable = ("no disponible".to_owned(), None);
        assert_eq!(value(&results, id), unavailable, "{id}");
    }
}

/// La ayuda de «LSB» dice el umbral elegido.
#[test]
fn the_lsb_help_says_the_chosen_threshold() {
    let (mut session, _home) = ready("u14-ayuda", "be");
    let help = |results: Results| {
        let figure = results.main.into_iter().find(|figure| figure.id == "lsb");
        figure.expect("lsb").sentence
    };
    assert!(help(session.results()).ends_with(" Desde 1 u."));
    session.set_options(options(r#"{"lsb":125}"#).unwrap());
    session.wait();
    assert!(help(session.results()).ends_with(" Desde 1,25 u."));
}
