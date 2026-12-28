//! `zka`: el programa de consola. Solo usa la biblioteca pública; no calcula
//! fórmulas: pide, ordena, redondea y presenta.

use std::io::{ErrorKind, Write};
use std::process::ExitCode;

mod args;
mod cmd;
mod fail;
mod help;
mod input;
mod output;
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
use zka_core::presentation::number;

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let (lang, result) = match text::detect_language(&arguments) {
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

/// La confirmación de una orden ya hecha: si no se puede escribir, la orden
/// sigue hecha y se avisa. Que quien lee se haya ido no es motivo de aviso.
pub fn confirm(text: &str, lang: Lang) {
    match writeln!(std::io::stdout(), "{}", table::visible(text)) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            let what = lang.pick(
                "aviso: la orden se hizo, pero no se pudo escribir la confirmación",
                "warning: the command was done, but its confirmation could not be written",
            );
            note(&format!("{what}: {error}"));
        }
        _ => {}
    }
}

/// Todo lo que no son datos. Si el canal de errores está cerrado, se pierde.
pub fn note(text: &str) {
    let _ = writeln!(std::io::stderr(), "{}", table::visible(text));
}
