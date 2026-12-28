//! La línea de órdenes separada en posicionales y opciones.

use std::ffi::OsString;

use crate::fail::Failure;
use crate::text::{self, Lang};

/// Las que valen para cualquier orden.
const GLOBAL: [&str; 4] = ["--help", "--lang", "--project", "--version"];

/// Las que se pueden repetir.
const REPEATABLE: [&str; 3] = ["--boundary", "--help", "--remove"];

/// Opciones conocidas y si llevan valor.
const OPTIONS: [(&str, bool); 27] = [
    ("--allow-different-rules", false),
    ("--ascending", false),
    ("--boundary", true),
    ("--contains", true),
    ("--decimal-separator", true),
    ("--decimals", true),
    ("--encoding", true),
    ("--families", true),
    ("--family", true),
    ("--help", false),
    ("--invisible", false),
    ("--lang", true),
    ("--limit", true),
    ("--lines", false),
    ("--max-patterns", true),
    ("--new-version", false),
    ("--no-fingerprints", false),
    ("--offset", true),
    ("--partitions", true),
    ("--pattern", true),
    ("--plain", false),
    ("--project", true),
    ("--remove", true),
    ("--replace-invalid", false),
    ("--sort", true),
    ("--version", false),
    ("--yes", false),
];

#[derive(Debug, Default)]
pub struct Args {
    positionals: Vec<OsString>,
    options: Vec<(&'static str, OsString)>,
    /// Desde qué posicional se escribió después de `--`.
    literal: Option<usize>,
}

impl Args {
    pub fn parse(arguments: Vec<OsString>, lang: Lang) -> Result<Self, Failure> {
        let mut args = Self::default();
        let mut rest = arguments.into_iter();
        while let Some(argument) = rest.next() {
            if argument == "--" {
                args.literal = Some(args.positionals.len());
                args.positionals.extend(rest.by_ref());
                continue;
            }
            if argument == "-h" {
                args.options.push(("--help", OsString::new()));
                continue;
            }
            let dashed = |a: &&str| a.len() > 1 && a.starts_with('-');
            let Some(name) = argument.to_str().filter(dashed) else {
                args.positionals.push(argument);
                continue;
            };
            let Some(&(name, valued)) = OPTIONS.iter().find(|option| option.0 == name) else {
                let what = lang.pick("opción desconocida", "unknown option");
                return Err(Failure::usage(format!("{what}: {name}")));
            };
            let value = if valued {
                rest.next().ok_or_else(|| {
                    let what = lang.pick("falta el valor de", "missing value for");
                    Failure::usage(format!("{what} {name}"))
                })?
            } else {
                OsString::new()
            };
            if args.flag(name) && !REPEATABLE.contains(&name) {
                let what = lang.pick("opción repetida", "repeated option");
                return Err(Failure::usage(format!("{what}: {name}")));
            }
            args.options.push((name, value));
        }
        Ok(args)
    }

    /// Falla si hay alguna opción que no es de la orden.
    pub fn allow(&self, accepted: &[&str], lang: Lang) -> Result<(), Failure> {
        let mut names = self.options.iter().map(|option| option.0);
        match names.find(|name| !GLOBAL.contains(name) && !accepted.contains(name)) {
            None => Ok(()),
            Some(name) => {
                let what = lang.pick(
                    "opción que no es de esta orden",
                    "option not for this command",
                );
                Err(Failure::usage(format!("{what}: {name}")))
            }
        }
    }

    pub fn positionals(&self) -> &[OsString] {
        &self.positionals
    }

    /// Se pide la ayuda: sin argumentos, con la opción o con `help` en el lugar
    /// del grupo o de la orden.
    pub fn wants_help(&self) -> bool {
        let written = self.literal.unwrap_or(usize::MAX).min(2);
        let word = self
            .positionals
            .iter()
            .take(written)
            .any(|word| word == "help");
        let nothing = self.positionals.is_empty() && self.options.is_empty();
        nothing || word || self.flag("--help")
    }

    pub fn flag(&self, name: &str) -> bool {
        self.options.iter().any(|option| option.0 == name)
    }

    pub fn value(&self, name: &str) -> Option<&OsString> {
        let found = self.options.iter().find(|option| option.0 == name);
        found.map(|option| &option.1)
    }

    /// Los valores de una opción repetible.
    pub fn values<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a OsString> {
        let given = self.options.iter().filter(move |option| option.0 == name);
        given.map(|option| &option.1)
    }

    /// El valor de una opción que no es una ruta.
    pub fn text(&self, name: &str, lang: Lang) -> Result<Option<&str>, Failure> {
        let value = self.value(name);
        value
            .map(|value| value.to_str().ok_or_else(|| text::invalid(name, lang)))
            .transpose()
    }
}
