//! T-100.2: las métricas de ritmo coinciden con las de Oxeylyzer.
//! Procedencia, perfil y diferencias: `tests/data/concordancia/LEEME.md`.

use zka_core::corpus::{process, Document, Profile};
use zka_core::evaluation::{analyze, Amount, Frequencies, Metric, Options};
use zka_core::keyboard::Keyboard;
use zka_core::statistics::{count, Family};

const TEXT: &str = include_str!("data/concordancia/orgullo.txt");
const KEYBOARD: &[u8] = include_bytes!("data/concordancia/teclado-30.json");

#[test]
fn rhythm_matches_oxeylyzer() {
    let none: [(&str, _); 0] = [];
    let processed = process(
        &[Document::from_segments([TEXT])],
        &Profile::new(none).unwrap(),
    );
    let families = [Family::Unigrams, Family::Bigrams, Family::Trigrams];
    let counts = count(&processed, &families).unwrap();
    let keyboard = Keyboard::from_json(KEYBOARD).unwrap();
    let frequencies = Frequencies::from_counts(&counts);
    let analysis = analyze(&keyboard, &frequencies, &Options::default()).unwrap();
    let found = |metric| {
        let fraction = analysis.metric(metric).unwrap();
        let [Amount::Count(part), Amount::Count(whole)] = [fraction.part, fraction.whole] else {
            panic!("de unos conteos salen conteos")
        };
        (part, whole)
    };
    // Tríos que puede escribir el teclado: 684.782 menos 382.096 `Invalid`.
    let eligible = 302_686;
    for (metric, oxeylyzer) in [
        // Alternate + AlternateSfs
        (Metric::FullAlternation, 56_747 + 20_654),
        // Inroll y Outroll
        (Metric::CommunityRollIn, 65_818),
        (Metric::CommunityRollOut, 49_686),
        // Redirect + RedirectSfs + BadRedirect + BadRedirectSfs
        (Metric::Redirect, 17_217 + 21_716 + 1_206 + 3_716),
        // BadRedirect + BadRedirectSfs
        (Metric::WeakRedirect, 1_206 + 3_716),
    ] {
        assert_eq!(found(metric), (oxeylyzer, eligible), "{metric:?}");
    }
    // Onehand no separa el sentido.
    let onehand = found(Metric::Inward3).0 + found(Metric::Outward3).0;
    assert_eq!(onehand, 7_631);
    // Oxeylyzer da 25.801: trunca cada pareja al volver de porcentaje a
    // conteo. Repetido ese truncado sobre estos conteos, sale su cifra.
    assert_eq!(found(Metric::Sfb).0, 25_808);
}
