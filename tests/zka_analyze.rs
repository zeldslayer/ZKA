//! `zka keyboard analyze` (U11-C).

mod zka_common;
use zka_common::Dir;

/// Un teclado iso español en `k.json` y un corpus `c` con ese texto.
fn ready(name: &str, written: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["keyboard", "new", "k.json", "--preset", "iso"]);
    dir.ok(&["corpus", "text", "c", written]);
    dir
}

fn analyze(dir: &Dir, options: &[&str]) -> String {
    let arguments = ["keyboard", "analyze", "k.json", "c"];
    dir.ok(&[&arguments[..], options].concat())
}

/// La fila que empieza por `name`, con las columnas unidas por `|`.
#[track_caller]
fn row(output: &str, name: &str) -> String {
    let found = output.lines().find(|line| line.trim_start().starts_with(name));
    let line = found.unwrap_or_else(|| panic!("{name}: {output}"));
    let cells = line.split("  ").map(str::trim).filter(|cell| !cell.is_empty());
    cells.collect::<Vec<_>>().join("|")
}

/// `Hola mundo` son 10 grafemas y 11 pulsaciones: `H` lleva Shift.
#[test]
fn it_says_what_was_analysed_and_the_figures() {
    let dir = ready("analizar", "Hola mundo");
    let output = analyze(&dir, &[]);
    for said in ["iso", "k.json", "c@1", "Ámbito", "Unicode"] {
        assert!(output.contains(said), "{said}: {output}");
    }
    assert_eq!(row(&output, "Grafemas escritos"), "Grafemas escritos|10 de 10|100,00 %");
    assert_eq!(row(&output, "Grafemas distintos"), "Grafemas distintos|9 de 9|100,00 %");
    assert_eq!(row(&output, "Meñique izquierdo (LP)"), "Meñique izquierdo (LP)|2|18,18 %");
    assert_eq!(row(&output, "Pulgar derecho (RT)"), "Pulgar derecho (RT)|1|9,09 %");
    assert_eq!(row(&output, "Total"), "Total|11|100,00 %");
    assert_eq!(row(&output, "Pulsaciones por carácter"), "Pulsaciones por carácter|1,10");
    // 10 pares de pulsaciones y 9 tríos.
    assert_eq!(row(&output, "SKB"), "SKB: la misma tecla dos veces seguidas|0|0 %|0");
    assert!(output.contains("community.roll_in"), "{output}");
    assert!(output.contains("SFS a 1"), "{output}");
}

#[test]
fn what_is_missing_is_listed_most_frequent_first() {
    let dir = ready("faltan", "a¤¤a§§§∑");
    let output = analyze(&dir, &[]);
    assert_eq!(row(&output, "Grafemas escritos"), "Grafemas escritos|2 de 8|25,00 %");
    let at = |wanted: &str| output.find(wanted).unwrap_or_else(|| panic!("{output}"));
    assert!(at("§") < at("¤") && at("¤") < at("∑"));
    assert_eq!(row(&output, "§"), "§|3");
    let output = analyze(&dir, &["--scope", "alphabetic"]);
    assert_eq!(row(&output, "Grafemas escritos"), "Grafemas escritos|2 de 2|100,00 %");
    assert_eq!(row(&output, "Del texto entero"), "Del texto entero|2 de 8|25,00 %");
}
