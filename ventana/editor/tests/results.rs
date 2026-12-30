//! El proyecto y las cifras. Lo esperado sale de `zka_core::evaluation`.

mod common;

use std::fs;
use std::path::Path;

use common::{iso, key, preset, session, Folder};
use zka_core::composite::{Component, Composite, Processing, Reference};
use zka_core::corpus::Profile;
use zka_core::evaluation::{analyze, Analysis, Frequencies, Metric, Options as Core};
use zka_core::import::Limits;
use zka_core::keyboard::{Finger, Fingering, Keyboard, Letters, Preset};
use zka_core::presentation::number::Format;
use zka_core::presentation::{sections, Analyzed, Lang, Text, Writer};
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;
use zka_editor::{Edit, Level, LoadScope, Options, Results, Session, State, Target, TargetKind};

const PHRASE: &str = "La OTAN y la ONU firmaron en ESPAÑA.";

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

/// Un proyecto con `frase@1`, `otra@1` y la mezcla `mitad@1` de las dos.
fn project(folder: &Folder) -> std::path::PathBuf {
    let path = folder.join("p.zka");
    let mut store = Store::create(&path).unwrap();
    let (phrase, other) = (corpus(PHRASE), corpus("el agua pasa a la casa"));
    store.publish("frase", &phrase).unwrap();
    store.publish("otra", &other).unwrap();
    let component = |name: &str, profile| Component {
        reference: Reference {
            corpus: name.to_owned(),
            version: 1,
        },
        profile,
    };
    let parts = vec![
        (component("frase", phrase), 1.0),
        (component("otra", other), 1.0),
    ];
    let mix = Composite::mix(parts, Processing::MustMatch).unwrap();
    store.publish_composite("mitad", &mix).unwrap();
    path
}

fn board() -> Keyboard {
    let built = Preset::Iso.build(Letters::Spanish, Fingering::Traditional);
    built.unwrap().0
}

fn expected(keyboard: &Keyboard) -> Analysis {
    let profile = corpus(PHRASE);
    let frequencies = Frequencies::from_counts(profile.counts());
    analyze(keyboard, &frequencies, &Core::default()).unwrap()
}

fn writer() -> Writer {
    Writer {
        lang: Lang::Es,
        format: Format {
            decimals: 2,
            separator: ',',
        },
    }
}

fn phrase() -> Target {
    Target::new(TargetKind::Corpus, "frase", 1)
}

/// Con el ISO y `frase@1`, ya calculado.
fn ready(name: &str) -> (Session, Folder) {
    let (mut session, home) = session(name);
    session.open(iso()).unwrap();
    session.open_project(project(&home)).unwrap();
    session.choose(Some(phrase()));
    session.show_all(true);
    session.wait();
    (session, home)
}

fn figure<'a>(results: &'a Results, id: &str) -> &'a zka_editor::Figure {
    results.main.iter().find(|figure| figure.id == id).unwrap()
}

fn swap(session: &mut Session, one: &str, other: &str) {
    let edit = Edit::Swap {
        one: one.to_owned(),
        other: other.to_owned(),
        layer: None,
        only: None,
    };
    session.edit(edit).unwrap();
}

fn stamp(path: &Path) -> (Vec<u8>, std::time::SystemTime) {
    let modified = fs::metadata(path).unwrap().modified().unwrap();
    (fs::read(path).unwrap(), modified)
}

#[test]
fn a_project_lists_its_texts_and_is_left_exactly_as_it_was() {
    let (mut session, home) = session("proyecto");
    session.open(iso()).unwrap();
    assert_eq!(session.results().state, State::NoProject);
    let path = project(&home);
    let before = stamp(&path);
    std::thread::sleep(std::time::Duration::from_millis(30));
    let targets = session.open_project(path.clone()).unwrap();
    let labels: Vec<&str> = targets.iter().map(|t| t.label.as_str()).collect();
    assert_eq!(labels, ["frase@1", "otra@1", "compose:mitad@1"]);
    assert_eq!(session.results().state, State::NoText);
    session.choose(Some(phrase()));
    session.wait();
    assert_eq!(session.results().state, State::Current);
    session.close_project();
    assert_eq!(session.results().state, State::NoProject);
    assert!(session.results().main.is_empty());
    assert_eq!(stamp(&path), before);
    assert!(!home.files().iter().any(|name| name.starts_with("p.zka-")));
}

#[test]
fn a_project_that_is_missing_or_old_is_neither_created_nor_migrated() {
    let (mut session, home) = session("ajeno");
    let missing = home.join("no.zka");
    let problem = session.open_project(missing.clone()).unwrap_err();
    assert!(problem.message.contains("no existe"), "{}", problem.message);
    assert!(!missing.exists());
    // El proyecto de la versión 2 que guardan las pruebas de `zka`.
    let old = home.join("v2.zka");
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data/proyecto-v2.zka");
    fs::copy(data, &old).unwrap();
    let before = stamp(&old);
    let problem = session.open_project(old.clone()).unwrap_err();
    assert!(problem.message.contains("migrar"), "{}", problem.message);
    assert_eq!(stamp(&old), before);
}

#[test]
fn the_figures_are_those_of_the_analysis() {
    let (session, _home) = ready("cifras");
    let results = session.results();
    let (found, writer) = (expected(&board()), writer());
    assert_eq!(results.label.as_deref(), Some("frase@1"));
    for (id, fraction) in [
        ("coverage", found.coverage()),
        ("sfb", found.metric(Metric::Sfb)),
        ("skb", found.metric(Metric::Skb)),
        ("sfs_same", found.metric(Metric::SfsSame(1))),
        ("sfs_other", found.metric(Metric::SfsOther(1))),
        ("alternation", found.metric(Metric::Alternation)),
        ("redirect", found.metric(Metric::Redirect)),
    ] {
        let figure = figure(&results, id);
        assert_eq!(figure.value, writer.percent(fraction), "{id}");
        // Frente a lo abierto, sin cambios.
        assert_eq!(figure.delta.as_deref(), Some("0 pp"), "{id}");
        assert!(!figure.name.is_empty() && !figure.sentence.is_empty());
    }
    assert_eq!(results.fingers.len(), 10);
    for (load, finger) in results.fingers.iter().zip(Finger::ALL) {
        assert_eq!(load.figure.value, writer.percent(found.finger(finger)));
    }
    assert_eq!(results.hands.len(), 2);
    let titles: Vec<&str> = results.sections.iter().map(|s| s.title.as_str()).collect();
    assert!(
        titles.contains(&"Métricas") && titles.contains(&"Avisos"),
        "{titles:?}"
    );
    // La carga de cada tecla, sobre el teclado.
    let view = session.view(None, Level::Plain, LoadScope::All);
    let load = key(&view, "C01").load.as_ref().unwrap();
    assert_eq!(load.text, writer.percent(found.key_share("C01")));
    assert!(view.load_current);
    assert_eq!(view.scale.len(), 9);
}

#[test]
fn the_difference_is_against_what_was_saved_and_only_the_last_change_counts() {
    let (mut session, home) = ready("diferencia");
    for (one, other) in [
        ("C01", "D01"),
        ("C02", "D02"),
        ("C03", "B03"),
        ("C07", "D07"),
    ] {
        swap(&mut session, one, other);
        assert!(matches!(
            session.results().state,
            State::Computing | State::Current
        ));
    }
    session.wait();
    let mut changed = board();
    for (one, other) in [
        ("C01", "D01"),
        ("C02", "D02"),
        ("C03", "B03"),
        ("C07", "D07"),
    ] {
        changed.swap(one, other).unwrap();
    }
    let (before, after) = (expected(&board()), expected(&changed));
    let results = session.results();
    for (id, metric) in [("sfb", Metric::Sfb), ("alternation", Metric::Alternation)] {
        let ratio = |found: &Analysis| found.metric(metric).unwrap().ratio().unwrap();
        let points = (ratio(&after) - ratio(&before)) * 100.0;
        let written = if points == 0.0 {
            "0 pp".to_owned()
        } else {
            let sign = if points > 0.0 { "+" } else { "−" };
            format!("{sign}{:.2} pp", points.abs()).replace('.', ",")
        };
        assert_eq!(
            figure(&results, id).delta.as_deref(),
            Some(written.as_str()),
            "{id}"
        );
        assert_eq!(
            figure(&results, id).value,
            writer().percent(after.metric(metric))
        );
    }
    // Guardar pone la referencia al día.
    session.save_as(home.join("mio.json"), false).unwrap();
    session.wait();
    assert_eq!(
        figure(&session.results(), "sfb").delta.as_deref(),
        Some("0 pp")
    );
}

#[test]
fn a_mix_and_other_options_are_computed_and_what_cannot_be_is_said() {
    let (mut session, _home) = ready("mezcla");
    session.choose(Some(Target::new(TargetKind::Composite, "mitad", 1)));
    session.wait();
    let results = session.results();
    assert_eq!(results.state, State::Current);
    assert_eq!(results.label.as_deref(), Some("compose:mitad@1"));
    assert_eq!(figure(&results, "sfb").delta.as_deref(), Some("0 pp"));

    session.choose(Some(phrase()));
    let options = Options {
        caps_lock: true,
        ..Options::default()
    };
    // El ISO de fábrica tiene Caps: con Bloq Mayús lo de tres teclas no está.
    session.set_options(options);
    session.wait();
    let results = session.results();
    let redirect = figure(&results, "redirect");
    assert_eq!(
        (redirect.value.as_str(), redirect.delta.clone()),
        ("no disponible", None)
    );

    session.open(preset(Preset::Corne)).unwrap();
    session.wait();
    let results = session.results();
    assert_eq!(results.state, State::Error);
    let message = results.message.unwrap();
    assert!(
        message.contains("Caps") && !message.contains("zka "),
        "{message}"
    );
    assert!(results.main.is_empty());

    session.set_options(Options::default());
    session.wait();
    assert_eq!(session.results().state, State::Current);
    session.choose(None);
    assert_eq!(session.results().state, State::NoText);
}

#[test]
fn which_repeated_key_counts_is_said_only_with_an_analysis() {
    let (mut session, _home) = ready("en-uso");
    let edit = Edit::SetText {
        key: "C10".into(),
        layer: None,
        level: Level::Plain,
        text: "a".into(),
    };
    session.edit(edit).unwrap();
    session.wait();
    // La ruta del análisis pasa por C01.
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(
        view.repeated[0].sentence,
        "«a» está en 2 teclas: C01 y C10. Se cuenta la de C01."
    );
    assert_eq!(key(&view, "C01").repeated.unwrap().in_use, Some(true));
    assert_eq!(key(&view, "C10").repeated.unwrap().in_use, Some(false));
    session.close_project();
    let view = session.view(None, Level::Plain, LoadScope::All);
    assert_eq!(
        view.repeated[0].sentence,
        "«a» está en 2 teclas: C01 y C10."
    );
    assert!(key(&view, "C01").load.is_none());
}

#[test]
fn the_window_is_told_when_the_figures_arrive() {
    let (mut session, home) = session("aviso");
    let (sender, told) = std::sync::mpsc::channel();
    session.set_on_change(Box::new(move || {
        let _ = sender.send(());
    }));
    session.open(iso()).unwrap();
    session.open_project(project(&home)).unwrap();
    session.choose(Some(phrase()));
    told.recv_timeout(std::time::Duration::from_secs(20))
        .unwrap();
    assert_eq!(session.results().state, State::Current);
}

#[test]
fn the_full_view_names_the_file_the_keyboard_is_in() {
    let (mut session, home) = ready("archivo");
    let path = home.join("mio.json");
    session.save_as(path.clone(), false).unwrap();
    session.wait();
    let results = session.results();
    let subject = results.sections.iter().find(|s| s.id == "subject").unwrap();
    let expected = format!("iso ({})", path.display());
    assert_eq!(subject.rows[0], ["Teclado", expected.as_str()]);
}

#[test]
fn the_full_view_quotes_no_console_command() {
    let (mut session, _home) = ready("sin-ordenes");
    // Un rótulo «Enter» sin ninguna tecla Enter: la consola diría
    // «set --function».
    let edit = Edit::SetLabel {
        key: "C13".into(),
        layer: None,
        level: Level::Plain,
        label: "Enter".into(),
    };
    session.edit(edit).unwrap();
    session.wait();
    let results = session.results();
    let notes = results.sections.iter().flat_map(|section| &section.notes);
    let notes: Vec<&String> = notes.collect();
    assert!(
        notes
            .iter()
            .any(|n| n.ends_with("ponlos como función en: C13")),
        "{notes:?}"
    );
    assert!(notes.iter().all(|n| !n.contains("--")), "{notes:?}");
}

/// Una sesión cuyo cálculo se para en cada aviso hasta que se le deja seguir.
struct Stepped {
    session: Session,
    told: std::sync::mpsc::Receiver<()>,
    go: std::sync::mpsc::Sender<()>,
    _home: Folder,
}

impl Stepped {
    fn new(name: &str, show_all: bool) -> Self {
        let (mut session, home) = session(name);
        let (tell, told) = std::sync::mpsc::channel();
        let (go, gate) = std::sync::mpsc::channel::<()>();
        session.set_on_change(Box::new(move || {
            let _ = tell.send(());
            let _ = gate.recv();
        }));
        session.open(iso()).unwrap();
        session.open_project(project(&home)).unwrap();
        session.show_all(show_all);
        session.choose(Some(phrase()));
        Self {
            session,
            told,
            go,
            _home: home,
        }
    }

    /// Espera el siguiente aviso; el hilo queda parado en él.
    fn next(&self) -> Results {
        let wait = std::time::Duration::from_secs(20);
        self.told.recv_timeout(wait).unwrap();
        self.session.results()
    }

    fn resume(&self) {
        self.go.send(()).unwrap();
    }
}

#[test]
fn the_figures_arrive_before_the_full_view() {
    let stepped = Stepped::new("etapas", true);
    let first = stepped.next();
    assert_eq!(first.state, State::Current);
    assert_eq!(first.main.len(), 11);
    assert!(first.sections.is_empty() && !first.sections_current);
    let view = stepped.session.view(None, Level::Plain, LoadScope::All);
    assert!(view.load_current && key(&view, "C01").load.is_some());
    stepped.resume();
    let second = stepped.next();
    assert!(second.sections_current && !second.sections.is_empty());
    assert_eq!((second.main, second.fingers), (first.main, first.fingers));
    stepped.resume();
}

#[test]
fn what_a_newer_change_leaves_behind_is_not_computed() {
    let mut stepped = Stepped::new("abandono", true);
    stepped.next();
    swap(&mut stepped.session, "C01", "D01");
    stepped.resume();
    // Lo siguiente son ya las cifras del cambio, sin las secciones de antes.
    let next = stepped.next();
    assert_eq!(next.state, State::Current);
    assert!(next.sections.is_empty() && !next.sections_current);
    stepped.resume();
    assert!(stepped.next().sections_current);
    stepped.resume();
}

#[test]
fn the_full_view_is_computed_only_when_asked_for() {
    let mut stepped = Stepped::new("pedida", false);
    let first = stepped.next();
    stepped.resume();
    stepped.session.wait();
    assert!(stepped.session.results().sections.is_empty());
    // Pedirla no vuelve a calcular las cifras.
    stepped.session.show_all(true);
    assert_eq!(stepped.session.results().state, State::Current);
    let full = stepped.next();
    assert!(full.sections_current);
    assert_eq!(full.main, first.main);
    stepped.resume();
    // Cerrada, las que hay se quedan y se dice que son de antes.
    stepped.session.show_all(false);
    swap(&mut stepped.session, "C01", "C07");
    let changed = stepped.next();
    stepped.resume();
    assert_eq!(changed.sections, full.sections);
    assert!(!changed.sections_current);
    assert_ne!(changed.fingers, full.fingers);
}

/// U14-A2 §7: «Ver todas» empieza por lo que se mira y acaba por los datos.
#[test]
fn the_full_view_starts_with_the_figures_and_ends_with_the_data() {
    let (session, _home) = ready("orden");
    let results = session.results();
    let titles: Vec<&str> = results.sections.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Métricas",
            "Carga por dedo y mano",
            "Recorrido",
            "Esfuerzo",
            "Parejas que más pesan en el esfuerzo",
            "Según el perfil",
            "Filas",
            "Parejas que más pesan",
            "Según el pulgar",
            "Modos de Shift",
            "Mayúsculas seguidas",
            "Cobertura",
            "Lo que no se puede escribir (los diez más frecuentes)",
            "Avisos",
            "Análisis de teclado",
        ]
    );
}

/// U14-A2 §7: reordenar no quita ninguna sección ni fila de las que se dicen.
#[test]
fn reordering_the_full_view_loses_nothing() {
    let (session, _home) = ready("nada-perdido");
    let results = session.results();
    let (board, text) = (board(), corpus(PHRASE));
    let found = expected(&board);
    let options = zka_core::evaluation::Options::default();
    let analyzed = Analyzed {
        board: &board,
        file: "",
        label: "frase@1",
        text: Text::Corpus(&text),
        options: &options,
    };
    let said = sections(writer(), &analyzed, &found).unwrap();
    assert_eq!(results.sections.len(), said.len());
    for section in said {
        let shown = results
            .sections
            .iter()
            .find(|s| s.id == section.id)
            .unwrap();
        assert_eq!(shown.title, section.title);
        // La primera dice de qué archivo es, que aquí no se sabe.
        if section.id != "subject" {
            assert_eq!(shown.rows, section.rows, "{}", section.id);
        }
    }
}

/// Las frases de las cifras son las que `presentation` da en «Ver todas».
#[test]
fn the_figures_explain_themselves_as_the_full_view_does() {
    let (session, _home) = ready("frases");
    let results = session.results();
    let explained: Vec<&str> = results
        .sections
        .iter()
        .flat_map(|section| &section.explained)
        .map(|(_, sentence)| sentence.as_str())
        .collect();
    for figure in &results.main {
        assert!(
            explained.contains(&figure.sentence.as_str()),
            "{}",
            figure.id
        );
    }
    for load in results.fingers.iter().chain(&results.hands) {
        assert!(explained.contains(&load.figure.sentence.as_str()));
    }
}

#[test]
fn a_project_that_opening_would_change_is_refused_and_left_alone() {
    let (mut session, home) = session("a-medias");
    let path = project(&home);
    let journal = home.join("p.zka-journal");
    fs::write(&journal, "a medias").unwrap();
    let before = stamp(&path);
    assert!(session.open_project(path.clone()).is_err());
    assert_eq!(fs::read_to_string(&journal).unwrap(), "a medias");
    assert_eq!(stamp(&path), before);
    fs::remove_file(journal).unwrap();
    // Los bytes 18 y 19 de la cabecera a 2: modo WAL.
    let mut bytes = fs::read(&path).unwrap();
    bytes[18..20].copy_from_slice(&[2, 2]);
    fs::write(&path, &bytes).unwrap();
    assert!(session.open_project(path.clone()).is_err());
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[test]
fn nothing_is_saved_over_the_open_project_or_its_journals() {
    let (mut session, home) = ready("sobre-proyecto");
    for name in ["p.zka", "p.zka-journal", "p.zka-wal", "p.zka-shm"] {
        let problem = session.save_as(home.join(name), true).unwrap_err();
        assert_eq!(problem.kind, zka_editor::ProblemKind::Refused, "{name}");
    }
    assert!(!home.join("p.zka-journal").exists());
}
