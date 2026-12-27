//! U5: propiedades de la composición sobre corpus generados.

#[allow(dead_code)]
mod u5_common;

use u5_common::*;
use zka_core::composite::{Component, Composite, Processing};

/// Generador determinista (xorshift).
struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % limit
    }

    fn texts(&mut self) -> Vec<String> {
        let documents = 1 + self.below(6);
        (0..documents)
            .map(|_| {
                let length = 1 + self.below(40);
                let letter = |_| char::from(b"aaabcdefgh "[self.below(11) as usize]);
                (0..length).map(letter).collect()
            })
            .collect()
    }

    /// De dos a seis corpus, con sus textos y un peso positivo.
    fn case(&mut self) -> Vec<(Vec<String>, f64)> {
        let corpora = 2 + self.below(5);
        (0..corpora)
            .map(|_| {
                let weight = (1 + self.below(1000)) as f64 / (1 + self.below(97)) as f64;
                (self.texts(), weight)
            })
            .collect()
    }
}

fn borrowed(texts: &[String]) -> Vec<&str> {
    texts.iter().map(String::as_str).collect()
}

fn named(name: String, texts: &[String]) -> Component {
    component(&name, corpus(&borrowed(texts)))
}

/// Todos los bits de todos los resultados que no nombran a los componentes.
fn results(composite: &Composite) -> String {
    let mut found = String::new();
    for family in [N1, N2, skip1()] {
        let rates = composite.family(family).unwrap();
        found += &format!("{:x}", rates.windows_per_grapheme.to_bits());
        for (pattern, rates) in &rates.patterns {
            let bits = (rates.per_grapheme.to_bits(), rates.share.to_bits());
            found += &format!("{pattern:?}{bits:x?}");
            let graphemes: Vec<&str> = pattern.iter().map(String::as_str).collect();
            let asked = composite.pattern(family, &graphemes).unwrap();
            let asked = (asked.per_grapheme.unwrap(), asked.share.unwrap());
            assert_eq!((asked.0.to_bits(), asked.1.to_bits()), bits);
        }
    }
    let documents = (composite.documents(), composite.unique_documents());
    let state = (documents, composite.uncertainty(), composite.counts());
    found + &format!("{state:?}{}", composite.has_coherent_folds(4))
}

/// Cada resultado con su peso, ordenado sin mirar las referencias.
fn weights(composite: &Composite) -> Vec<Option<u64>> {
    let members = composite.members().iter();
    let mut weights: Vec<_> = members.map(|m| m.weight().map(f64::to_bits)).collect();
    weights.sort();
    weights
}

#[test]
fn neither_order_nor_names_change_a_bit() {
    let mut random = Random(0x5eed);
    for _ in 0..200 {
        let case = random.case();
        let count = case.len();
        let components = |names: fn(usize, usize) -> usize| -> Vec<(Component, f64)> {
            let numbered = case.iter().enumerate();
            numbered
                .map(|(at, (texts, weight))| {
                    (named(format!("c{}", names(at, count)), texts), *weight)
                })
                .collect()
        };
        let original = components(|at, _| at);
        let mut renamed = components(|at, count| (count - at) % count);
        renamed.reverse();
        renamed.rotate_left(1);
        let mix = |list| Composite::mix(list, Processing::MustMatch).unwrap();
        let sum = |list: Vec<(Component, f64)>| {
            Composite::sum(list.into_iter().map(|(c, _)| c).collect()).unwrap()
        };
        for (one, other) in [
            (mix(original.clone()), mix(renamed.clone())),
            (sum(original), sum(renamed)),
        ] {
            assert_eq!(results(&one), results(&other));
            assert_eq!(weights(&one), weights(&other));
        }
    }
}

#[test]
fn a_direct_sum_is_the_corpus_with_all_the_documents() {
    let mut random = Random(0xdada);
    for _ in 0..200 {
        let case = random.case();
        let components = case.iter().enumerate();
        let components = components.map(|(at, (texts, _))| named(format!("c{at}"), texts));
        let sum = Composite::sum(components.collect()).unwrap();
        let all: Vec<String> = case.iter().flat_map(|(texts, _)| texts.clone()).collect();
        let together = corpus(&borrowed(&all));
        assert_eq!(sum.counts(), Some(together.counts()));
        assert_eq!(sum.documents(), Some(together.documents()));
        assert_eq!(sum.unique_documents(), Some(together.unique_documents()));
    }
}

#[test]
fn a_zero_weight_is_the_same_as_leaving_the_component_out() {
    let mut random = Random(0xcafe);
    for _ in 0..200 {
        let case = random.case();
        let components = case.iter().enumerate();
        let mut kept: Vec<(Component, f64)> = components
            .map(|(at, (texts, weight))| (named(format!("c{at}"), texts), *weight))
            .collect();
        let mix = |list| Composite::mix(list, Processing::MustMatch).unwrap();
        let without = mix(kept.clone());
        let extra = named("b".into(), &random.texts());
        kept.push((extra, 0.0));
        let with = mix(kept);
        assert_eq!(results(&with), results(&without));
        assert_eq!(weights(&with)[1..], weights(&without));
        assert_eq!(with.lacking(N2), without.lacking(N2));
    }
}
