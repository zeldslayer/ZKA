//! B0: memoria acotada. Valores de `docs/ENCARGO-U4B.md`.

use std::num::NonZeroUsize;

use zka_core::corpus::{Action, Profile};
use zka_core::import::{analyze, Analysis, EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::statistics::Family;

const OPTIONS: Options = Options {
    encoding: EncodingChoice::Automatic,
    invalid: InvalidPolicy::Reject,
    max_text_bytes: 1 << 24,
};

fn skipgrams_of_abc(max_entries: usize) -> Result<Analysis, String> {
    let limits = Limits {
        max_grapheme_bytes: 1 << 16,
        max_entries,
    };
    let processing = Profile::new([("|", Action::Boundary)]).unwrap();
    let families = [Family::Skipgrams(NonZeroUsize::MIN)];
    analyze([(&b"a|b|c"[..], OPTIONS)], &processing, &families, &limits)
        .map_err(|error| format!("{}: {:?}", error.document, error.cause))
}

/// Ninguna ventana llega a formarse, pero los grafemas distintos se retienen.
#[test]
fn distinct_graphemes_count_against_the_entry_limit() {
    assert_eq!(
        skipgrams_of_abc(2).unwrap_err(),
        "0: TooManyEntries { max_entries: 2 }"
    );
    let counts = skipgrams_of_abc(3).unwrap().counts;
    assert_eq!(counts.graphemes(), 3);
    let family = Family::Skipgrams(NonZeroUsize::MIN);
    assert_eq!(counts.family(family).unwrap().windows(), 0);
}
