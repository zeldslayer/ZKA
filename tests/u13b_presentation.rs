//! U13-B: las tablas y frases de la estadística, como las escribe `zka`.

use zka_core::explore::{Kind, Query, Source};
use zka_core::presentation::number::Format;
use zka_core::presentation::{notes, table, Lang};
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;

fn loaded(name: &str, text: &str) -> Source {
    let folder = std::env::temp_dir().join(format!("zka-u13b-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let mut store = Store::create(&folder.join("p.zka")).unwrap();
    let limits = zka_core::import::Limits {
        max_grapheme_bytes: 65_536,
        max_entries: 1_000,
    };
    let builder = ProfileBuilder::new(
        Configuration {
            processing: Default::default(),
            families: vec![Family::Unigrams],
        },
        PartitionCount::default(),
        limits,
    );
    let profile = builder.add_text(&[text]).unwrap().finish();
    store.publish("t", &profile).unwrap();
    let source = Source::load(&store, Kind::Corpus, "t", 1).unwrap();
    drop(store);
    std::fs::remove_dir_all(folder).unwrap();
    source
}

#[test]
fn the_table_in_csv_is_the_one_of_stats_export() {
    let source = loaded("csv", "aaab");
    let format = Format {
        decimals: 2,
        separator: ',',
    };
    let mut out = Vec::new();
    table::write(
        &mut out,
        &source,
        &[Family::Unigrams],
        &Query::new(Family::Unigrams),
        format,
        table::Layout::Csv(';'),
        false,
    )
    .unwrap();
    let expected = "\u{feff}family;pattern;count;windows;share_percent;per_100_graphemes\r\n\
                    n1;«a»;3;4;75,00;75,00\r\n\
                    n1;«b»;1;4;25,00;25,00\r\n";
    assert_eq!(String::from_utf8(out).unwrap(), expected);
}

#[test]
fn the_sentences_of_a_query_say_the_order_and_what_is_left_out() {
    let mut query = Query::new(Family::Unigrams);
    query.contains = Some(" ".to_owned());
    query.offset = 2;
    assert_eq!(
        notes::order_sentence(&query, Lang::Es),
        "Orden: de mayor a menor porcentaje."
    );
    assert_eq!(
        notes::selection_sentence(&query, Lang::Es).unwrap(),
        "Selección: solo patrones que contienen ␠; se omiten las primeras 2 filas."
    );
}
