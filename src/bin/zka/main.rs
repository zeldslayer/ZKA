//! `zka`: el programa de consola. Solo usa la biblioteca pública; no calcula
//! fórmulas: pide, ordena, redondea y presenta.

use std::io::Write;
use std::process::ExitCode;

mod args;
mod cmd;
mod fail;
mod help;
mod text;

use args::Args;
use fail::Failure;
use text::Lang;

fn main() -> ExitCode {
    let lang = Lang::Es;
    match run(lang) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            let _ = writeln!(std::io::stderr(), "zka: {}", failure.message);
            ExitCode::from(failure.code)
        }
    }
}

fn run(lang: Lang) -> Result<(), Failure> {
    let args = Args::parse(std::env::args_os().skip(1).collect(), lang)?;
    cmd::run(args, lang)
}
