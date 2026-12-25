//! Comportamiento observable de `statistics::count`.
//! Los valores esperados son literales tomados de METRICS §1 y ACCEPTANCE V1.

use std::num::NonZeroUsize;

use zka_core::corpus::{process, Document, Profile};
use zka_core::statistics::{count, Counts, Family};

fn skip(distance: usize) -> Family {
    Family::Skipgrams(NonZeroUsize::new(distance).unwrap())
}

/// Un documento por elemento; dentro de él, `|` separa segmentos.
fn counted(documents: &[&str], families: &[Family]) -> Counts {
    let documents: Vec<_> = documents
        .iter()
        .map(|text| Document::from_segments(text.split('|')))
        .collect();
    count(&process(&documents, &Profile::default()), families).unwrap()
}

/// Mapa completo como texto `patrón:conteo`, junto con T.
fn map(counts: &Counts, family: Family) -> (u64, String) {
    let family = counts.family(family).expect("familia solicitada");
    let entries: Vec<_> = family
        .patterns()
        .iter()
        .map(|(pattern, count)| format!("{}:{count}", pattern.concat()))
        .collect();
    (family.windows(), entries.join(" "))
}

/// METRICS §1, ejemplo `banana`.
#[test]
fn banana_ngrams_match_the_specification() {
    use Family::*;
    let counts = counted(&["banana"], &[Unigrams, Bigrams, Trigrams, Bigrams]);
    assert_eq!(counts.graphemes(), 6);
    assert_eq!(map(&counts, Unigrams), (6, "a:3 b:1 n:2".into()));
    assert_eq!(map(&counts, Bigrams), (5, "an:2 ba:1 na:2".into()));
    assert_eq!(map(&counts, Trigrams), (4, "ana:2 ban:1 nan:1".into()));
}

/// D-015, D-083: ni documentos ni segmentos generan adyacencias.
#[test]
fn ngrams_never_cross_documents_or_segments() {
    use Family::*;
    for corpus in [&["ab", "cd"][..], &["ab|cd"][..]] {
        let counts = counted(corpus, &[Unigrams, Bigrams, Trigrams]);
        assert_eq!(counts.graphemes(), 4);
        assert_eq!(map(&counts, Bigrams), (2, "ab:1 cd:1".into()));
        assert_eq!(map(&counts, Trigrams), (0, "".into()));
    }
    let duplicated = counted(&["ab", "ab"], &[Bigrams]);
    assert_eq!(map(&duplicated, Bigrams), (2, "ab:2".into()), "no se deduplica");
}
