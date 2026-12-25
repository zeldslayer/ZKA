//! Comportamiento observable de `statistics::count`.
//! Los valores esperados son literales tomados de METRICS §1 y ACCEPTANCE V1.

use std::num::NonZeroUsize;

use zka_core::corpus::{process, Document, Profile};
use zka_core::statistics::{count, Counts, Family, Unavailable, WrongPatternLength};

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
    assert_eq!(
        map(&duplicated, Bigrams),
        (2, "ab:2".into()),
        "no se deduplica"
    );
}

/// METRICS §1: skipgrams de `banana` por distancia; d4 y el límite sin ventanas.
#[test]
fn banana_skipgrams_match_the_specification() {
    let counts = counted(&["banana"], &[skip(1), skip(2), skip(3), skip(4), skip(5)]);
    assert_eq!(map(&counts, skip(1)), (4, "aa:2 bn:1 nn:1".into()));
    assert_eq!(map(&counts, skip(2)), (3, "an:1 ba:1 na:1".into()));
    assert_eq!(map(&counts, skip(3)), (2, "aa:1 bn:1".into()));
    assert_eq!(map(&counts, skip(4)), (1, "ba:1".into()));
    assert_eq!(map(&counts, skip(5)), (0, "".into()));
}

/// Los skipgrams tampoco cruzan límites, y las distancias extremas no desbordan.
#[test]
fn skipgrams_respect_boundaries_and_extreme_distances() {
    let counts = counted(
        &["ab|c", "axb"],
        &[skip(1), skip(usize::MAX), skip(usize::MAX - 1)],
    );
    assert_eq!(map(&counts, skip(1)), (1, "ab:1".into()));
    assert_eq!(map(&counts, skip(usize::MAX)), (0, "".into()));
    assert_eq!(map(&counts, skip(usize::MAX - 1)), (0, "".into()));
}

/// Consulta resumida: C, C/N y C/T como pares sin simplificar.
type Row = (
    Result<u64, Unavailable>,
    Result<(u64, u64), Unavailable>,
    Result<(u64, u64), Unavailable>,
);

fn row(counts: &Counts, family: Family, pattern: &[&str]) -> Row {
    let found = counts.pattern(family, pattern).unwrap();
    let pair = |r: zka_core::statistics::Ratio| (r.numerator(), r.denominator());
    (
        found.count,
        found.per_grapheme.map(pair),
        found.share.map(pair),
    )
}

/// D-084 y ticket 03: las cinco situaciones de disponibilidad son distinguibles.
#[test]
fn zero_unknown_and_undefined_are_distinct() {
    use Family::*;
    use Unavailable::*;
    let banana = counted(&["banana"], &[Bigrams]);
    assert_eq!(
        row(&banana, Bigrams, &["a", "n"]),
        (Ok(2), Ok((2, 6)), Ok((2, 5)))
    );
    assert_eq!(
        row(&banana, Bigrams, &["b", "n"]),
        (Ok(0), Ok((0, 6)), Ok((0, 5)))
    );
    let unknown = (
        Err(FamilyNotCounted),
        Err(FamilyNotCounted),
        Err(FamilyNotCounted),
    );
    assert_eq!(row(&banana, Trigrams, &["b", "a", "n"]), unknown);

    let single = counted(&["a"], &[Bigrams]);
    assert_eq!(
        row(&single, Bigrams, &["a", "a"]),
        (Ok(0), Ok((0, 1)), Err(ZeroDenominator))
    );

    let empty = counted(&[""], &[Unigrams]);
    assert_eq!(empty.graphemes(), 0);
    assert_eq!(
        row(&empty, Unigrams, &["a"]),
        (Ok(0), Err(ZeroDenominator), Err(ZeroDenominator))
    );
    assert_eq!(row(&counted(&[], &[]), Unigrams, &["a"]), unknown);
}

/// Una consulta mal formada es un error, no un cero.
#[test]
fn a_pattern_with_the_wrong_length_is_rejected() {
    let counts = counted(&["banana"], &[Family::Trigrams, skip(3)]);
    for (family, pattern, expected) in [
        (Family::Trigrams, &["a", "n"][..], 3),
        (skip(3), &["a"][..], 2),
        (Family::Unigrams, &[][..], 1),
    ] {
        let found = pattern.len();
        assert_eq!(
            counts.pattern(family, pattern).unwrap_err(),
            WrongPatternLength { expected, found }
        );
    }
}
