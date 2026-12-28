//! La línea de órdenes separada en posicionales y opciones.

use std::ffi::OsString;

use crate::fail::Failure;
use crate::text::Lang;

/// Opciones conocidas y si llevan valor.
const OPTIONS: [(&str, bool); 2] = [("--family", true), ("--plain", false)];

#[derive(Debug, Default)]
pub struct Args {
    positionals: Vec<OsString>,
    options: Vec<(&'static str, OsString)>,
}

impl Args {
    pub fn parse(arguments: Vec<OsString>, lang: Lang) -> Result<Self, Failure> {
        let mut args = Self::default();
        let mut rest = arguments.into_iter();
        while let Some(argument) = rest.next() {
            let Some(name) = argument.to_str().filter(|a| a.starts_with("--")) else {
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
            args.options.push((name, value));
        }
        Ok(args)
    }

    pub fn positionals(&self) -> &[OsString] {
        &self.positionals
    }

    pub fn flag(&self, name: &str) -> bool {
        self.options.iter().any(|option| option.0 == name)
    }

    pub fn value(&self, name: &str) -> Option<&OsString> {
        let found = self.options.iter().find(|option| option.0 == name);
        found.map(|option| &option.1)
    }
}
