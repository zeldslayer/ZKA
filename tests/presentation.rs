//! `zka_core::presentation`: cómo se escribe y se nombra lo que dicen la consola
//! y la ventana (encargo U13-A, paso 1).
//!
//! Todos los valores salen del ejemplo de `docs/USO.md`, «Analizar un
//! teclado»: un ISO con letras de España y la frase de abajo.

use zka_core::corpus::{process, Document, Profile};
use zka_core::evaluation::Unreachable;
use zka_core::evaluation::{analyze, Amount, Analysis, Frequencies, Metric, Options};
use zka_core::keyboard::{Finger, Fingering, Keyboard, Letters, Preset};
use zka_core::presentation::number::Format;
use zka_core::presentation::{finger_name, named, reason, Lang, Writer};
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
    let skip = Family::Skipgrams(std::num::NonZeroUsize::MIN);
    let families = [Family::Unigrams, Family::Bigrams, Family::Trigrams, skip];
    count(&process(&documents, &Profile::default()), &families).unwrap()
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
