//! El recorrido mínimo: un texto y su estadística.

mod zka_common;
use zka_common::{rows, Dir};

#[test]
fn banana_has_the_expected_statistics_in_every_family() {
    let dir = Dir::new("banana");
    dir.ok(&["corpus", "text", "banana", "banana"]);
    let show = |family| dir.ok(&["stats", "show", "banana", "--family", family, "--plain"]);
    let n1 = show("n1");
    assert_eq!(
        n1.lines().next(),
        Some("family\tpattern\tcount\twindows\tshare_percent\tper_100_graphemes")
    );
    assert_eq!(
        rows(&n1),
        [
            "n1|a|3|6|50.00000000|50.00000000",
            "n1|n|2|6|33.33333333|33.33333333",
            "n1|b|1|6|16.66666667|16.66666667",
        ]
    );
    assert_eq!(
        rows(&show("n2")),
        [
            "n2|a n|2|5|40.00000000|33.33333333",
            "n2|n a|2|5|40.00000000|33.33333333",
            "n2|b a|1|5|20.00000000|16.66666667",
        ]
    );
    assert_eq!(
        rows(&show("s1")),
        [
            "s1|a a|2|4|50.00000000|33.33333333",
            "s1|b n|1|4|25.00000000|16.66666667",
            "s1|n n|1|4|25.00000000|16.66666667",
        ]
    );
}
