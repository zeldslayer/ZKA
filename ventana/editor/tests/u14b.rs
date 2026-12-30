//! U14-B en la ventana: el esfuerzo en las cifras, las opciones y «Ver todas». Los
//! valores salen de §8 del encargo.

mod common;

use common::{iso, session, Folder};
use zka_core::corpus::Profile;
use zka_core::import::Limits;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;
use zka_editor::{Edit, Font, Level, LoadScope, Results, Session, Target, TargetKind};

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

/// `be`: 6,4921 de teclas y 1 de parejas (LSB) en dos grafemas.
#[test]
fn the_short_list_has_the_effort_after_travel() {
    let (session, _home) = ready("u14b-cifra", "be");
    let results = session.results();
    let ids: Vec<&str> = results.main.iter().map(|figure| figure.id).collect();
    assert_eq!(ids[9..], ["travel", "effort"]);
    assert_eq!(value(&results, "effort"), said("3,75 /car.", "0"));
    let figure = results.main.last().unwrap();
    assert_eq!(figure.name, "Esfuerzo");
    assert_eq!(
        figure.sentence,
        "Esfuerzo por carácter con el perfil «Equilibrado»: el peso de cada dedo por lo que la \
         tecla se aparta de su reposo, más los castigos de las parejas seguidas. Es un modelo \
         con pesos elegidos, no una medida: solo se comparan cifras del mismo perfil."
    );
}

/// Con «Solo distancia», `be` son 4,8336 en dos grafemas; con la `b` en la tecla
/// de la `g`, 4,0308. «vs. al abrir» compara con el mismo perfil.
#[test]
fn the_chosen_profile_counts_and_is_compared_with_itself() {
    let (mut session, _home) = ready("u14b-perfil", "be");
    session.use_profile("distance").unwrap();
    session.wait();
    assert_eq!(value(&session.results(), "effort"), said("2,42 /car.", "0"));
    let swap = Edit::Swap {
        one: "B05".to_owned(),
        other: "C05".to_owned(),
        layer: None,
        only: None,
    };
    session.edit(swap).unwrap();
    session.wait();
    let results = session.results();
    assert_eq!(value(&results, "effort"), said("2,02 /car.", "−0,40"));
    assert!(results
        .main
        .last()
        .unwrap()
        .sentence
        .contains("«Solo distancia»"));
}

/// El perfil elegido queda en `preferencias.json`, junto a la letra; si ya no
/// está, «Equilibrado» y se avisa.
#[test]
fn the_chosen_profile_is_remembered_and_a_missing_one_is_said() {
    let (mut session, home) = session("u14b-recordado");
    session.use_profile("light").unwrap();
    session.set_font(Font::Segoe);
    let again = Session::new(home.0.clone());
    assert_eq!(again.profiles().chosen, "light");
    assert_eq!(again.font(), Font::Segoe);

    let written = r#"{"letra":"segoe","esfuerzo":"El mío"}"#;
    std::fs::write(home.join("preferencias.json"), written).unwrap();
    let mut gone = Session::new(home.0.clone());
    assert_eq!(gone.profiles().chosen, "balanced");
    gone.start();
    let view = gone.view(None, Level::Plain, LoadScope::All);
    assert_eq!(
        view.warning.as_deref(),
        Some("Se usa el perfil «Equilibrado»: no hay ningún perfil: El mío.")
    );
    assert_eq!(
        gone.use_profile("Otro").unwrap_err().message,
        "no hay ningún perfil: Otro"
    );
}

/// Los de fábrica y los propios, con lo que se dice de ellos.
#[test]
fn the_options_list_factory_and_own_profiles() {
    let (session, home) = session("u14b-lista");
    let store = zka_core::effort::Store::new(&home.0);
    let own = zka_core::effort::Profile {
        name: "Mío".to_owned(),
        ..Default::default()
    };
    store.create(&own).unwrap();
    std::fs::write(store.folder().join("roto.json"), "{").unwrap();
    let found = session.profiles();
    let factory: Vec<_> = found
        .factory
        .iter()
        .map(|it| (&*it.id, &*it.name))
        .collect();
    assert_eq!(
        factory,
        [
            ("balanced", "Equilibrado"),
            ("light", "Suave"),
            ("strength", "Fuerza"),
            ("distance", "Solo distancia"),
        ]
    );
    let names: Vec<_> = found.own.iter().map(|it| &*it.id).collect();
    assert_eq!(names, ["Mío"]);
    assert_eq!(found.damaged.len(), 1);
    assert!(
        found.damaged[0].starts_with("No se puede usar un perfil: "),
        "{}",
        found.damaged[0]
    );
    assert!(
        found.about.starts_with("Factores y tabla"),
        "{}",
        found.about
    );
    assert!(found
        .about
        .ends_with("solo se comparan cifras del mismo perfil."));
}

/// En «Ver todas» el esfuerzo va tras el recorrido, y la carga objetivo si el
/// perfil la lleva.
#[test]
fn the_full_view_has_the_effort_after_travel() {
    let (mut session, home) = ready("u14b-todas", "be");
    let ids = |session: &mut Session| {
        session.show_all(true);
        session.wait();
        let results = session.results();
        assert!(results.sections_current);
        results.sections.iter().map(|it| it.id).collect::<Vec<_>>()
    };
    let found = ids(&mut session);
    assert_eq!(
        found[2..7],
        [
            "travel",
            "effort",
            "effort_pairs",
            "effort_profiles",
            "rows"
        ]
    );
    let store = zka_core::effort::Store::new(&home.0);
    let mut own = zka_core::effort::Profile {
        name: "Con objetivo".to_owned(),
        ..Default::default()
    };
    own.set(
        "target",
        &["0", "0", "0", "50", "0", "50", "0", "0", "0", "0"],
    )
    .unwrap();
    store.create(&own).unwrap();
    session.use_profile("Con objetivo").unwrap();
    let found = ids(&mut session);
    assert_eq!(found[5..8], ["effort_profiles", "target", "rows"]);
}
