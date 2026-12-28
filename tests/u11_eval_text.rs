//! U11-B: lo que se dice del texto: mayúsculas seguidas e inicios de línea.

mod u11_eval_common;
use u11_eval_common::{board, counts_of, evaluate, exact, text};
use zka_core::composite::{Composite, Processing};
use zka_core::evaluation::{analyze, Amount, Analysis, Frequencies, Options, Starts};
use zka_core::keyboard::Finger::Lp;
use zka_core::keyboard::Keyboard;
use zka_core::statistics::Family;

#[allow(dead_code)]
mod u5_common;

fn any() -> Keyboard {
    board(&[("C01", Lp, text("a"))])
}

fn capitals(found: &Analysis) -> [Option<u128>; 3] {
    let found = found.capitals();
    [found.total, found.in_runs, found.runs].map(|amount| amount.and_then(Amount::count))
}

/// Rachas `ABC` y `ÑÉ`; `D` y `E` sueltas, y dos documentos no se unen.
#[test]
fn capitals_in_a_row_are_counted_whatever_the_keyboard_writes() {
    let counts = counts_of(
        &["ABC ÑÉ D1E", "F", "G"],
        &[Family::Unigrams, Family::Bigrams, Family::Trigrams],
    );
    let found = analyze(
        &any(),
        &Frequencies::from_counts(&counts),
        &Options::default(),
    )
    .unwrap();
    assert_eq!(capitals(&found), [Some(9), Some(5), Some(2)]);
    // Sin trigramas no se sabe cuántas van seguidas; sin parejas, ninguna.
    let counts = counts_of(&["AB"], &[Family::Unigrams, Family::Bigrams]);
    let found = analyze(
        &any(),
        &Frequencies::from_counts(&counts),
        &Options::default(),
    )
    .unwrap();
    assert_eq!(capitals(&found), [Some(2), None, None]);
    let counts = counts_of(&["A b"], &[Family::Unigrams, Family::Bigrams]);
    let found = analyze(
        &any(),
        &Frequencies::from_counts(&counts),
        &Options::default(),
    )
    .unwrap();
    assert_eq!(capitals(&found), [Some(1), Some(0), Some(0)]);
    let counts = counts_of(&["AB"], &[Family::Unigrams]);
    let found = analyze(
        &any(),
        &Frequencies::from_counts(&counts),
        &Options::default(),
    )
    .unwrap();
    assert_eq!(capitals(&found), [Some(2), None, None]);
    let counts = counts_of(&["AB"], &[Family::Bigrams]);
    let found = analyze(
        &any(),
        &Frequencies::from_counts(&counts),
        &Options::default(),
    )
    .unwrap();
    assert_eq!(capitals(&found), [None, None, None]);
}

fn starts(written: &str) -> Starts {
    evaluate(&any(), written, &Options::default())
        .starts()
        .clone()
}

#[test]
fn a_grapheme_that_starts_too_many_lines_is_reported() {
    // 100 inicios, 40 con `-`.
    let written = |dashes: usize, others: usize| {
        let mut written = "x".to_owned();
        written.push_str(&"\n-".repeat(dashes));
        for at in 0..others {
            written.push('\n');
            written.push(char::from(b'a' + (at % 3) as u8));
        }
        written
    };
    let Starts::Dominant { grapheme, part } = starts(&written(40, 60)) else {
        panic!()
    };
    assert_eq!(grapheme, "-");
    assert_eq!(
        (part.part.count(), part.whole.count()),
        (Some(40), Some(100))
    );
    assert_eq!(starts(&written(39, 61)), Starts::Spread);
    assert_eq!(starts(&written(40, 59)), Starts::Few);
    assert_eq!(starts("ab"), Starts::NoLineBreaks);
    let counts = counts_of(&["a\nb"], &[Family::Unigrams]);
    let found = analyze(
        &any(),
        &Frequencies::from_counts(&counts),
        &Options::default(),
    )
    .unwrap();
    assert_eq!(found.starts(), &Starts::Unavailable);
}

/// Una mezcla no tiene conteos con los que saber si hay cien inicios.
#[test]
fn a_mix_cannot_tell_how_many_lines_start() {
    let families = [Family::Unigrams, Family::Bigrams];
    let profile = u5_common::build(u5_common::configuration(&families), 4, &["a\nA"]);
    let component = u5_common::component("x", profile);
    let mix = Composite::mix(vec![(component, 1.0)], Processing::MustMatch).unwrap();
    let found = analyze(
        &any(),
        &Frequencies::from_composite(&mix),
        &Options::default(),
    )
    .unwrap();
    assert_eq!(found.starts(), &Starts::Unavailable);
    assert_eq!(found.capitals().total, Some(Amount::Rate(1.0 / 3.0)));
}

/// Una línea en blanco no es un inicio: el par de dos saltos no cuenta.
#[test]
fn a_blank_line_is_not_a_line_start() {
    let written: String = (0..300).map(|n| format!("- punto {n}\n\n")).collect();
    let Starts::Dominant { grapheme, part } = starts(&format!("- punto\n{written}")) else {
        panic!("un grafema empieza casi todas las líneas");
    };
    assert_eq!(grapheme, "-");
    assert_eq!(exact(Some(part)), (300, 300));
    // El umbral se mira sobre los inicios que cuentan: 99 y muchas en blanco.
    assert_eq!(starts(&format!("a{}", "\n\nb".repeat(99))), Starts::Few);
}
