//! Estadística externa (Q52). Valores de la tabla de `docs/ENCARGO-U7.md`.

use zka_core::external::{ExternalProfile, Percent, Table, TableBuilder, TableError, Values};
use zka_core::statistics::Family;

fn pattern(text: &str) -> Vec<String> {
    text.chars().map(String::from).collect()
}

fn percentages(rows: &[(&str, &str)], complete: bool) -> Result<Table, TableError> {
    let mut builder = TableBuilder::new(Family::Unigrams, Values::Percentages);
    for (written, value) in rows {
        builder.percent(pattern(written), value.parse().unwrap())?;
    }
    builder.finish(complete)
}

fn counts(rows: &[(&str, u64)], total: Option<u64>, complete: bool) -> Result<Table, TableError> {
    let mut builder = TableBuilder::new(Family::Bigrams, Values::Counts { total });
    for (written, count) in rows {
        builder.count(pattern(written), *count)?;
    }
    builder.finish(complete)
}

/// La fracción en partes por mil, para compararla con lo calculado a mano.
fn per_mille(found: Option<(u128, u128)>) -> Option<u128> {
    found.map(|(part, whole)| {
        assert_eq!(part * 1000 % whole, 0, "{part}/{whole}");
        part * 1000 / whole
    })
}

#[test]
fn percentages_give_their_share_their_coverage_and_nothing_for_what_is_absent() {
    let table = percentages(&[("e", "12.5"), ("t", "9.1")], false).unwrap();
    assert_eq!(per_mille(table.fraction(&pattern("e"))), Some(125));
    assert_eq!(per_mille(table.fraction(&pattern("t"))), Some(91));
    assert_eq!(table.fraction(&pattern("z")), None);
    assert_eq!(per_mille(table.coverage()), Some(216));
    assert!(!table.of_listed());
}

#[test]
fn counts_without_a_total_are_of_what_is_listed() {
    let rows = [("th", 3), ("he", 1)];
    let table = counts(&rows, None, false).unwrap();
    assert_eq!(per_mille(table.fraction(&pattern("th"))), Some(750));
    assert_eq!(per_mille(table.fraction(&pattern("he"))), Some(250));
    assert_eq!(table.fraction(&pattern("zz")), None);
    assert_eq!(table.coverage(), None);
    assert!(table.of_listed());

    let table = counts(&rows, Some(10), false).unwrap();
    assert_eq!(per_mille(table.fraction(&pattern("th"))), Some(300));
    assert_eq!(per_mille(table.fraction(&pattern("he"))), Some(100));
    assert_eq!(per_mille(table.coverage()), Some(400));
    assert!(!table.of_listed());

    let table = counts(&rows, None, true).unwrap();
    assert_eq!(per_mille(table.fraction(&pattern("th"))), Some(750));
    assert_eq!(per_mille(table.fraction(&pattern("zz"))), Some(0));
    assert_eq!(per_mille(table.coverage()), Some(1000));
    assert!(!table.of_listed());

    assert_eq!(
        counts(&rows, Some(3), false),
        Err(TableError::TotalBelowSum { total: 3 })
    );
    assert_eq!(
        counts(&rows, Some(10), true),
        Err(TableError::TotalNotSum { total: 10, sum: 4 })
    );
    assert!(counts(&rows, Some(4), true).is_ok());
}

#[test]
fn a_sum_of_percentages_may_exceed_100_only_by_its_rounding() {
    let rounded = [("a", "33.3"), ("b", "33.3"), ("c", "33.5")];
    let table = percentages(&rounded, false).unwrap();
    assert_eq!(per_mille(table.coverage()), Some(1001));
    let over = [("a", "60"), ("b", "50")];
    assert_eq!(percentages(&over, false), Err(TableError::SumOver100));
    // Tres filas de un decimal admiten hasta 100,15.
    let edge = [("a", "33.3"), ("b", "33.3"), ("c", "33.55")];
    assert_eq!(percentages(&edge, false), Err(TableError::SumOver100));
}

#[test]
fn percentages_are_exact_decimals() {
    let canonical = |text: &str| text.parse::<Percent>().map(|p| p.to_string()).ok();
    for (written, expected) in [
        ("0", "0"),
        ("100", "100"),
        ("100.000", "100"),
        ("012.50", "12.5"),
        ("0.000000000000000001", "0.000000000000000001"),
        ("33.333333333333333333", "33.333333333333333333"),
    ] {
        assert_eq!(canonical(written).as_deref(), Some(expected), "{written}");
    }
    for wrong in [
        "",
        ".5",
        "5.",
        "100.1",
        "101",
        "-1",
        "+1",
        "1e1",
        "1,5",
        "NaN",
        "0.0000000000000000001",
    ] {
        assert_eq!(canonical(wrong), None, "{wrong}");
    }
}

#[test]
fn a_pattern_has_the_length_of_its_family_and_goes_once() {
    let mut builder = TableBuilder::new(Family::Bigrams, Values::Counts { total: None });
    builder.count(pattern("ab"), 1).unwrap();
    assert_eq!(builder.count(pattern("ab"), 1), Err(TableError::Repeated));
    assert_eq!(
        builder.count(pattern("abc"), 1),
        Err(TableError::WrongLength {
            expected: 2,
            found: 3
        })
    );
    // Cada elemento es un grafema en NFC.
    for wrong in [["ab", "c"], ["e\u{301}", "c"], ["", "c"]] {
        let wrong = wrong.map(String::from).to_vec();
        assert_eq!(builder.count(wrong, 1), Err(TableError::NotAGrapheme));
    }
    assert_eq!(
        builder.count(pattern("cd"), u64::MAX),
        Err(TableError::Overflow)
    );
    let empty = TableBuilder::new(Family::Unigrams, Values::Percentages);
    assert_eq!(empty.finish(false), Err(TableError::NoRows));
}

#[test]
fn a_profile_has_one_table_per_family_in_order() {
    let unigrams = percentages(&[("e", "1")], false).unwrap();
    let bigrams = counts(&[("th", 1)], None, false).unwrap();
    let profile = ExternalProfile::new(
        Some("autor".into()),
        vec![bigrams.clone(), unigrams.clone()],
    )
    .unwrap();
    let families: Vec<Family> = profile.tables().iter().map(Table::family).collect();
    assert_eq!(families, [Family::Unigrams, Family::Bigrams]);
    assert_eq!(profile.source(), Some("autor"));
    assert_eq!(
        ExternalProfile::new(Some(String::new()), vec![unigrams.clone()])
            .unwrap()
            .source(),
        None
    );
    assert_eq!(
        ExternalProfile::new(None, vec![unigrams.clone(), unigrams]),
        Err(TableError::RepeatedFamily(Family::Unigrams))
    );
    assert_eq!(
        ExternalProfile::new(None, Vec::new()),
        Err(TableError::NoRows)
    );
}
