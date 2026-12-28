//! `keyboard`: teclados en sus propios archivos (`zka_core::keyboard`).

use std::io::Write;
use std::path::Path;

use zka_core::keyboard::{Fingering, Keyboard, KeyboardError, Legend, Letters, Preset, Stagger};

use crate::args::Args;
use crate::cmd::unknown;
use crate::fail::{Failure, USAGE};
use crate::output::{self, Destination};
use crate::table;
use crate::text::{self, Lang};
use crate::{confirm, note};

pub fn run(args: &Args, lang: Lang) -> Result<(), Failure> {
    let words = args.positionals();
    let word = words.get(1).and_then(|word| word.to_str()).unwrap_or("");
    match (word, &words[words.len().min(2)..]) {
        ("presets", []) => {
            args.allow(&[], lang)?;
            presets(lang)
        }
        ("new", [file]) => {
            args.allow(
                &[
                    "--fingering",
                    "--letters",
                    "--name",
                    "--overwrite",
                    "--preset",
                ],
                lang,
            )?;
            new(Path::new(file), args, lang)
        }
        _ => Err(unknown(lang)),
    }
}

/// Un error del modelo ante lo que pide el usuario.
fn refused(error: KeyboardError, lang: Lang) -> Failure {
    Failure::new(USAGE, text::keyboard_error(&error, lang))
}

fn yes_or_no(value: bool, lang: Lang) -> &'static str {
    if value {
        lang.pick("sí", "yes")
    } else {
        lang.pick("no", "no")
    }
}

fn stagger(stagger: Stagger, lang: Lang) -> &'static str {
    match stagger {
        Stagger::Row => lang.pick("filas", "row"),
        Stagger::Column => lang.pick("columnas", "column"),
        Stagger::None => lang.pick("ninguno", "none"),
    }
}

fn presets(lang: Lang) -> Result<(), Failure> {
    let header = lang.pick(
        ["nombre", "teclas", "desplazamiento", "partido", "letras"],
        ["name", "keys", "stagger", "split", "letters"],
    );
    let mut rows = vec![header.map(str::to_owned).to_vec()];
    for preset in Preset::ALL {
        let (built, _) = preset
            .build(Letters::None, Fingering::Traditional)
            .map_err(|error| refused(error, lang))?;
        rows.push(vec![
            preset.name().to_owned(),
            built.keys().len().to_string(),
            stagger(preset.stagger(), lang).to_owned(),
            yes_or_no(preset.split(), lang).to_owned(),
            preset.letters().name().to_owned(),
        ]);
    }
    Ok(table::aligned(
        &mut std::io::stdout().lock(),
        rows.into_iter(),
    )?)
}

/// El valor de una opción que es uno de unos nombres.
fn choice<T>(
    args: &Args,
    name: &str,
    read: impl Fn(&str) -> Option<T>,
    admitted: &str,
    lang: Lang,
) -> Result<Option<T>, Failure> {
    let Some(value) = args.text(name, lang)? else {
        return Ok(None);
    };
    let found = read(value).map(Some);
    found.ok_or_else(|| {
        let what = lang.pick("valor no válido de", "invalid value of");
        Failure::usage(format!("{what} {name}: {admitted}"))
    })
}

/// Escribe el teclado en su archivo.
fn save(keyboard: &Keyboard, file: &Path, overwrite: bool, lang: Lang) -> Result<(), Failure> {
    let destination = Destination {
        path: file,
        overwrite,
        keep: None,
    };
    output::write(destination, lang, |out| {
        Ok(out.write_all(keyboard.to_json().as_bytes())?)
    })
}

/// Una letra como se lee, y un rótulo entre `‹ ›`.
fn shown(legend: &Legend) -> String {
    match legend {
        Legend::Text(text) if text == " " => "␠".to_owned(),
        Legend::Text(text) => table::visible(text),
        Legend::Label(label) => format!("‹{}›", table::visible(label)),
    }
}

fn new(file: &Path, args: &Args, lang: Lang) -> Result<(), Failure> {
    let names: Vec<&str> = Preset::ALL.iter().map(|preset| preset.name()).collect();
    let names = names.join("|");
    let preset = choice(args, "--preset", Preset::from_name, &names, lang)?;
    let preset = preset.ok_or_else(|| {
        let what = lang.pick("falta", "missing");
        Failure::usage(format!("{what} --preset {names}"))
    })?;
    let letters = choice(
        args,
        "--letters",
        Letters::from_name,
        "spanish|us|japanese|none",
        lang,
    )?;
    let letters = letters.unwrap_or(preset.letters());
    let fingering = |name: &str| match name {
        "traditional" => Some(Fingering::Traditional),
        "symmetric" => Some(Fingering::Symmetric),
        _ => None,
    };
    let fingering = choice(
        args,
        "--fingering",
        fingering,
        "traditional|symmetric",
        lang,
    )?;
    let (mut built, unplaced) = preset
        .build(letters, fingering.unwrap_or(Fingering::Traditional))
        .map_err(|error| refused(error, lang))?;
    if let Some(name) = args.text("--name", lang)? {
        built.rename(name).map_err(|error| refused(error, lang))?;
    }
    save(&built, file, args.flag("--overwrite"), lang)?;
    let [what, keys, with] = lang.pick(
        ["creado", "teclas", "letras"],
        ["created", "keys", "letters"],
    );
    let count = built.keys().len();
    let file = file.display();
    confirm(
        &format!(
            "{what}: {file} ({}, {count} {keys}, {with} {})",
            preset.name(),
            letters.name()
        ),
        lang,
    );
    if !unplaced.is_empty() {
        let what = lang.pick("aviso: sin sitio", "warning: no key for");
        let listed: Vec<String> = unplaced.iter().map(shown).collect();
        note(&format!("{what}: {}", listed.join(" ")));
    }
    Ok(())
}
