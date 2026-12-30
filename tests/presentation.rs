//! `zka_core::presentation`: cómo se escribe y se nombra lo que dicen la consola
//! y la ventana (encargo U13-A, paso 1).
//!
//! Todos los valores salen del ejemplo de `docs/USO.md`, «Analizar un
//! teclado»: un ISO con letras de España y la frase de abajo.

use zka_core::corpus::{process, Document, Profile};
use zka_core::evaluation::Unreachable;
use zka_core::evaluation::{analyze, Amount, Analysis, Frequencies, Metric, Options};
use zka_core::import::Limits;
use zka_core::keyboard::{Finger, Fingering, Keyboard, Letters, Preset};
use zka_core::presentation::number::Format;
use zka_core::presentation::{
    finger_name, named, reason, sections, sections_while, warnings, Analyzed, Lang, Text, Writer,
};
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::{count, Counts, Family};

const PHRASE: &str = "La OTAN y la ONU firmaron en ESPAÑA.";

/// Como escribe `zka` sin más opciones: dos decimales.
fn writer(lang: Lang) -> Writer {
    Writer {
        lang,
        format: Format {
            decimals: 2,
            separator: lang.pick(',', '.'),
        },
    }
}

fn board() -> Keyboard {
    let built = Preset::Iso.build(Letters::Spanish, Fingering::Traditional);
    built.unwrap().0
}

fn counts() -> Counts {
    let documents = [Document::from_segments([PHRASE])];
    count(&process(&documents, &Profile::default()), &families()).unwrap()
}

/// El corpus como lo guarda un proyecto.
fn profile() -> CorpusProfile {
    let configuration = Configuration {
        processing: Profile::default(),
        families: families(),
    };
    let limits = Limits {
        max_grapheme_bytes: 65_536,
        max_entries: 20_000_000,
    };
    let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
    builder.add_text(&[PHRASE]).unwrap().finish()
}

/// Las familias que cuenta `zka corpus text` si no se piden otras.
fn families() -> Vec<Family> {
    let skip = Family::Skipgrams(std::num::NonZeroUsize::MIN);
    vec![Family::Unigrams, Family::Bigrams, Family::Trigrams, skip]
}

fn analysis() -> Analysis {
    let counts = counts();
    let frequencies = Frequencies::from_counts(&counts);
    analyze(&board(), &frequencies, &Options::default()).unwrap()
}

#[test]
fn a_fraction_is_written_as_a_percentage_a_count_or_per_thousand() {
    let found = analysis();
    let es = writer(Lang::Es);
    let sfb = found.metric(Metric::Sfb);
    assert_eq!(es.percent(sfb), "8,16 %");
    assert_eq!(writer(Lang::En).percent(sfb), "8.16%");
    assert_eq!(es.amount(sfb.map(|sfb| sfb.part)), "4");
    let per_thousand = found.per_thousand(Metric::Sfb);
    assert_eq!(es.plain_quotient(per_thousand), "111,11");
    assert_eq!(es.percent(found.metric(Metric::Skb)), "0 %");
    assert_eq!(es.percent(None), "no disponible");
    assert_eq!(es.amount(Some(Amount::Count(50))), "50");
}

#[test]
fn metrics_fingers_and_causes_have_their_names() {
    let es = writer(Lang::Es);
    let (name, sentence) = named(es, Metric::Sfb);
    assert_eq!(name, "SFB: mismo dedo, otra tecla, seguidas");
    assert!(!sentence.is_empty());
    assert_eq!(named(es, Metric::Alternation).0, "ALT: cambio de mano");
    assert_eq!(finger_name(es, Finger::Lp), "Meñique izquierdo (LP)");
    assert_eq!(
        reason(es, Unreachable::NotOnKeyboard),
        "no está en el teclado"
    );
}

#[test]
fn an_analysis_gives_its_warnings_and_sections() {
    let (board, counts, options) = (board(), counts(), Options::default());
    let profile = profile();
    let analyzed = Analyzed {
        board: &board,
        file: "analisis.json",
        label: "frase@1",
        text: Text::Corpus(&profile),
        options: &options,
    };
    let frequencies = Frequencies::from_counts(&counts);
    let found = analyze(&board, &frequencies, &options).unwrap();
    let es = writer(Lang::Es);

    let found_sections = sections(es, &analyzed, &found).unwrap();
    let titles: Vec<&str> = found_sections.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Análisis de teclado",
            "Cobertura",
            "Lo que no se puede escribir (los diez más frecuentes)",
            "Carga por dedo y mano",
            "Métricas",
            "Modos de Shift",
            "Mayúsculas seguidas",
            "Según el pulgar",
            "Recorrido",
            "Esfuerzo",
            "Parejas que más pesan en el esfuerzo",
            "Según el perfil",
            "Filas",
            "Parejas que más pesan",
            "Avisos",
        ]
    );
    assert_eq!(found_sections[0].rows[1], ["Texto", "frase@1"]);
    assert_eq!(
        found_sections[1].rows[1],
        ["Grafemas escritos", "36 de 36", "100,00 %"]
    );
    assert_eq!(
        warnings(es, &analyzed, &found).notes,
        [
            "Los dos pulgares se reparten a medias las teclas que comparten (A03): si usas \
             siempre el mismo, asígnasela.",
            "Inicios de línea: no aplicable, no hay saltos de línea en el texto.",
        ]
    );
}

/// Entre un análisis y el siguiente de «Modos de Shift» se puede dejar.
#[test]
fn the_sections_can_be_given_up_between_one_analysis_and_the_next() {
    let (board, counts) = (board(), counts());
    let options = Options::default();
    let found = analyze(&board, &Frequencies::from_counts(&counts), &options).unwrap();
    let profile = profile();
    let analyzed = Analyzed {
        board: &board,
        file: "iso.json",
        label: "frase@1",
        text: Text::Corpus(&profile),
        options: &options,
    };
    for stop_at in 1..=3 {
        let asked = std::cell::Cell::new(0);
        let proceed = || {
            asked.set(asked.get() + 1);
            asked.get() < stop_at
        };
        let given = sections_while(writer(Lang::Es), &analyzed, &found, &proceed).unwrap();
        assert!(given.is_none());
        assert_eq!(asked.get(), stop_at);
    }
    let whole = sections_while(writer(Lang::Es), &analyzed, &found, &|| true).unwrap();
    let titles = |all: &[zka_core::presentation::Section]| {
        all.iter().map(|s| s.title.clone()).collect::<Vec<_>>()
    };
    let usual = sections(writer(Lang::Es), &analyzed, &found).unwrap();
    assert_eq!(titles(&whole.unwrap()), titles(&usual));
}
