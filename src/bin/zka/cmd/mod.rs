//! Las órdenes.

use std::io::Write;

use crate::args::Args;
use crate::fail::Failure;
use crate::help;
use crate::project::Project;
use crate::text::Lang;

mod corpus;
mod stats;

const STATS: &[&str] = &["--decimal-separator", "--decimals", "--family", "--plain"];

pub fn run(args: Args, lang: Lang) -> Result<(), Failure> {
    if args.wants_help() {
        return Ok(write!(
            std::io::stdout(),
            "{}",
            lang.pick(help::ES, help::EN)
        )?);
    }
    if args.flag("--version") {
        let version = env!("CARGO_PKG_VERSION");
        return Ok(writeln!(std::io::stdout(), "zka {version}")?);
    }
    let words: Vec<&str> = args
        .positionals()
        .iter()
        .map(|word| {
            word.to_str().ok_or_else(|| {
                Failure::usage(lang.pick(
                    "un argumento no es Unicode válido",
                    "an argument is not valid Unicode",
                ))
            })
        })
        .collect::<Result<_, _>>()?;
    let project = Project::locate(&args)?;
    match words.as_slice() {
        ["corpus", "text", name, text] => {
            args.allow(&["--new-version"], lang)?;
            corpus::text(&project, name, text, &args, lang)
        }
        ["stats", "show", target] => {
            args.allow(STATS, lang)?;
            stats::show(&project, target, &args, lang)
        }
        _ => Err(Failure::usage(lang.pick(
            "orden desconocida o incompleta; consulta zka --help",
            "unknown or incomplete command; see zka --help",
        ))),
    }
}
