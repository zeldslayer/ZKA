//! Identidad documental KLS-FP/1. La tabla es la de `docs/ENCARGO-U3.md`.

use zka_core::identity::{Fingerprint, SCHEME};

/// Segmentos, SHA-256, partición con K=256 y con K=10.
type Row<'a> = (&'a [&'a str], &'a str, u64, u64);

fn table<'a>(long: &'a [&'a str]) -> [Row<'a>; 16] {
    [
        (
            &[],
            "906846099a6a972e1f6ac66ff75bbdf98556e9caebba398cf9d34ff6a82e1879",
            46,
            4,
        ),
        (
            &[""],
            "0f4a589d189e22d62c36c0c81de95a848424e731888455072d664c8845945e20",
            214,
            4,
        ),
        (
            &["", ""],
            "06e157d47381aec6e87c298be2b1557840a17a2c060b872f7356ba9132d9c2fb",
            198,
            6,
        ),
        (
            &["\u{e9}"],
            "faa6dcc78446e5e59741bc9475bfa3b4e9d32335e3b957ad7e8e48aeafccc9df",
            229,
            5,
        ),
        (
            &["ab", "c"],
            "64ec11e9327925342fe0b777262babfbc8b70f667de18a9b494b7c5a2ec4b063",
            52,
            6,
        ),
        (
            &["a", "bc"],
            "503cc3edd8e0779e4da8ba66061997de474efb2b2efb99fd098326ebec6a15e4",
            158,
            4,
        ),
        (
            &["abc"],
            "f066f6eb24c20b58f5efaab79df6ace26ae5caaedc88811c62e3345bc28f9917",
            88,
            2,
        ),
        (
            &["c", "ab"],
            "967fe35fe491577b7d18ed9f45d77a9304c89f3178616c9b3b5a881e3791cfd5",
            123,
            7,
        ),
        (
            &["a\nb"],
            "81c4c1d3f323855ca95fa024f28289d6cb3567352dc05b84775fbc5c3877ff85",
            92,
            2,
        ),
        (
            &["\u{feff}a"],
            "b041f5c65414dd8d3e10c06b681e5c67a8836896d027ffaae76b30181cc56822",
            141,
            5,
        ),
        (
            &["\u{0}"],
            "9ed588c272a1ad29305db5b0af91897a0d79fd607c7cf85191cb8c0320455084",
            41,
            5,
        ),
        (
            &["banana"],
            "f11eb5ae2d92e71627cd980252b15c2011cfe40b25e98634a306b5c40fda7bdb",
            22,
            0,
        ),
        (
            &["ab"],
            "7197fda40f3fa49ef2eeec2f214ba569c5dc1004bd6eb851f716cc0e487e13ca",
            158,
            6,
        ),
        (
            &["cd"],
            "da95e7aa3554b7d0057c0f049462556ae7b4ea33c28b091093033e2498579b79",
            208,
            6,
        ),
        (
            &["\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f467}"],
            "d20153b103ec48dc156c07a476b4ee0f78c07a1f90bf00e238ba6507cc07cc50",
            220,
            2,
        ),
        (
            long,
            "3d608856d3bdce887a16736bec8124512abe6da2a23b54f24a8a98ebff86f891",
            136,
            6,
        ),
    ]
}

#[test]
fn fingerprints_match_the_table() {
    assert_eq!(SCHEME, "KLS-FP/1");
    let long = "x".repeat(200_000);
    for (segments, expected, _, _) in table(&[long.as_str()]) {
        let found = Fingerprint::of_segments(segments).to_string();
        assert_eq!(found, expected, "{segments:.40?}");
    }
}

/// La huella es del texto en normalización base: LF y NFC.
#[test]
fn segments_are_normalized_before_hashing() {
    let fp = |segment: &str| Fingerprint::of_segments(&[segment]);
    assert!(fp("e\u{301}") == fp("\u{e9}"));
    assert!(fp("a\r\nb") == fp("a\nb"));
    assert!(fp("a\rb") == fp("a\nb"));
}

/// Partición: los primeros 8 bytes como u64 big-endian, módulo K.
#[test]
fn partitions_match_the_table() {
    use std::num::NonZeroU64;
    let k = |k| NonZeroU64::new(k).unwrap();
    let long = "x".repeat(200_000);
    for (segments, _, of_256, of_10) in table(&[long.as_str()]) {
        let fingerprint = Fingerprint::of_segments(segments);
        let found = [256, 10, 1].map(|n| fingerprint.partition(k(n)));
        assert_eq!(found, [of_256, of_10, 0], "{segments:.40?}");
    }
}

#[test]
fn a_fingerprint_is_a_value_shown_in_lowercase_hex() {
    use std::collections::{BTreeSet, HashSet};
    let empty = Fingerprint::of_segments::<&str>(&[]);
    let hex = "906846099a6a972e1f6ac66ff75bbdf98556e9caebba398cf9d34ff6a82e1879";
    assert_eq!(format!("{empty:?}"), hex);
    assert_eq!(empty.as_bytes()[..4], [0x90, 0x68, 0x46, 0x09]);
    let copy = empty;
    let other = Fingerprint::of_segments(&[""]);
    assert!(other < copy, "se ordena por sus bytes: 0f < 90");
    assert_eq!(BTreeSet::from([empty, copy, other]).len(), 2);
    assert_eq!(HashSet::from([empty, copy, other]).len(), 2);
}
