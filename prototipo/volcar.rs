//! PROTOTIPO DESECHABLE (Q51): escribe en JSON los conteos n1, n2 y n3 de un archivo.
//!
//! `cargo run --release --example volcar -- ARCHIVO`

use std::fmt::Write as _;
use std::fs::File;

use zka_core::corpus::{Action, Profile};
use zka_core::import::{analyze, EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::statistics::Family;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("uso: volcar ARCHIVO")?;
    let options = Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Reject,
        max_text_bytes: usize::MAX,
    };
    let limits = Limits {
        max_grapheme_bytes: 1 << 16,
        max_entries: 10_000_000,
    };
    let families = [
        ("n1", Family::Unigrams),
        ("n2", Family::Bigrams),
        ("n3", Family::Trigrams),
    ];
    let profile = Profile::new([("\n", Action::Boundary)])?;
    let counts = analyze(
        [(File::open(&path)?, options)],
        &profile,
        &families.map(|(_, family)| family),
        &limits,
    )
    .map_err(|error| format!("{path}: {}", error.cause))?
    .counts;

    let mut json = format!("{{\"N\":{}", counts.graphemes());
    for (name, family) in families {
        let counted = counts.family(family).ok_or("familia sin contar")?;
        write!(json, ",\"{name}\":[")?;
        for (index, (pattern, count)) in counted.patterns().iter().enumerate() {
            let separator = if index == 0 { "" } else { "," };
            let graphemes: Vec<String> = pattern.iter().map(|g| quoted(g)).collect();
            write!(json, "{separator}[[{}],{count}]", graphemes.join(","))?;
        }
        json.push(']');
    }
    json.push('}');
    println!("{json}");
    Ok(())
}

/// Cadena JSON.
fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
