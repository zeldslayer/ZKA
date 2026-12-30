//! Las órdenes.

use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::Path;

use crate::args::Args;
use crate::fail::Failure;
use crate::help;
use crate::project::Project;
use crate::query;
use crate::settings;
use crate::text::Lang;

mod analyze;
mod archive;
mod compare;
mod compose;
mod corpus;
mod effort;
mod exchange;
mod export;
mod external;
mod import;
mod keyboard;
mod profile;
mod project;
mod stats;

pub fn run(args: Args, lang: Lang) -> Result<(), Failure> {
    let help = lang.pick(help::ES, help::EN);
    if args.flag("--version") {
        if !args.only_version() {
            return Err(Failure::usage(
                lang.pick("--version va sin nada más", "--version goes alone"),
            ));
        }
        let version = env!("CARGO_PKG_VERSION");
        return Ok(writeln!(std::io::stdout(), "zka {version}")?);
    }
    if let Some(group) = args.group().and_then(|g| help::group(help, g, lang)) {
        args.allow(&[], lang)?;
        return Ok(write!(std::io::stdout(), "{group}")?);
    }
    if args.wants_help() {
        return Ok(write!(std::io::stdout(), "{help}")?);
    }
    // Sin grupo ni orden, con solo opciones generales, también es la ayuda.
    if args.positionals().is_empty() {
        args.allow(&[], lang)?;
        return Ok(write!(std::io::stdout(), "{help}")?);
    }
    // Los teclados son archivos sueltos: no necesitan proyecto.
    if args.positionals()[0] == "keyboard" {
        if args
            .positionals()
            .get(1)
            .is_some_and(|word| word == "analyze")
        {
            return analyze::run(&args, lang);
        }
        return keyboard::run(&args, lang);
    }
    // Los perfiles de esfuerzo tampoco.
    if args.positionals()[0] == "effort" {
        return effort::run(&args, lang);
    }
    let project = Project::locate(&args, lang)?;
    let words = args.positionals();
    let word = |at: usize| words.get(at).and_then(|word| word.to_str()).unwrap_or("");
    match (word(0), word(1), &words[words.len().min(2)..]) {
        ("project", "init", []) => {
            args.allow(&[], lang)?;
            project::init(&project, lang)
        }
        ("project", "info", []) => {
            args.allow(&[], lang)?;
            project::info(&project, lang)
        }
        ("project", "verify", []) => {
            args.allow(&[], lang)?;
            project::verify(&project, lang)
        }
        ("project", "backup", [destination]) => {
            args.allow(&[], lang)?;
            project::backup(&project, Path::new(destination), lang)
        }
        ("project", "export", [destination]) => {
            args.allow(&["--overwrite"], lang)?;
            archive::export(&project, Path::new(destination), &args, lang)
        }
        ("project", "import", [source]) => {
            args.allow(&[], lang)?;
            archive::import(&project, Path::new(source), lang)
        }
        ("corpus", "text", [name, text]) => {
            let (name, text) = (unicode(name, lang)?, unicode(text, lang)?);
            args.allow(&[settings::OPTIONS, &["--new-version"]].concat(), lang)?;
            corpus::text(&project, name, text, &args, lang)
        }
        ("corpus", "import", [name, paths @ ..]) if !paths.is_empty() => {
            let options = [import::FILE_OPTIONS, settings::OPTIONS, &["--new-version"]];
            args.allow(&options.concat(), lang)?;
            corpus::import(&project, unicode(name, lang)?, paths, &args, lang)
        }
        ("corpus", "add", [target, paths @ ..]) if !paths.is_empty() => {
            let options = [import::FILE_OPTIONS, &["--max-patterns"]];
            args.allow(&options.concat(), lang)?;
            corpus::add(&project, unicode(target, lang)?, paths, &args, lang)
        }
        ("corpus", "strip-fingerprints", [target]) => {
            args.allow(&[], lang)?;
            corpus::strip_fingerprints(&project, unicode(target, lang)?, lang)
        }
        ("corpus", "list", []) => {
            args.allow(&[], lang)?;
            corpus::list(&project, lang)
        }
        ("corpus", "rename", [name, new]) => {
            let (name, new) = (unicode(name, lang)?, unicode(new, lang)?);
            args.allow(&[], lang)?;
            corpus::rename(&project, name, new, lang)
        }
        ("corpus", "delete", [target]) => {
            let target = unicode(target, lang)?;
            args.allow(&["--yes"], lang)?;
            corpus::delete(&project, target, &args, lang)
        }
        ("compose", "mix", [name, weighted @ ..]) if !weighted.is_empty() => {
            args.allow(&["--allow-different-rules", "--new-version"], lang)?;
            let weighted = all_unicode(weighted, lang)?;
            compose::mix(&project, unicode(name, lang)?, &weighted, &args, lang)
        }
        ("compose", "sum", [name, corpora @ ..]) if !corpora.is_empty() => {
            args.allow(&["--new-version"], lang)?;
            let corpora = all_unicode(corpora, lang)?;
            compose::sum(&project, unicode(name, lang)?, &corpora, &args, lang)
        }
        ("compose", "list", []) => {
            args.allow(&[], lang)?;
            compose::list(&project, lang)
        }
        ("compose", "rename", [name, new]) => {
            args.allow(&[], lang)?;
            let (name, new) = (unicode(name, lang)?, unicode(new, lang)?);
            compose::rename(&project, name, new, lang)
        }
        ("compose", "delete", [target]) => {
            args.allow(&["--yes"], lang)?;
            compose::delete(&project, unicode(target, lang)?, &args, lang)
        }
        ("profile", "show", [target]) => {
            args.allow(&["--folds"], lang)?;
            let folds = args.text("--folds", lang)?;
            profile::show(&project, unicode(target, lang)?, folds, lang)
        }
        ("profile", "export", [target, destination]) => {
            args.allow(&["--overwrite", "--with-fingerprints"], lang)?;
            let target = unicode(target, lang)?;
            exchange::export(&project, target, Path::new(destination), &args, lang)
        }
        ("profile", "import", [source]) => {
            args.allow(&["--max-patterns", "--name", "--new-version"], lang)?;
            exchange::import(&project, Path::new(source), &args, lang)
        }
        ("profile", "compare", [a, b]) => {
            args.allow(&[], lang)?;
            let names = (unicode(a, lang)?, unicode(b, lang)?);
            profile::compare(&project, names, lang)
        }
        ("stats", "import", [name, file]) => {
            let name = unicode(name, lang)?;
            args.allow(external::OPTIONS, lang)?;
            external::import(&project, name, Path::new(file), &args, lang)
        }
        ("stats", "list", []) => {
            args.allow(&[], lang)?;
            external::list(&project, lang)
        }
        ("stats", "rename", [name, new]) => {
            let (name, new) = (unicode(name, lang)?, unicode(new, lang)?);
            args.allow(&[], lang)?;
            external::rename(&project, name, new, lang)
        }
        ("stats", "delete", [target]) => {
            let target = unicode(target, lang)?;
            args.allow(&["--yes"], lang)?;
            external::delete(&project, target, &args, lang)
        }
        ("stats", "compare", [a, b]) => {
            args.allow(query::OPTIONS, lang)?;
            let targets = (unicode(a, lang)?, unicode(b, lang)?);
            compare::compare(&project, targets, &args, lang)
        }
        ("stats", "export", [target, file]) => {
            let target = unicode(target, lang)?;
            args.allow(&export::options(), lang)?;
            export::export(&project, target, Path::new(file), &args, lang)
        }
        ("stats", "show", [target]) => {
            let target = unicode(target, lang)?;
            args.allow(query::OPTIONS, lang)?;
            stats::show(&project, target, &args, lang)
        }
        _ => Err(unknown(lang)),
    }
}

fn unknown(lang: Lang) -> Failure {
    Failure::usage(lang.pick(
        "orden desconocida o incompleta; consulta zka --help",
        "unknown or incomplete command; see zka --help",
    ))
}

/// Un argumento que no es una ruta.
fn unicode(argument: &OsStr, lang: Lang) -> Result<&str, Failure> {
    argument.to_str().ok_or_else(|| {
        Failure::usage(lang.pick(
            "un argumento no es Unicode válido",
            "an argument is not valid Unicode",
        ))
    })
}

fn all_unicode(arguments: &[OsString], lang: Lang) -> Result<Vec<&str>, Failure> {
    arguments.iter().map(|a| unicode(a, lang)).collect()
}
