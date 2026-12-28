//! `zka`: el programa de consola. Solo usa la biblioteca pública; no calcula
//! fórmulas: pide, ordena, redondea y presenta.

use std::io::Write;
use std::process::ExitCode;

mod args;
mod cmd;
mod fail;
mod help;
mod number;
mod table;
mod text;

use args::Args;
use fail::Failure;
use text::Lang;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            let _ = writeln!(std::io::stderr(), "zka: {}", failure.message);
            ExitCode::from(failure.code)
        }
    }
}

fn run() -> Result<(), Failure> {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let lang = Lang::detect(&arguments)?;
    cmd::run(Args::parse(arguments, lang)?, lang)
}
