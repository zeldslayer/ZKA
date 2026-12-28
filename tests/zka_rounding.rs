//! Redondeo al más cercano con empate al par, y separador decimal.

mod zka_common;
use zka_common::{rows, Dir};

/// El porcentaje de la familia en la vista humana, por patrón.
fn shares(view: &str, patterns: [&str; 3]) -> [String; 3] {
    patterns.map(|pattern| {
        let mut lines = view.lines().map(|line| line.split_whitespace());
        let found = lines.find_map(|mut words| {
            (words.next() == Some(pattern)).then(|| words.nth(1).unwrap().to_owned())
        });
        found.unwrap_or_else(|| panic!("{pattern}: {view}"))
    })
}

#[test]
fn ties_go_to_even_and_a_positive_value_never_shows_as_zero() {
    let dir = Dir::new("empates");
    let text = format!("x{}{}{}", "y".repeat(3), "z".repeat(5), "a".repeat(191));
    dir.ok(&["corpus", "text", "c", &text]);
    let show = |arguments: &[&str]| {
        let mut all = vec!["stats", "show", "c"];
        all.extend(arguments);
        dir.ok(&all)
    };
    let letters = ["x", "y", "z"];
    assert_eq!(
        shares(&show(&["--decimals", "0"]), letters),
        ["<1", "2", "2"]
    );
    assert_eq!(
        shares(&show(&["--decimals", "1"]), letters),
        ["0,5", "1,5", "2,5"]
    );
    let english = show(&["--decimals", "1", "--lang", "en"]);
    assert_eq!(shares(&english, letters), ["0.5", "1.5", "2.5"]);
    let pointed = show(&["--decimals", "1", "--decimal-separator", "point"]);
    assert_eq!(shares(&pointed, letters), ["0.5", "1.5", "2.5"]);
    let comma = show(&["--lang", "en", "--decimal-separator", "comma"]);
    assert_eq!(shares(&comma, letters)[0], "0,50000000");
    // La salida tabulada lleva siempre punto.
    let plain = show(&["--plain", "--decimals", "0", "--decimal-separator", "comma"]);
    assert_eq!(rows(&plain)[3], "n1|x|1|200|<1|<1");
}

#[test]
fn two_of_three_rounds_up_at_eight_decimals() {
    let dir = Dir::new("tercios");
    dir.ok(&["corpus", "text", "c", "aab"]);
    let view = dir.ok(&["stats", "show", "c"]);
    assert!(view.contains("66,66666667"), "{view}");
    for arguments in [
        ["--decimals", "9"],
        ["--decimals", "-1"],
        ["--decimal-separator", "dot"],
    ] {
        dir.fails(2, &["stats", "show", "c", arguments[0], arguments[1]]);
    }
}
