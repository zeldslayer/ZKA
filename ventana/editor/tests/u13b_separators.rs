//! U13-B: con qué se escribe el CSV según los separadores de Windows.

use zka_editor::{csv_layout, system_separators, CsvLayout, Separators};

fn layout(list: &str, decimal: &str) -> CsvLayout {
    csv_layout(&Separators::new(list, decimal))
}

#[test]
fn the_pairs_that_combine_are_used_as_they_are() {
    for (list, decimal) in [(';', '.'), (';', ','), (',', '.')] {
        let found = layout(&list.to_string(), &decimal.to_string());
        assert_eq!((found.delimiter, found.decimal), (list, decimal));
        assert!(!found.replaced);
    }
}

#[test]
fn a_pair_that_cannot_combine_becomes_semicolon_and_its_decimal() {
    let found = layout(",", ",");
    assert_eq!(
        (found.delimiter, found.decimal, found.replaced),
        (';', ',', true)
    );
    let found = layout("|", ".");
    assert_eq!(
        (found.delimiter, found.decimal, found.replaced),
        (';', '.', true)
    );
    let found = layout("", "");
    assert_eq!(
        (found.delimiter, found.decimal, found.replaced),
        (';', ',', true)
    );
}

#[cfg(not(windows))]
#[test]
fn outside_windows_the_list_is_semicolon_and_the_decimal_a_comma() {
    assert_eq!(system_separators(), Separators::new(";", ","));
}
