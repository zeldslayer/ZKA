//! U13-B: lo que la consola y la ventana comparten para explorar un texto.

use zka_core::explore::{same_rules, shares, Kind, Query, Source};
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;

fn folder(name: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("zka-u13b-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn store(folder: &std::path::Path, corpora: &[(&str, &str)]) -> Store {
    let mut store = Store::create(&folder.join("p.zka")).unwrap();
    for (name, text) in corpora {
        let builder = ProfileBuilder::new(
            Configuration {
                processing: Default::default(),
                families: vec![Family::Unigrams],
            },
            PartitionCount::default(),
            zka_core::import::Limits {
                max_grapheme_bytes: 65_536,
                max_entries: 1_000,
            },
        );
        let profile = builder.add_text(&[text]).unwrap().finish();
        store.publish(name, &profile).unwrap();
    }
    store
}

#[test]
fn a_stored_corpus_gives_its_rows_from_the_highest_share() {
    let folder = folder("filas");
    let store = store(&folder, &[("t", "aabbbc")]);
    let source = Source::load(&store, Kind::Corpus, "t", 1).unwrap();
    assert_eq!(source.label, "t@1");
    let distribution = source.distribution(Family::Unigrams).unwrap();
    let query = Query::new(Family::Unigrams);
    let found: Vec<(String, Option<u64>)> = query
        .rows(&distribution)
        .into_iter()
        .map(|(pattern, raw)| (pattern.concat(), distribution.stat(raw).count))
        .collect();
    let expected = [("b", 3), ("a", 2), ("c", 1)];
    assert_eq!(found, expected.map(|(p, n)| (p.to_owned(), Some(n))));
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn comparing_orders_by_the_size_of_b_minus_a() {
    let folder = folder("compara");
    // A: a 3/4, b 1/4. B: a 1/4, b 1/2, c 1/4: diferencias -50, +25 y +25.
    let store = store(&folder, &[("a", "aaab"), ("b", "abbc")]);
    let a = Source::load(&store, Kind::Corpus, "a", 1).unwrap();
    let b = Source::load(&store, Kind::Corpus, "b", 1).unwrap();
    assert!(same_rules(&a, &b));
    let first = a.distribution(Family::Unigrams).unwrap();
    let second = b.distribution(Family::Unigrams).unwrap();
    let query = Query::new(Family::Unigrams);
    let found: Vec<(String, f64, bool, bool)> = query
        .compared(&first, &second)
        .into_iter()
        .map(|(pattern, row)| {
            let difference = shares(&first, &second, &row).difference.unwrap();
            let size = difference.size.approximate();
            let flags = (difference.negative, difference.approximate);
            (pattern.concat(), size, flags.0, flags.1)
        })
        .collect();
    let expected = [
        ("a", 0.5, true, false),
        ("b", 0.25, false, false),
        ("c", 0.25, false, false),
    ];
    assert_eq!(
        found,
        expected.map(|(p, size, negative, approximate)| (
            p.to_owned(),
            size,
            negative,
            approximate
        ))
    );
    std::fs::remove_dir_all(folder).unwrap();
}
