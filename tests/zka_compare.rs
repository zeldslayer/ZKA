//! `stats compare`.

mod zka_common;
use zka_common::{assert_english, rows, stderr, Dir};

fn two(name: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["corpus", "text", "banana", "banana"]);
    dir.ok(&["corpus", "text", "abc", "abc"]);
    dir
}

fn compare(dir: &Dir, a: &str, b: &str, options: &[&str]) -> Vec<String> {
    let arguments = ["stats", "compare", a, b, "--plain"];
    rows(&dir.ok(&[&arguments[..], options].concat()))
}

#[test]
fn differences_are_exact_and_sorted_by_magnitude() {
    let dir = two("comparar");
    let table = dir.ok(&["stats", "compare", "banana", "abc", "--plain"]);
    assert_eq!(
        table.lines().next(),
        Some("family\tpattern\tshare_percent_a\tshare_percent_b\tdifference_points")
    );
    // `a` y `b` empatan exactamente, igual que `c` y `n`: mandan los patrones.
    let c = "n1|c|0|33.33333333|+33.33333333";
    let n = "n1|n|33.33333333|0|-33.33333333";
    let a = "n1|a|50.00000000|33.33333333|-16.66666667";
    let b = "n1|b|16.66666667|33.33333333|+16.66666667";
    assert_eq!(rows(&table), [c, n, a, b]);
    assert_eq!(
        compare(&dir, "banana", "abc", &["--ascending"]),
        [a, b, c, n]
    );
    assert_eq!(
        compare(&dir, "banana", "abc", &["--sort", "pattern"]),
        [a, b, c, n]
    );
    assert_eq!(
        compare(
            &dir,
            "banana",
            "abc",
            &["--sort", "difference", "--limit", "1"]
        ),
        [c]
    );
    assert_eq!(compare(&dir, "banana", "abc", &["--contains", "n"]), [n]);
    assert_eq!(
        compare(&dir, "banana", "abc", &["--pattern", "z"]),
        ["n1|z|0|0|0"]
    );
    assert_eq!(
        compare(&dir, "banana", "banana", &["--pattern", "a"])[0]
            .split('|')
            .nth(4),
        Some("0")
    );
    let view = dir.ok(&["stats", "compare", "banana", "abc"]);
    assert!(view.contains("+33,33333333"), "{view}");
    assert!(
        view.contains("banana@1") && view.contains("abc@1"),
        "{view}"
    );
    assert_english(&dir.ok(&["--lang", "en", "stats", "compare", "banana", "abc"]));
    dir.fails(2, &["stats", "compare", "banana", "abc", "--sort", "share"]);
    dir.fails(2, &["stats", "compare", "banana"]);
    dir.fails(3, &["stats", "compare", "banana", "abc", "--family", "s2"]);
}

#[test]
fn a_difference_that_rounds_to_zero_keeps_its_sign() {
    let dir = Dir::new("signo");
    dir.ok(&["corpus", "text", "a", &format!("x{}", "y".repeat(199))]);
    dir.ok(&["corpus", "text", "b", &format!("x{}", "y".repeat(399))]);
    let options = ["--pattern", "x", "--decimals", "0"];
    assert_eq!(compare(&dir, "a", "b", &options), ["n1|x|<1|<1|-<1"]);
    assert_eq!(compare(&dir, "b", "a", &options), ["n1|x|<1|<1|+<1"]);
}

#[test]
fn a_side_without_windows_has_no_percentage_nor_difference() {
    let dir = two("sin ventanas");
    dir.ok(&["corpus", "text", "corto", "ab"]);
    let n3 = ["--family", "n3"];
    assert_eq!(
        compare(&dir, "corto", "abc", &n3),
        ["n3|a b c||100.00000000|"]
    );
    assert_eq!(
        compare(&dir, "abc", "corto", &n3),
        ["n3|a b c|100.00000000||"]
    );
    assert_eq!(compare(&dir, "corto", "corto", &n3), [""; 0]);
    let view = dir.ok(&["stats", "compare", "corto", "abc", "--family", "n3"]);
    assert!(view.lines().last().unwrap().ends_with('—'), "{view}");
}

#[test]
fn a_mix_can_be_compared_and_different_rules_are_warned() {
    let dir = two("con mezcla");
    dir.ok(&["compose", "mix", "m", "banana=1", "abc=1"]);
    assert_eq!(
        compare(&dir, "banana", "compose:m", &["--pattern", "a"]),
        ["n1|a|50.00000000|41.66666667|-8.33333333"]
    );
    let output = dir.run(&["stats", "compare", "banana", "compose:m"]);
    assert!(stderr(&output).is_empty(), "{}", stderr(&output));
    dir.ok(&["corpus", "text", "q", "a b", "--remove", " "]);
    let output = dir.run(&["--lang", "en", "stats", "compare", "banana", "q"]);
    assert!(stderr(&output).contains("rules"), "{}", stderr(&output));
    assert_english(&stderr(&output));
}
