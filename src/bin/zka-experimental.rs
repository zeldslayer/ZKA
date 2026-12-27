//! CLI experimental de U1: `zka-experimental TEXTO [n1|n2|n3|sD ...]`.
//!
//! Solo expone el núcleo para probarlo; no es la CLI de V1.

use std::io::Write;
use std::process::ExitCode;

use zka_core::corpus::{process, Document, Profile};
use zka_core::import::manual;
use zka_core::statistics::{count, Counts, Family};

const USAGE: &str =
    "uso: zka-experimental TEXTO [n1|n2|n3|sD ...]  (D: grafemas intermedios, desde 1)";

fn main() -> ExitCode {
    let (text, families) = match parse(std::env::args_os().skip(1)) {
        Ok(request) => request,
        Err(message) => return fail(2, &format!("{message}\n{USAGE}")),
    };
    let manual = match manual(&[&text]) {
        Ok(manual) => manual,
        Err(error) => return fail(1, &error.to_string()),
    };
    if manual.had_byte_order_mark {
        eprintln!("aviso: se retiró la marca U+FEFF inicial");
    }
    let document = Document::from_segments(manual.segments);
    let corpus = process(&[document], &Profile::default());
    match count(&corpus, &families) {
        Ok(counts) => match std::io::stdout().write_all(table(&counts, &families).as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => fail(1, &error.to_string()),
        },
        Err(error) => fail(1, &error.to_string()),
    }
}

fn fail(code: u8, message: &str) -> ExitCode {
    eprintln!("{message}");
    ExitCode::from(code)
}

fn parse(
    arguments: impl Iterator<Item = std::ffi::OsString>,
) -> Result<(String, Vec<Family>), String> {
    let mut arguments = arguments.map(|argument| {
        argument
            .into_string()
            .map_err(|_| "un argumento no es Unicode válido".to_owned())
    });
    let text = arguments.next().ok_or("falta el texto")??;
    let mut families = arguments
        .map(|name| name.and_then(|name| family(&name)))
        .collect::<Result<Vec<_>, _>>()?;
    if families.is_empty() {
        families.push(Family::Unigrams);
    }
    families.sort();
    families.dedup();
    Ok((text, families))
}

fn family(name: &str) -> Result<Family, String> {
    let skipgrams = || name.strip_prefix('s')?.parse().ok().map(Family::Skipgrams);
    match name {
        "n1" => Some(Family::Unigrams),
        "n2" => Some(Family::Bigrams),
        "n3" => Some(Family::Trigrams),
        _ => skipgrams(),
    }
    .ok_or_else(|| format!("familia no reconocida: {name}"))
}

fn table(counts: &Counts, families: &[Family]) -> String {
    let mut output = String::from("familia\tconteo\ttotal\tpatrón\n");
    for family in families {
        let name = match family {
            Family::Skipgrams(between) => format!("s{between}"),
            _ => format!("n{}", family.pattern_length()),
        };
        let counted = counts.family(*family).expect("la familia se solicitó");
        for (pattern, count) in counted.patterns() {
            let graphemes: Vec<_> = pattern.iter().map(|grapheme| escape(grapheme)).collect();
            output += &format!(
                "{name}\t{count}\t{}\t{}\n",
                counted.windows(),
                graphemes.join("\t")
            );
        }
    }
    output
}

/// Escapa `\` y los caracteres de control para no romper filas ni columnas.
fn escape(grapheme: &str) -> String {
    grapheme
        .chars()
        .map(|c| match c {
            '\\' => "\\\\".to_owned(),
            c if c.is_control() => format!("\\u{{{:x}}}", u32::from(c)),
            c => c.to_string(),
        })
        .collect()
}
