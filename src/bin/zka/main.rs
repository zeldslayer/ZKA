//! `zka`: el programa de consola. Solo usa la biblioteca pública; no calcula
//! fórmulas: pide, ordena, redondea y presenta.

use std::io::Write;
use std::process::ExitCode;

mod args;
mod cmd;
mod fail;
mod help;
mod input;
mod number;
mod progress;
mod project;
mod query;
mod rules;
mod settings;
mod source;
mod table;
mod target;
mod text;

use args::Args;
use text::Lang;

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let (lang, result) = match Lang::detect(&arguments) {
        Ok(lang) => (
            lang,
            Args::parse(arguments, lang).and_then(|args| cmd::run(args, lang)),
        ),
        Err(failure) => (Lang::Es, Err(failure)),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        // Quien lee ya no quiere más, como con `| head`.
        Err(failure) if failure.closed_output() => ExitCode::SUCCESS,
        Err(failure) => {
            note(&format!("zka: {}", failure.message(lang)));
            ExitCode::from(failure.code())
        }
    }
}

/// Todo lo que no son datos. Si el canal de errores está cerrado, se pierde.
pub fn note(text: &str) {
    let _ = writeln!(std::io::stderr(), "{text}");
}
