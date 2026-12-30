//! La línea de órdenes separada en posicionales y opciones.

use std::ffi::{OsStr, OsString};

use crate::fail::Failure;
use crate::text::{self, Lang};

/// Las que valen para cualquier orden.
const GLOBAL: [&str; 4] = ["--help", "--lang", "--project", "--version"];

/// Las que se pueden repetir.
const REPEATABLE: [&str; 4] = ["--boundary", "--help", "--key", "--remove"];

/// Opciones conocidas y si llevan valor.
const OPTIONS: [(&str, bool); 64] = [
    ("--add", false),
    ("--allow-different-rules", false),
    ("--ascending", false),
    ("--boundary", true),
    ("--caps-lock", false),
    ("--clear", false),
    ("--complete", false),
    ("--contains", true),
    ("--dead", true),
    ("--decimal-separator", true),
    ("--decimals", true),
    ("--effort", true),
    ("--delimiter", true),
    ("--encoding", true),
    ("--families", true),
    ("--family", true),
    ("--fingering", true),
    ("--folds", true),
    ("--format", true),
    ("--function", true),
    ("--help", false),
    ("--hold-layer", true),
    ("--invisible", false),
    ("--key", true),
    ("--label", true),
    ("--lang", true),
    ("--layer", true),
    ("--letters", true),
    ("--level", true),
    ("--limit", true),
    ("--lines", false),
    ("--literal", false),
    ("--lsb", true),
    ("--max-patterns", true),
    ("--name", true),
    ("--new-version", false),
    ("--no-fingerprints", false),
    ("--numpad", false),
    ("--offset", true),
    ("--overwrite", false),
    ("--partitions", true),
    ("--pattern", true),
    ("--pattern-column", true),
    ("--plain", false),
    ("--preset", true),
    ("--project", true),
    ("--remove", true),
    ("--replace-invalid", false),
    ("--report", true),
    ("--rest", false),
    ("--scope", true),
    ("--shift", true),
    ("--shared-thumb", false),
    ("--size", true),
    ("--sort", true),
    ("--source", true),
    ("--thumbs", true),
    ("--total", true),
    ("--value-column", true),
    ("--values", true),
    ("--version", false),
    ("--with-fingers", false),
    ("--with-fingerprints", false),
    ("--yes", false),
];

/// Lo escrito como opción y el valor que lleve pegado, como en `--limit=5`.
/// `None` si es un posicional.
fn written(argument: &OsStr) -> Option<(String, Option<OsString>)> {
    if argument == "-h" {
        return Some(("--help".to_owned(), None));
    }
    let joined = split(argument).filter(|(name, _)| name.starts_with("--"));
    if let Some((name, value)) = joined {
        return Some((name, Some(value)));
    }
    let dashed = argument.to_str()?;
    (dashed.len() > 1 && dashed.starts_with('-')).then(|| (dashed.to_owned(), None))
}

/// Las dos partes de un argumento con `=`; el valor puede no ser Unicode.
#[cfg(unix)]
fn split(argument: &OsStr) -> Option<(String, OsString)> {
    use std::os::unix::ffi::OsStrExt;
    let bytes = argument.as_bytes();
    let at = bytes.iter().position(|byte| *byte == b'=')?;
    let name = String::from_utf8(bytes[..at].to_vec()).ok()?;
    Some((name, OsStr::from_bytes(&bytes[at + 1..]).to_owned()))
}

#[cfg(windows)]
fn split(argument: &OsStr) -> Option<(String, OsString)> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    let units: Vec<u16> = argument.encode_wide().collect();
    let at = units.iter().position(|unit| *unit == u16::from(b'='))?;
    let name = String::from_utf16(&units[..at]).ok()?;
    Some((name, OsString::from_wide(&units[at + 1..])))
}

/// El nombre de la opción y si lleva valor.
fn known(name: &str) -> Option<(&'static str, bool)> {
    OPTIONS.iter().find(|option| option.0 == name).copied()
}

/// El valor de `--lang`, con las opciones leídas como en [`Args::parse`].
pub fn language(arguments: &[OsString]) -> Option<OsString> {
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        if argument == "--" {
            break;
        }
        let Some((name, joined)) = written(argument) else {
            continue;
        };
        if let Some((name, true)) = known(&name) {
            let value = joined.or_else(|| rest.next().cloned());
            if name == "--lang" {
                return value;
            }
        }
    }
    None
}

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
            let Some((name, joined)) = written(&argument) else {
                args.positionals.push(argument);
                continue;
            };
            let Some((name, valued)) = known(&name) else {
                let what = lang.pick("opción desconocida", "unknown option");
                let how = lang.pick(
                    "un texto que empieza por - va tras -- ; un valor, como --opción=valor",
                    "text starting with - goes after -- ; a value, as in --option=value",
                );
                return Err(Failure::usage(format!("{what}: {name} ({how})")));
            };
            let value = match (valued, joined) {
                (true, Some(value)) => value,
                (true, None) => rest.next().ok_or_else(|| {
                    let what = lang.pick("falta el valor de", "missing value for");
                    Failure::usage(format!("{what} {name}"))
                })?,
                (false, None) => OsString::new(),
                (false, Some(_)) => {
                    let what = lang.pick("opción que no lleva valor", "option takes no value");
                    return Err(Failure::usage(format!("{what}: {name}")));
                }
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

    /// Se escribió `--version` y nada más.
    pub fn only_version(&self) -> bool {
        let options = self.options.iter().map(|option| option.0);
        self.positionals.is_empty() && self.literal.is_none() && options.eq(["--version"])
    }

    /// La palabra de `zka GRUPO` o `zka GRUPO help`.
    pub fn group(&self) -> Option<&str> {
        if self.literal.is_some() || self.flag("--help") {
            return None;
        }
        match self.positionals.as_slice() {
            [group] => group.to_str(),
            [group, help] if help == "help" => group.to_str(),
            _ => None,
        }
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
