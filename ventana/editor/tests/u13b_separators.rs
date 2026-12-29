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

/// Lo mismo que dice `reg query`, que lee el registro por su cuenta.
#[cfg(windows)]
#[test]
fn in_windows_they_are_the_ones_of_the_region() {
    let read = |name: &str| {
        let out = std::process::Command::new("reg")
            .args(["query", r"HKCU\Control Panel\International", "/v", name])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let line = text.lines().find(|line| line.contains("REG_SZ")).unwrap();
        line.split("REG_SZ").nth(1).unwrap().trim().to_owned()
    };
    let expected = Separators::new(&read("sList"), &read("sDecimal"));
    assert_eq!(system_separators(), expected);
}
