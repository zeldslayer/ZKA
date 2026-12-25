//! Todos los textos de hasta siete símbolos sobre `a`, `b` y un límite `|`,
//! contrastados con un oráculo que busca cada patrón por posiciones.

use std::num::NonZeroUsize;

use zka_core::corpus::{process, Action, Document, Profile};
use zka_core::statistics::{count, Family};

/// Cuenta un patrón recorriendo posiciones del texto original. `gap[i]` es la
/// posición relativa del grafema i; ninguna posición intermedia puede ser un límite.
fn occurrences(text: &[u8], pattern: &[u8], gap: &[usize]) -> u64 {
    let span = gap[gap.len() - 1];
    (0..text.len())
        .filter(|&start| start + span < text.len())
        .filter(|&start| !text[start..=start + span].contains(&b'|'))
        .filter(|&start| pattern.iter().zip(gap).all(|(p, g)| text[start + g] == *p))
        .count() as u64
}

fn words(alphabet: &[u8], length: usize) -> Vec<Vec<u8>> {
    (0..length).fold(vec![vec![]], |words, _| {
        words
            .iter()
            .flat_map(|word| alphabet.iter().map(move |c| [&word[..], &[*c]].concat()))
            .collect()
    })
}

#[test]
fn every_short_text_matches_the_positional_oracle() {
    let skip = |d| Family::Skipgrams(NonZeroUsize::new(d).unwrap());
    let families: [(Family, &[usize]); 6] = [
        (Family::Unigrams, &[0]),
        (Family::Bigrams, &[0, 1]),
        (Family::Trigrams, &[0, 1, 2]),
        (skip(1), &[0, 2]),
        (skip(2), &[0, 3]),
        (skip(3), &[0, 4]),
    ];
    let requested = families.map(|(family, _)| family);
    let boundary = Profile::new([("|", Action::Boundary)]).unwrap();
    let mut texts = 0;
    for text in (0..=7).flat_map(|length| words(b"ab|", length)) {
        texts += 1;
        let as_str = std::str::from_utf8(&text).unwrap();
        // El mismo límite expresado como regla, como segmentos y como documentos.
        let by_rule = process(&[Document::from_segments([as_str])], &boundary);
        let by_segment = process(
            &[Document::from_segments(as_str.split('|'))],
            &Profile::default(),
        );
        let split: Vec<_> = as_str
            .split('|')
            .map(|part| Document::from_segments([part]))
            .collect();
        let by_document = process(&split, &Profile::default());
        let counts = count(&by_rule, &requested).unwrap();
        assert_eq!(counts, count(&by_segment, &requested).unwrap(), "{as_str}");
        assert_eq!(counts, count(&by_document, &requested).unwrap(), "{as_str}");
        for (family, gap) in families {
            let mut total = 0;
            for pattern in words(b"ab", gap.len()) {
                let expected = occurrences(&text, &pattern, gap);
                total += expected;
                let graphemes: Vec<_> = pattern.iter().map(|c| (*c as char).to_string()).collect();
                let key: Vec<_> = graphemes.iter().map(String::as_str).collect();
                let found = counts.pattern(family, &key).unwrap().count;
                assert_eq!(found, Ok(expected), "{as_str} {family:?} {key:?}");
            }
            assert_eq!(
                counts.family(family).unwrap().windows(),
                total,
                "{as_str} {family:?}"
            );
        }
    }
    assert_eq!(texts, 3280);
}
