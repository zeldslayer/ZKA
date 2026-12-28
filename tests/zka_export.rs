//! `stats export`: tablas CSV y TSV.

mod zka_common;
use zka_common::{stderr, Dir};

fn banana(name: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["corpus", "text", "c", "banana"]);
    dir
}

/// El archivo como se escribió, con la marca inicial.
fn read(dir: &Dir, file: &str) -> String {
    String::from_utf8(std::fs::read(dir.path(file)).unwrap()).unwrap()
}

/// Líneas con CRLF tras la marca inicial.
fn crlf(lines: &[&str]) -> String {
    let mut text = String::from("\u{feff}");
    for line in lines {
        text += line;
        text += "\r\n";
    }
    text
}

#[test]
fn a_csv_has_every_counted_family_with_protected_patterns() {
    let dir = banana("csv");
    let output = dir.run(&["stats", "export", "c", "t.csv"]);
    let notes = stderr(&output);
    assert_eq!(output.status.code(), Some(0), "{notes}");
    assert!(output.stdout.is_empty());
    assert_eq!(
        read(&dir, "t.csv"),
        crlf(&[
            "family,pattern,count,windows,share_percent,per_100_graphemes",
            "n1,«a»,3,6,50.00000000,50.00000000",
            "n1,«n»,2,6,33.33333333,33.33333333",
            "n1,«b»,1,6,16.66666667,16.66666667",
            "n2,«a n»,2,5,40.00000000,33.33333333",
            "n2,«n a»,2,5,40.00000000,33.33333333",
            "n2,«b a»,1,5,20.00000000,16.66666667",
            "n3,«a n a»,2,4,50.00000000,33.33333333",
            "n3,«b a n»,1,4,25.00000000,16.66666667",
            "n3,«n a n»,1,4,25.00000000,16.66666667",
            "s1,«a a»,2,4,50.00000000,33.33333333",
            "s1,«b n»,1,4,25.00000000,16.66666667",
            "s1,«n n»,1,4,25.00000000,16.66666667",
        ])
    );
    // Dice qué contiene y el riesgo.
    for word in ["t.csv", "c@1", "n1, n2, n3, s1", "n-gramas", "partes de los textos"] {
        assert!(notes.contains(word), "{word}: {notes}");
    }
}
