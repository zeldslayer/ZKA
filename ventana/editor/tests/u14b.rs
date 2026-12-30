//! U14-B en la ventana: el esfuerzo en las cifras, las opciones y «Ver todas». Los
//! valores salen de §8 del encargo.

mod common;

use common::{iso, key, session, Folder};
use zka_core::corpus::Profile;
use zka_core::import::Limits;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;
use zka_editor::{
    Draft, Edit, Export, Font, Level, LoadScope, ProblemKind, Results, Session, Target, TargetKind,
};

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
        "Esfuerzo por carácter con el perfil «Equilibrado»: el peso del dedo, que crece \
         con lo que la tecla se aparta de su reposo, y los castigos de dos teclas distintas seguidas; los \
         pulgares no cuentan como contiguos. Es un modelo con pesos elegidos, no una medida: \
         solo se comparan cifras del mismo perfil."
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

/// Cada tecla lleva su esfuerzo, sin proyecto y en cualquier capa: §8, con dos
/// decimales. La escala va de lo menor a lo mayor de las que escriben.
#[test]
fn each_key_carries_its_effort_without_a_project() {
    let (mut session, _home) = session("u14b-vista");
    session.open(iso()).unwrap();
    let view = session.view(None, Level::Shift, LoadScope::All);
    let said = |id: &str| key(&view, id).effort.as_ref().unwrap().text.clone();
    // f g e a p b z
    let ids = ["C04", "C05", "D03", "C01", "D10", "B05", "B01"];
    assert_eq!(
        ids.map(said),
        ["1,00", "3,00", "2,33", "1,60", "3,39", "4,16", "3,86"]
    );
    assert_eq!(view.effort_scale.len(), 9);
    let efforts: Vec<_> = view
        .keys
        .iter()
        .filter_map(|it| it.effort.as_ref())
        .collect();
    let least = efforts.iter().find(|it| it.heat == 0.0).unwrap();
    assert_eq!(view.effort_scale[0], least.text);
    // La que más, de las que escriben: º. Ctrl y Enter pasan de ella.
    let load = |id: &str| key(&view, id).effort.clone().unwrap();
    assert_eq!(load("E00").heat, 1.0);
    assert_eq!(view.effort_scale[8], format!("{} o más", load("E00").text));
    assert_eq!(load("A07").heat, 1.0);
    assert!(load("C04").heat < load("B05").heat && load("B05").heat < 1.0);
    assert!(efforts.iter().all(|it| (0.0..=1.0).contains(&it.heat)));
    assert_eq!(
        view.effort_title,
        "Esfuerzo de pulsar cada tecla con el perfil «Equilibrado», de lo menor a lo mayor de \
         las que escriben"
    );
    assert_eq!(view.effort_missing, None);

    session.use_profile("distance").unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(key(&view, "D03").effort.as_ref().unwrap().text, "2,03");
}

/// Sin dedo, o con un dedo sin reposo, la tecla va sin cifra y se dice.
#[test]
fn a_key_without_finger_or_rest_has_no_effort_and_it_is_said() {
    let (mut session, _home) = session("u14b-sin");
    session.open(iso()).unwrap();
    let free = Edit::SetFinger {
        key: "B05".to_owned(),
        finger: None,
        rest: false,
        shared: false,
    };
    session.edit(free).unwrap();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(key(&view, "B05").effort, None);
    assert!(key(&view, "C04").effort.is_some());
    assert_eq!(
        view.effort_missing.as_deref(),
        Some("Sin cifra, las teclas sin dedo o cuyo dedo no tiene reposo.")
    );
}

/// La imagen exportada lleva lo que se ve: las cifras de las teclas, su escala y
/// de qué perfil son.
#[test]
fn the_effort_image_is_exported_with_its_scale_and_profile() {
    let (mut session, home) = session("u14b-imagen");
    session.open(iso()).unwrap();
    let drawn = session.svg_effort(None).unwrap();
    assert!(drawn.contains(">3,39</text>"), "{drawn}");
    assert!(drawn.contains("con el perfil «Equilibrado»"));
    let path = home.join("e.svg");
    session
        .export(path.clone(), Export::EffortSvg { layer: None }, false)
        .unwrap();
    assert_eq!(std::fs::read_to_string(path).unwrap(), drawn);
}

/// La ficha de un perfil: sus valores escritos y de dónde sale; los de fábrica
/// no se editan.
#[test]
fn the_sheet_of_a_profile_has_its_values_and_origin() {
    let (session, _home) = session("u14b-ficha");
    let sheet = session.profile_sheet("balanced").unwrap();
    assert_eq!((&*sheet.id, &*sheet.name), ("balanced", "Equilibrado"));
    assert!(sheet.factory && sheet.in_use);
    assert!(sheet.about.starts_with("Factores y tabla"));
    assert_eq!(sheet.draft.formula, "straight");
    let value = |key: &str| sheet.draft.values[key].as_str();
    let keys = ["LP", "LR", "LM", "LI", "LT", "RP", "side", "lsb"];
    assert_eq!(
        keys.map(value),
        ["1,6", "1,3", "1,1", "1", "1", "1,6", "2", "1"]
    );
    assert_eq!(value("same_finger.two"), "4");
    assert!(!sheet.draft.values.contains_key("target.LP"));
    let formulas: Vec<_> = sheet
        .formulas
        .iter()
        .map(|it| (&*it.id, &*it.name))
        .collect();
    assert_eq!(
        formulas,
        [
            ("sum", "suma"),
            ("straight", "línea recta"),
            ("log", "logarítmica")
        ]
    );
    assert_eq!(
        session.profile_sheet("Nada").unwrap_err().message,
        "no hay ningún perfil: Nada"
    );
}

/// Con un perfil propio, `name`, copiado de «Equilibrado».
fn with_own(home: &Folder, name: &str) {
    let own = zka_core::effort::Profile {
        name: name.to_owned(),
        ..Default::default()
    };
    zka_core::effort::Store::new(&home.0).create(&own).unwrap();
}

fn set(draft: &mut Draft, key: &str, value: &str) {
    draft.values.insert(key.to_owned(), value.to_owned());
}

/// Un valor que no vale se dice en su casilla y no deja guardar; se admite
/// punto o coma.
#[test]
fn a_value_that_does_not_count_is_said_by_its_key_and_nothing_is_saved() {
    let (mut session, home) = session("u14b-casillas");
    with_own(&home, "Mío");
    let mut draft = session.profile_sheet("Mío").unwrap().draft;
    set(&mut draft, "LP", "11");
    set(&mut draft, "up", "1.5");
    set(&mut draft, "side", "1,25");
    set(&mut draft, "lsb", "");
    for finger in ["LP", "LR", "LM", "LI", "LT", "RT", "RI", "RM", "RR", "RP"] {
        set(&mut draft, &format!("target.{finger}"), "10");
    }
    set(&mut draft, "target.LP", "200");
    let checked = session.check_profile("Mío", &draft).unwrap();
    let errors: Vec<_> = checked.errors.iter().map(|(k, v)| (&**k, &**v)).collect();
    let weight = "va de 0 a 10, con dos decimales como mucho";
    assert_eq!(
        errors,
        [
            ("LP", weight),
            ("lsb", weight),
            ("target.LP", "va de 0 a 100, con dos decimales como mucho"),
        ]
    );
    assert!(session.save_profile("Mío", &draft).is_err());
    assert_eq!(
        session.profile_sheet("Mío").unwrap().draft.values["up"],
        "1"
    );

    set(&mut draft, "LP", "2");
    set(&mut draft, "lsb", "1");
    set(&mut draft, "target.LP", "5");
    let checked = session.check_profile("Mío", &draft).unwrap();
    assert_eq!(
        checked.errors.get("target").map(String::as_str),
        Some("los diez objetivos suman 95,00, no 100")
    );
    set(&mut draft, "target.LP", "10");
    assert!(session
        .check_profile("Mío", &draft)
        .unwrap()
        .errors
        .is_empty());
    session.save_profile("Mío", &draft).unwrap();
    let saved = session.profile_sheet("Mío").unwrap().draft;
    assert_eq!((&*saved.values["up"], &*saved.values["LP"]), ("1,5", "2"));
    assert_eq!(saved.values["target.RP"], "10");
    // Sin las casillas del objetivo, sin objetivo.
    let mut draft = saved;
    draft.values.retain(|key, _| !key.starts_with("target."));
    session.save_profile("Mío", &draft).unwrap();
    let saved = session.profile_sheet("Mío").unwrap().draft;
    assert!(!saved.values.contains_key("target.LP"));
    let factory = session.profile_sheet("light").unwrap().draft;
    assert_eq!(
        session.save_profile("light", &factory).unwrap_err().message,
        "Suave es de fábrica y no se modifica"
    );
}

/// Guardar el perfil en uso recalcula.
#[test]
fn saving_the_profile_in_use_recomputes() {
    let (mut session, home) = ready("u14b-recalcula", "be");
    with_own(&home, "Mío");
    session.use_profile("Mío").unwrap();
    session.wait();
    assert_eq!(value(&session.results(), "effort").0, "3,75 /car.");
    let mut draft = session.profile_sheet("Mío").unwrap().draft;
    set(&mut draft, "lsb", "0");
    session.save_profile("Mío", &draft).unwrap();
    session.wait();
    // Sin el castigo del LSB quedan las teclas: 6,4921 en dos grafemas.
    assert_eq!(value(&session.results(), "effort").0, "3,25 /car.");
}

/// La fórmula va con sus palabras y con un ejemplo de una tecla del teclado
/// abierto, con los valores escritos: `b` es 1 × (1 + √(1² + 3²)) = 4,16.
#[test]
fn the_formula_comes_in_words_with_an_example_from_the_open_keyboard() {
    let (mut session, _home) = session("u14b-ejemplo");
    let mut draft = session.profile_sheet("balanced").unwrap().draft;
    assert_eq!(
        session.check_profile("balanced", &draft).unwrap().example,
        None
    );
    session.open(iso()).unwrap();
    let checked = session.check_profile("balanced", &draft).unwrap();
    assert_eq!(
        checked.words,
        "peso del dedo × (1 + √(vertical² + lateral²))"
    );
    assert_eq!(
        checked.example.as_deref(),
        Some(
            "Con el teclado abierto, «b» (B05), índice izquierdo: peso 1,00, vertical 1,00 y \
             lateral 3,00. 1,00 × (1 + √(1,00² + 3,00²)) = 4,16."
        )
    );
    draft.formula = "sum".to_owned();
    set(&mut draft, "LI", "2");
    let checked = session.check_profile("balanced", &draft).unwrap();
    assert!(checked
        .example
        .unwrap()
        .ends_with("2,00 × (1 + 1,00 + 3,00) = 10,00."));
    draft.formula = "log".to_owned();
    let checked = session.check_profile("balanced", &draft).unwrap();
    assert!(checked.words.contains("log₂"));
    assert!(checked
        .example
        .unwrap()
        .contains("2,00 × (1 + log₂(1 + √(1,00² + 3,00²))) = "));
}

#[test]
fn profiles_are_copied_renamed_restored_and_deleted() {
    let (mut session, _home) = session("u14b-ordenes");
    assert_eq!(session.copy_profile("light", "Mío").unwrap(), "Mío");
    let taken = session.copy_profile("Mío", "suave").unwrap_err();
    assert_eq!(taken.message, "ya hay un perfil que se llama así: suave");
    let mut draft = session.profile_sheet("Mío").unwrap().draft;
    set(&mut draft, "LP", "3");
    for finger in ["LP", "LR", "LM", "LI", "LT", "RT", "RI", "RM", "RR", "RP"] {
        set(&mut draft, &format!("target.{finger}"), "10");
    }
    session.save_profile("Mío", &draft).unwrap();
    session.use_profile("Mío").unwrap();

    session.rename_profile("Mío", "Otro").unwrap();
    assert_eq!(session.profiles().chosen, "Otro");
    assert!(session.profile_sheet("Mío").is_err());

    // Restaurar devuelve los pesos de «Suave»; el objetivo se queda.
    session.reset_profile("Otro").unwrap();
    let restored = session.profile_sheet("Otro").unwrap();
    assert_eq!(restored.draft.values["LP"], "1,2");
    assert_eq!(restored.draft.values["target.LP"], "10");
    assert_eq!(restored.about, "Perfil tuyo, copiado de «Suave».");

    // Borrar el que está en uso vuelve a «Equilibrado» y lo avisa.
    let said = session.delete_profile("Otro").unwrap();
    assert_eq!(
        said,
        ["Se usa el perfil «Equilibrado»: «Otro» se ha borrado."]
    );
    assert_eq!(session.profiles().chosen, "balanced");
    assert!(session.profiles().own.is_empty());
    let gone = session.delete_profile("balanced").unwrap_err();
    assert_eq!(gone.message, "Equilibrado es de fábrica y no se modifica");
    session.copy_profile("balanced", "Aparte").unwrap();
    assert!(session.delete_profile("Aparte").unwrap().is_empty());
}

/// El recordado que ya no está se avisa una vez: la preferencia pasa a
/// «Equilibrado».
#[test]
fn a_missing_remembered_profile_is_said_only_once() {
    let (_, home) = session("u14b-una-vez");
    let written = r#"{"letra":"segoe","esfuerzo":"El mío"}"#;
    std::fs::write(home.join("preferencias.json"), written).unwrap();
    let mut first = Session::new(home.0.clone());
    first.start();
    assert!(first
        .view(None, Level::Plain, LoadScope::All)
        .warning
        .is_some());
    let mut again = Session::new(home.0.clone());
    again.start();
    let view = again.view(None, Level::Plain, LoadScope::All);
    assert_eq!(view.warning, None);
    assert_eq!(again.profiles().chosen, "balanced");
    assert_eq!(again.font(), Font::Segoe);
}

/// El perfil en uso cambia por fuera: al volver a leerlo se recalcula.
#[test]
fn the_profile_in_use_changed_outside_is_read_again() {
    let (mut session, home) = ready("u14b-por-fuera", "be");
    with_own(&home, "Mío");
    session.use_profile("Mío").unwrap();
    session.wait();
    assert_eq!(value(&session.results(), "effort").0, "3,75 /car.");
    assert!(session.reread_profile().is_empty());
    let store = zka_core::effort::Store::new(&home.0);
    let mut own = store.find("Mío").unwrap();
    own.set("lsb", &["0"]).unwrap();
    store.save(&own).unwrap();
    assert!(session.reread_profile().is_empty());
    session.wait();
    assert_eq!(value(&session.results(), "effort").0, "3,25 /car.");
}

/// Si ya no está o no vale, «Equilibrado», recordado, y se dice.
#[test]
fn the_profile_in_use_gone_or_damaged_outside_falls_back_and_says_it() {
    let (mut session, home) = ready("u14b-desaparece", "be");
    let store = zka_core::effort::Store::new(&home.0);
    for (name, damage) in [("Mío", false), ("Otro", true)] {
        with_own(&home, name);
        session.use_profile(name).unwrap();
        match damage {
            true => std::fs::write(store.folder().join("Otro.json"), "{").unwrap(),
            false => store.delete(name).unwrap(),
        }
        let said = session.reread_profile();
        assert_eq!(
            said,
            [format!(
                "Se usa el perfil «Equilibrado»: no hay ningún perfil: {name}."
            )]
        );
        assert_eq!(session.profiles().chosen, "balanced");
        session.wait();
        assert_eq!(value(&session.results(), "effort").0, "3,75 /car.");
        assert!(session.reread_profile().is_empty());
        assert_eq!(Session::new(home.0.clone()).profiles().chosen, "balanced");
    }
}

/// «Guardar» no pisa lo que cambió desde que se abrió la ficha, si no se pide.
#[test]
fn saving_does_not_overwrite_what_changed_since_the_sheet_was_opened() {
    let (mut session, home) = session("u14b-cambiado");
    with_own(&home, "Mío");
    let seen = session.profile_sheet("Mío").unwrap().draft;
    let mut draft = seen.clone();
    set(&mut draft, "LP", "2");
    let store = zka_core::effort::Store::new(&home.0);
    let mut own = store.find("Mío").unwrap();
    own.set("RP", &["8"]).unwrap();
    store.save(&own).unwrap();
    let refused = session
        .save_profile_since("Mío", &draft, &seen)
        .unwrap_err();
    assert_eq!(refused.kind, ProblemKind::Changed);
    assert_eq!(
        refused.message,
        "El archivo de «Mío» ha cambiado desde que se abrió."
    );
    assert_eq!(store.find("Mío").unwrap(), own);
    // Con la ficha vuelta a cargar, sí; y pidiendo pisarlo, también.
    let seen = session.profile_sheet("Mío").unwrap().draft;
    session.save_profile_since("Mío", &draft, &seen).unwrap();
    let saved = session.profile_sheet("Mío").unwrap().draft;
    assert_eq!((&*saved.values["LP"], &*saved.values["RP"]), ("2", "1,6"));
}

/// El ejemplo sale aunque ninguna tecla se aparte en las dos direcciones.
#[test]
fn the_example_is_there_whenever_some_key_has_effort() {
    let (mut session, _home) = session("u14b-ejemplo-lado");
    session.open(iso()).unwrap();
    let mut draft = session.profile_sheet("balanced").unwrap().draft;
    for key in ["side", "up", "down"] {
        set(&mut draft, key, "0");
        let checked = session.check_profile("balanced", &draft).unwrap();
        assert!(checked.example.is_some(), "{key}");
    }
}
