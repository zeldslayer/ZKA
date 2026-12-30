//! `zka effort`: los perfiles de esfuerzo. No calcula nada: lee, cambia y
//! escribe por `zka_core::effort`.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use zka_core::effort::{
    data_folder, factory_named, written, Damage, Damaged, Factory, Profile, Store, StoreError,
    CELLS, DATA_VARIABLE, MAX_BYTES, TABLES,
};
use zka_core::files;
use zka_core::keyboard::Finger;
use zka_core::presentation::{
    damage_sentence, factory_origin, finger_name, formula_name, profile_name, profile_read_error,
    set_error, store_error, Writer,
};

use crate::args::Args;
use crate::cmd::unicode;
use crate::fail::{Failure, CONFLICT, INVALID, MISSING, SYSTEM, USAGE};
use crate::number::Format;
use crate::text::Lang;
use crate::{confirm, note, table};

fn writer(lang: Lang) -> Writer {
    Writer {
        lang,
        format: Format {
            decimals: 2,
            separator: lang.pick(',', '.'),
        },
    }
}

/// Los de la carpeta `datos` de junto al programa, o de `ZKA_DATA`.
fn store(lang: Lang) -> Result<Store, Failure> {
    let program = std::env::current_exe().ok();
    let folder = program.as_deref().and_then(Path::parent).ok_or_else(|| {
        Failure::new(
            SYSTEM,
            lang.pick(
                "no se sabe en qué carpeta está el programa",
                "the folder of the program is unknown",
            ),
        )
    })?;
    let data = data_folder(folder, std::env::var_os(DATA_VARIABLE));
    Ok(Store::new(&data))
}

fn refused(error: StoreError, lang: Lang) -> Failure {
    let code = match error {
        StoreError::Name => USAGE,
        StoreError::Missing(_) => MISSING,
        StoreError::Taken(_) | StoreError::Factory(_) | StoreError::Exists(_) => CONFLICT,
        StoreError::Failed(..) => SYSTEM,
    };
    let mut message = store_error(writer(lang), &error);
    if let StoreError::Factory(factory) = error {
        let how = lang.pick("se copia con", "copy it with");
        let name = lang.pick("NOMBRE", "NAME");
        message = format!("{message}: {how} zka effort copy {} {name}", factory.id());
    }
    Failure::new(code, message)
}

/// Avisa de los archivos de la carpeta que no se usan.
fn warn(damaged: Vec<Damaged>, lang: Lang) {
    for damaged in damaged {
        let why = damage_sentence(writer(lang), &damaged.why);
        let what = lang.pick("aviso: no se usa", "warning: not used");
        note(&format!("{what} {}: {why}", damaged.path.display()));
    }
}

/// El perfil de un archivo cualquiera.
fn from_file(path: &Path, lang: Lang) -> Result<Profile, Failure> {
    let invalid = |cause| Failure::new(INVALID, format!("{}: {cause}", path.display()));
    if path.is_dir() {
        return Err(invalid(damage_sentence(writer(lang), &Damage::NotFile)));
    }
    let bytes = files::read(path, MAX_BYTES).map_err(|error| Failure::read(path, error))?;
    let profile =
        Profile::from_json(&bytes).map_err(|error| invalid(profile_read_error(&error, lang)))?;
    // Como en la carpeta: el nombre de uno de fábrica no se puede llevar.
    if factory_named(&profile.name).is_some() {
        let why = Damage::Repeated(profile.name);
        return Err(invalid(damage_sentence(writer(lang), &why)));
    }
    Ok(profile)
}

/// El perfil que se escribe: el id de uno de fábrica, el nombre de uno propio o
/// la ruta de un `.json`.
pub(super) fn chosen(written: &str, lang: Lang) -> Result<Profile, Failure> {
    let path = PathBuf::from(written);
    let json = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
    if let Some(factory) = Factory::from_id(written) {
        return Ok(Profile::factory(factory));
    }
    let store = store(lang)?;
    match store.find(written) {
        Ok(found) => Ok(found),
        Err(StoreError::Missing(_)) if json => from_file(&path, lang),
        Err(error) => {
            warn(store.list().damaged, lang);
            Err(refused(error, lang))
        }
    }
}

/// Un peso como se escribe en el idioma elegido.
fn weight(hundredths: u32, lang: Lang) -> String {
    let separator = lang.pick(",", ".");
    written(hundredths).replace('.', separator)
}

fn list(lang: Lang) -> Result<(), Failure> {
    let store = store(lang)?;
    warn(store.list().damaged, lang);
    let writer = writer(lang);
    let factory = lang.pick("de fábrica", "factory");
    let header = lang.pick(
        ["Perfil", "Se pide con", "Origen", "Fórmula"],
        ["Profile", "Asked for as", "Origin", "Formula"],
    );
    let mut rows = vec![header.map(str::to_owned).to_vec()];
    let own = store
        .list()
        .profiles
        .into_iter()
        .map(|stored| stored.profile);
    let listed = Factory::ALL.into_iter().map(Profile::factory).chain(own);
    for profile in listed {
        let origin = match profile.is_factory() {
            true => factory.to_owned(),
            false => {
                let of = lang.pick("copia de", "copy of");
                format!("{of} {}", profile.base.id())
            }
        };
        rows.push(vec![
            profile_name(writer, &profile),
            table::visible(profile.id()),
            origin,
            formula_name(writer, profile.formula).to_owned(),
        ]);
    }
    table::aligned(&mut io::stdout().lock(), rows.into_iter())?;
    Ok(())
}

fn show(reference: &str, lang: Lang) -> Result<(), Failure> {
    let profile = chosen(reference, lang)?;
    let writer = writer(lang);
    let mut out = io::stdout().lock();
    let title = lang.pick("Perfil de esfuerzo", "Effort profile");
    writeln!(out, "{title}: {}", profile_name(writer, &profile))?;
    if profile.is_factory() {
        writeln!(out, "{}", factory_origin(writer, profile.base))?;
    } else {
        let what = lang.pick("Copiado de", "Copied from");
        writeln!(out, "{what}: {}", profile.base.id())?;
    }
    let formula = lang.pick("Fórmula", "Formula");
    writeln!(
        out,
        "{formula} (formula): {} ({})",
        formula_name(writer, profile.formula),
        profile.formula.id()
    )?;
    writeln!(out)?;
    let cell = |text: &str| text.to_owned();
    let mut fingers = vec![vec![
        cell(lang.pick("Dedo", "Finger")),
        cell(lang.pick("Peso", "Weight")),
    ]];
    for finger in Finger::ALL {
        let value = weight(profile.fingers[finger as usize], lang);
        fingers.push(vec![finger_name(writer, finger), value]);
    }
    table::aligned(&mut out, fingers.into_iter())?;
    writeln!(out)?;
    let movements = [
        (lang.pick("Subir (up)", "Up (up)"), profile.up),
        (lang.pick("Bajar (down)", "Down (down)"), profile.down),
        (
            lang.pick("A los lados (side)", "Sideways (side)"),
            profile.side,
        ),
    ];
    let mut rows = vec![vec![
        cell(lang.pick("Movimiento", "Movement")),
        cell(lang.pick("Peso", "Weight")),
    ]];
    rows.extend(movements.map(|(name, value)| vec![cell(name), weight(value, lang)]));
    table::aligned(&mut out, rows.into_iter())?;
    writeln!(out)?;
    let tables = [
        profile.same_finger,
        profile.pinky_ring,
        profile.ring_middle,
        profile.middle_index,
    ];
    let mut header = vec![cell(lang.pick("Parejas", "Pairs"))];
    header.extend(CELLS.map(cell));
    let mut rows = vec![header];
    for (name, cells) in TABLES.into_iter().zip(tables) {
        let mut row = vec![cell(name)];
        row.extend(cells.map(|value| weight(value, lang)));
        rows.push(row);
    }
    table::aligned(&mut out, rows.into_iter())?;
    writeln!(out, "lsb  {}", weight(profile.lsb, lang))?;
    writeln!(out)?;
    let target = lang.pick("Carga objetivo (target)", "Target load (target)");
    match profile.target {
        None => writeln!(out, "{target}: {}", lang.pick("no lleva", "none"))?,
        Some(values) => {
            writeln!(out, "{target}")?;
            let rows = Finger::ALL.map(|finger| {
                let value = weight(values[finger as usize], lang);
                let percent = lang.pick(format!("{value} %"), format!("{value}%"));
                vec![finger_name(writer, finger), percent]
            });
            table::aligned(&mut out, rows.into_iter())?;
        }
    }
    Ok(())
}

/// Un cambio en uno propio.
fn change(
    name: &str,
    lang: Lang,
    change: impl FnOnce(&mut Profile) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let store = store(lang)?;
    warn(store.damaged_named(name), lang);
    let found = store.find(name).map_err(|error| refused(error, lang))?;
    if found.is_factory() {
        return Err(refused(StoreError::Factory(found.base), lang));
    }
    // Leer, cambiar y escribir van juntos, que puede haber otro cambiándolo.
    let saved = store.update(name, change);
    let profile = saved.map_err(|error| refused(error, lang))??;
    let what = lang.pick("guardado el perfil", "saved the profile");
    confirm(&format!("{what} {}", profile.name), lang);
    Ok(())
}

pub fn run(args: &Args, lang: Lang) -> Result<(), Failure> {
    let words = args.positionals();
    let command = words.get(1).and_then(|word| word.to_str()).unwrap_or("");
    let rest = words.iter().skip(2).map(|word| unicode(word, lang));
    let rest = rest.collect::<Result<Vec<_>, _>>()?;
    let accepted: &[&str] = match command {
        "delete" => &["--yes"],
        _ => &[],
    };
    args.allow(accepted, lang)?;
    match (command, rest.as_slice()) {
        ("list", []) => list(lang),
        ("show", [reference]) => show(reference, lang),
        ("copy", [reference, name]) => {
            let mut profile = chosen(reference, lang)?;
            profile.name = (*name).to_owned();
            let store = store(lang)?;
            store
                .create(&profile)
                .map_err(|error| refused(error, lang))?;
            let what = lang.pick("creado el perfil", "created the profile");
            confirm(&format!("{what} {name}"), lang);
            Ok(())
        }
        ("set", [name, key, values @ ..]) if !values.is_empty() => change(name, lang, |profile| {
            profile.set(key, values).map_err(|error| {
                let why = set_error(writer(lang), error);
                Failure::usage(format!("{key}: {why}"))
            })
        }),
        ("reset", [name]) => change(name, lang, |profile| {
            profile.reset();
            Ok(())
        }),
        ("rename", [name, new]) => {
            let store = store(lang)?;
            warn(store.damaged_named(name), lang);
            store
                .rename(name, new)
                .map_err(|error| refused(error, lang))?;
            let what = lang.pick("renombrado el perfil", "renamed the profile");
            confirm(&format!("{what} {name}: {new}"), lang);
            Ok(())
        }
        ("delete", [name]) => {
            let store = store(lang)?;
            warn(store.damaged_named(name), lang);
            let profile = store.find(name).map_err(|error| refused(error, lang))?;
            if profile.is_factory() {
                return Err(refused(StoreError::Factory(profile.base), lang));
            }
            if !args.flag("--yes") {
                return Err(Failure::usage(lang.pick(
                    format!("borrar el perfil {name} pide --yes"),
                    format!("deleting the profile {name} needs --yes"),
                )));
            }
            store.delete(name).map_err(|error| refused(error, lang))?;
            let what = lang.pick("borrado el perfil", "deleted the profile");
            confirm(&format!("{what} {name}"), lang);
            Ok(())
        }
        _ => Err(crate::cmd::unknown(lang)),
    }
}
