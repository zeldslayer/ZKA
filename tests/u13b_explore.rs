//! U13-B: lo que la consola y la ventana comparten para explorar un texto.

use zka_core::explore::{same_rules, shares, By, Kind, Query, Source};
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
                families: vec![Family::Unigrams, Family::Trigrams],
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
    drop(store);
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
    drop(store);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_index_gives_the_rows_without_copying_them_again() {
    let folder = folder("indice");
    // Tríos de «abababc»: aba 2, abc 1, bab 2.
    let store = store(&folder, &[("t", "abababc"), ("u", "abd")]);
    let source = Source::load(&store, Kind::Corpus, "t", 1).unwrap();
    let listing = source.distribution(Family::Trigrams).unwrap().listing();
    assert_eq!(listing.distinct(), 3);
    let mut query = Query::new(Family::Trigrams);
    query.within = Some(vec!["a".to_owned(), "b".to_owned()]);
    let shown = |query: &Query| -> Vec<(String, Option<u64>)> {
        let found = query.select(&listing).into_iter();
        let row = |at| {
            let raw = listing.raw(at).unwrap();
            let pattern = at.map_or_else(
                || query.pattern.clone().unwrap(),
                |at| listing.pattern(at).clone(),
            );
            (pattern.concat(), listing.figures().stat(raw).count)
        };
        found.map(row).collect()
    };
    let named = |rows: &[(&str, u64)]| -> Vec<(String, Option<u64>)> {
        rows.iter().map(|&(p, n)| (p.to_owned(), Some(n))).collect()
    };
    assert_eq!(shown(&query), named(&[("aba", 2), ("bab", 2), ("abc", 1)]));
    query.within = Some(vec!["b".to_owned(), "a".to_owned()]);
    query.ascending = true;
    assert_eq!(shown(&query), named(&[("aba", 2), ("bab", 2)]));
    // El patrón entero que no se observó sale con su cero.
    query.within = None;
    query.pattern = Some(vec!["c".to_owned(), "c".to_owned(), "c".to_owned()]);
    assert_eq!(shown(&query), named(&[("ccc", 0)]));
    drop(store);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_compared_index_follows_the_column_it_is_sorted_by() {
    let folder = folder("indice2");
    // A: a 3/4, b 1/4. B: a 1/4, b 1/2, c 1/4.
    let store = store(&folder, &[("a", "aaab"), ("b", "abbc")]);
    let listing = |name| {
        let source = Source::load(&store, Kind::Corpus, name, 1).unwrap();
        source.distribution(Family::Unigrams).unwrap().listing()
    };
    let (a, b) = (listing("a"), listing("b"));
    let query = Query::new(Family::Unigrams);
    let order = |by| -> Vec<String> {
        let found = query.select_compared(&a, &b, by);
        assert!(!found.approximate);
        let pattern = |[one, other]: [Option<u32>; 2]| match (one, other) {
            (Some(at), _) => a.pattern(at).concat(),
            (None, Some(at)) => b.pattern(at).concat(),
            (None, None) => String::new(),
        };
        found.rows.into_iter().map(pattern).collect()
    };
    assert_eq!(order(By::Difference), ["a", "b", "c"]);
    assert_eq!(order(By::A), ["a", "b", "c"]);
    assert_eq!(order(By::B), ["b", "a", "c"]);
    drop(store);
    std::fs::remove_dir_all(folder).unwrap();
}
