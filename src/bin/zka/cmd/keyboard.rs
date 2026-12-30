//! `keyboard`: teclados en sus propios archivos (`zka_core::keyboard`).

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

use unicode_normalization::UnicodeNormalization;
use zka_core::keyboard::{
    kle, search, svg, Finger, Fingering, Function, Item, Key, Keyboard, KeyboardError, Legend,
    Letters, Level, Preset, Recipe, Size, Slot, Stagger, DEAD_KEYS, MAX_BYTES,
};

use crate::args::Args;
use crate::cmd::{unicode, unknown};
use crate::fail::{Failure, CONFLICT, MISSING, USAGE};
use crate::output::{self, Destination};
use crate::project::Project;
use crate::table;
use crate::text::{self, Lang};
use crate::{confirm, note};
use zka_core::files::{self, Links};
use zka_core::presentation::idle_labels;

/// Cómo se escribe lo que no hay. `·` no sirve: es un carácter que algunas
/// teclas escriben.
const EMPTY: &str = "--";

pub fn run(args: &Args, lang: Lang) -> Result<(), Failure> {
    // No se usa, pero nunca se escribe encima de él, exista o no.
    let keep = Project::locate(args, lang)?.path;
    let words = args.positionals();
    let word = words.get(1).and_then(|word| word.to_str()).unwrap_or("");
    match (word, &words[words.len().min(2)..]) {
        ("presets", []) => {
            args.allow(&[], lang)?;
            presets(lang)
        }
        ("layouts", text) if text.len() <= 1 => {
            args.allow(&[], lang)?;
            let text = text.first().map(|text| unicode(text, lang)).transpose()?;
            layouts(text.unwrap_or(""), lang)
        }
        ("new", [file]) => {
            args.allow(
                &[
                    "--fingering",
                    "--letters",
                    "--name",
                    "--overwrite",
                    "--preset",
                    "--size",
                ],
                lang,
            )?;
            new(Path::new(file), &keep, args, lang)
        }
        ("show", [file]) => {
            args.allow(&[], lang)?;
            show(Path::new(file), lang)
        }
        ("set", [file, key, text @ ..]) if text.len() <= 1 => {
            args.allow(
                &[
                    "--clear",
                    "--dead",
                    "--function",
                    "--hold-layer",
                    "--label",
                    "--layer",
                    "--level",
                ],
                lang,
            )?;
            let text = text.first().map(|text| unicode(text, lang)).transpose()?;
            let file = protect(Path::new(file), &keep, lang)?;
            set(file, &keep, unicode(key, lang)?, text, args, lang)
        }
        ("swap", [file, one, other]) => {
            args.allow(&["--layer", "--level"], lang)?;
            let keys = (unicode(one, lang)?, unicode(other, lang)?);
            let file = protect(Path::new(file), &keep, lang)?;
            swap(file, &keep, keys, args, lang)
        }
        ("finger", [file, key, code @ ..]) if code.len() <= 1 => {
            args.allow(&["--clear", "--rest", "--shared-thumb"], lang)?;
            let code = code.first().map(|code| unicode(code, lang)).transpose()?;
            let file = protect(Path::new(file), &keep, lang)?;
            finger(file, &keep, unicode(key, lang)?, code, args, lang)
        }
        ("import", [source, file]) => {
            args.allow(&["--name", "--overwrite"], lang)?;
            import(Path::new(source), Path::new(file), &keep, args, lang)
        }
        ("export", [file, destination]) => {
            args.allow(
                &["--format", "--layer", "--overwrite", "--with-fingers"],
                lang,
            )?;
            export(Path::new(file), Path::new(destination), &keep, args, lang)
        }
        _ => Err(unknown(lang)),
    }
}

fn import(source: &Path, file: &Path, keep: &Path, args: &Args, lang: Lang) -> Result<(), Failure> {
    let name = args.text("--name", lang)?;
    let read = kle::import(&bytes(source)?, None).map_err(|error| Failure::Keyboard {
        path: source.to_owned(),
        error,
    })?;
    // El archivo de KLE no se pierde, ni pidiendo reemplazar.
    output::not_the_project(file, source, lang).map_err(|_| {
        let what = lang.pick(
            "el destino es el archivo de KLE que se importa",
            "the destination is the KLE file being imported",
        );
        Failure::new(CONFLICT, format!("{what}: {}", file.display()))
    })?;
    let numpad_lost = read.digits_repeat();
    let mut keyboard = read.keyboard;
    let renamed = read.renamed && name.is_none();
    if let Some(name) = name {
        keyboard
            .rename(name)
            .map_err(|error| refused(error, lang))?;
    }
    save(&keyboard, file, args.flag("--overwrite"), keep, lang)?;
    let worn = |text: bool| {
        let legends = keyboard.keys().iter().map(|key| keyboard.legend(&key.id));
        legends
            .flatten()
            .filter(|legend| match legend {
                Legend::Text(_) => text,
                Legend::Label(_) => !text,
                _ => false,
            })
            .count()
    };
    let [what, keys, letters, labels, functions, decals, ghosts, lost] = lang.pick(
        [
            "importado",
            "teclas",
            "letras",
            "rótulos",
            "funciones",
            "adornos",
            "fantasmas",
            "leyendas no conservadas",
        ],
        [
            "imported",
            "keys",
            "letters",
            "labels",
            "functions",
            "decals",
            "ghost keys",
            "legends not kept",
        ],
    );
    confirm(
        &format!(
            "{what}: {} ({keys}: {}, {letters}: {}, {labels}: {}, {functions}: {}, {decals}: {}, \
             {ghosts}: {}, {lost}: {})",
            file.display(),
            keyboard.keys().len(),
            worn(true),
            worn(false),
            read.functions,
            read.decals,
            read.ghosts,
            read.lost
        ),
        lang,
    );
    if renamed {
        note(lang.pick(
            "aviso: el nombre del archivo de KLE se ha ajustado (sin controles y 200 \
             caracteres como mucho)",
            "warning: the name in the KLE file was adjusted (no controls, at most 200 \
             characters)",
        ));
    }
    let mut missing = lang
        .pick(
            "aviso: faltan los dedos y los reposos, que se asignan con zka keyboard finger",
            "warning: fingers and rests are missing; assign them with zka keyboard finger",
        )
        .to_owned();
    if numpad_lost {
        missing += lang.pick(
            "; hay cifras repetidas y KLE no dice qué teclas son del numérico (id NUM…)",
            "; digits are repeated and KLE does not say which keys are the numeric pad (id NUM…)",
        );
    }
    note(&missing);
    Ok(())
}

/// Qué se escribe al exportar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Kle,
    Svg,
}

impl Kind {
    /// El de `--format` o, si no se da, el de la extensión.
    fn read(destination: &Path, args: &Args, lang: Lang) -> Result<Self, Failure> {
        let given = args.text("--format", lang)?;
        let found = match given {
            Some("kle") => Some(Self::Kle),
            Some("svg") => Some(Self::Svg),
            Some(_) => None,
            None => {
                let extension = destination.extension().and_then(|e| e.to_str());
                match extension.map(str::to_ascii_lowercase).as_deref() {
                    Some("json") => Some(Self::Kle),
                    Some("svg") => Some(Self::Svg),
                    _ => None,
                }
            }
        };
        found.ok_or_else(|| {
            Failure::usage(lang.pick(
                "el formato es kle (.json) o svg (.svg): --format kle|svg",
                "the format is kle (.json) or svg (.svg): --format kle|svg",
            ))
        })
    }
}

fn export(
    file: &Path,
    destination: &Path,
    keep: &Path,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let kind = Kind::read(destination, args, lang)?;
    let with_fingers = args.flag("--with-fingers");
    if with_fingers && kind != Kind::Svg {
        return Err(Failure::usage(lang.pick(
            "--with-fingers solo vale para SVG",
            "--with-fingers is only for SVG",
        )));
    }
    let layer = layer_of(args, lang)?;
    let keyboard = load(file)?;
    existing(&keyboard, layer, lang)?;
    // El teclado propio no se pierde, ni pidiendo reemplazar.
    output::not_the_project(destination, file, lang).map_err(|_| {
        let what = lang.pick(
            "el destino es el propio teclado",
            "the destination is the keyboard itself",
        );
        Failure::new(CONFLICT, format!("{what}: {}", destination.display()))
    })?;
    protect(destination, keep, lang)?;
    let written = match kind {
        Kind::Kle => kle::export_layer(&keyboard, layer),
        Kind::Svg => svg::draw_layer(&keyboard, with_fingers, layer),
    };
    let target = Destination {
        path: destination,
        overwrite: args.flag("--overwrite"),
        keep: Some(keep),
    };
    output::write(target, lang, |out| Ok(out.write_all(written.as_bytes())?))?;
    let what = lang.pick("exportado", "exported");
    confirm(&format!("{what}: {}", destination.display()), lang);
    if kind == Kind::Kle {
        note(lang.pick(
            "aviso: KLE no guarda los dedos, los reposos ni el pulgar compartido",
            "warning: KLE does not keep fingers, rests or the shared thumb",
        ));
        if layer.is_none() && !keyboard.layers().is_empty() {
            let what = lang.pick(
                "aviso: las capas no caben en KLE; --layer exporta una",
                "warning: layers do not fit in KLE; --layer exports one",
            );
            note(&format!("{what}: {}", keyboard.layers().join(" ")));
        }
        for (loss, keys) in kle::losses(&keyboard, layer) {
            let what = lost(loss, lang);
            note(&format!("{what}: {}", keys.join(" ")));
        }
    }
    Ok(())
}

/// Lo que KLE no conserva, en claro.
fn lost(loss: kle::Loss, lang: Lang) -> &'static str {
    let [es, en] = match loss {
        kle::Loss::DeadKeys => [
            "aviso: KLE no conserva las teclas muertas, que vuelven como letras",
            "warning: KLE does not keep dead keys, which come back as characters",
        ],
        kle::Loss::LayerKeys => [
            "aviso: KLE no conserva qué tecla activa cada capa; vuelve como rótulo en",
            "warning: KLE does not keep which key activates a layer; it comes back as a \
             label on",
        ],
        kle::Loss::SilencedCapitals => [
            "aviso: KLE no conserva las mayúsculas anuladas",
            "warning: KLE does not keep silenced capitals",
        ],
        kle::Loss::UnpairedLevels => [
            "aviso: KLE no conserva los niveles sin pareja (algo solo y con Shift)",
            "warning: KLE does not keep levels without a pair (something alone and with Shift)",
        ],
    };
    lang.pick(es, en)
}

fn finger(
    file: &Path,
    keep: &Path,
    key: &str,
    code: Option<&str>,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let rest = args.flag("--rest");
    // `LT+RT` la comparten; vale lo mismo que `--shared-thumb`.
    let both = code.is_some_and(|code| {
        let code = code.to_ascii_uppercase();
        code == "LT+RT" || code == "RT+LT"
    });
    let shared = both || args.flag("--shared-thumb");
    let chosen = match (code, args.flag("--clear")) {
        (None, true) if !rest && !shared => None,
        (Some(code), false) => {
            let found = match both {
                true => Some(Finger::Lt),
                false => Finger::from_code(&code.to_ascii_uppercase()),
            };
            Some(found.ok_or_else(|| {
                let what = lang.pick("dedo desconocido", "unknown finger");
                let codes = Finger::ALL.map(Finger::code).join(" ");
                Failure::usage(format!("{what}: {} ({codes} LT+RT)", table::cited(code)))
            })?)
        }
        _ => {
            return Err(Failure::usage(lang.pick(
                "se da un DEDO, o --clear solo",
                "give a FINGER, or --clear alone",
            )))
        }
    };
    if shared && !chosen.is_some_and(Finger::is_thumb) {
        return Err(Failure::usage(lang.pick(
            "--shared-thumb solo vale con LT o RT",
            "--shared-thumb is only for LT or RT",
        )));
    }
    let (mut keyboard, version) = load_versioned(file)?;
    let id = key_of(&keyboard, key, lang)?;
    // Con los dos pulgares, el que la tenía la conserva: cuál sea no importa.
    let chosen = match keyboard.finger(&id) {
        Some(own) if both && own.is_thumb() => Some(own),
        _ => chosen,
    };
    // Los dedos que pasan a reposar en ella: compartida, los dos pulgares.
    let resting: Vec<Finger> = match chosen.filter(|_| rest) {
        Some(_) if shared => vec![Finger::Lt, Finger::Rt],
        found => found.into_iter().collect(),
    };
    // Dónde reposaban, si el reposo se va a otra tecla.
    let left: Vec<(Finger, String)> = resting
        .iter()
        .filter_map(|finger| Some((*finger, keyboard.rest(*finger)?.to_owned())))
        .filter(|(_, from)| *from != id)
        .collect();
    let withdrawn = keyboard
        .give(&id, chosen, rest, shared)
        .map_err(|error| refused(error, lang))?;
    for finger in &resting {
        keyboard
            .set_rest(*finger, Some(&id))
            .map_err(|error| refused(error, lang))?;
    }
    rewrite(&keyboard, file, keep, version, lang)?;
    let what = lang.pick("cambiado", "changed");
    let now = match chosen {
        Some(_) if shared => "LT+RT",
        chosen => chosen.map_or(EMPTY, Finger::code),
    };
    confirm(&format!("{what}: {id} {now}"), lang);
    let warn = |key: &str, fingers: &[Finger]| {
        let what = lang.pick("deja de ser el reposo de", "is no longer the rest of");
        let warning = lang.pick("aviso", "warning");
        let fingers: Vec<&str> = fingers.iter().map(|finger| finger.code()).collect();
        note(&format!("{warning}: {key} {what}: {}", fingers.join(" ")));
    };
    if !withdrawn.is_empty() {
        warn(&id, &withdrawn);
    }
    for (finger, from) in left {
        warn(&from, &[finger]);
    }
    Ok(())
}

fn swap(
    file: &Path,
    keep: &Path,
    (one, other): (&str, &str),
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let layer = layer_of(args, lang)?;
    let level = level_of(args, lang)?;
    let (mut keyboard, version) = load_versioned(file)?;
    let one = key_of(&keyboard, one, lang)?;
    let other = key_of(&keyboard, other, lang)?;
    let before = keyboard.clone();
    match level {
        Some(level) => keyboard.swap_slot(&one, &other, Slot { layer, level }),
        None => keyboard.swap_layer(&one, &other, layer),
    }
    .map_err(|error| refused(error, lang))?;
    // Después, para que un nombre que no vale se diga como tal.
    existing(&before, layer, lang)?;
    let unchanged = keyboard == before;
    if !unchanged {
        rewrite(&keyboard, file, keep, version, lang)?;
    }
    let what = match unchanged {
        true => lang.pick("no cambia nada", "nothing changes"),
        false => lang.pick("intercambiado", "swapped"),
    };
    let slot = Slot {
        layer,
        level: level.unwrap_or(Level::Plain),
    };
    let worn = |id: &str| format!("{} {}", placed(id, slot), held(&keyboard, id, slot, lang));
    confirm(&format!("{what}: {}, {}", worn(&one), worn(&other)), lang);
    Ok(())
}

/// Una tecla y, si no es `base`/`plain`, el sitio.
fn placed(id: &str, slot: Slot) -> String {
    if slot == Slot::PLAIN {
        return id.to_owned();
    }
    let level = slot.level.name();
    match slot.layer {
        None => format!("{id} ({level})"),
        Some(layer) if slot.level == Level::Plain => format!("{id} ({layer})"),
        Some(layer) => format!("{id} ({layer} {level})"),
    }
}

/// El id de la tecla que se pide: por su id, sin distinguir mayúsculas, o por
/// lo que escribe.
pub(super) fn key_of(keyboard: &Keyboard, written: &str, lang: Lang) -> Result<String, Failure> {
    let id = written.to_ascii_uppercase();
    if keyboard.position(&id).is_some() {
        return Ok(id);
    }
    let text = Legend::Text(typed(written, lang)?);
    // Las del bloque principal, en cualquiera de sus niveles, antes que las del
    // numérico; y en cada bloque, primero en `base`/`plain`.
    let written_by = |numpad: bool| {
        let block = keyboard.keys().iter();
        let block = block.filter(move |key| key.is_numpad() == numpad);
        let ids = block.map(|key| &key.id);
        let plain = ids.clone().filter(|id| keyboard.legend(id) == Some(&text));
        let plain: Vec<&String> = plain.collect();
        if !plain.is_empty() {
            return plain;
        }
        let anywhere = |id: &&String| keyboard.slots(id).iter().any(|(_, one)| *one == text);
        ids.filter(anywhere).collect()
    };
    let mut found = written_by(false);
    if found.is_empty() {
        found = written_by(true);
    }
    match found.as_slice() {
        [only] => Ok((*only).clone()),
        [] => {
            let what = lang.pick("no hay ninguna tecla", "there is no key");
            Err(Failure::new(
                MISSING,
                format!("{what}: {}", table::cited(written)),
            ))
        }
        several => {
            let what = lang.pick(
                "varias teclas escriben eso; indica el id",
                "several keys write that; give the id",
            );
            let ids: Vec<&str> = several.iter().map(|id| id.as_str()).collect();
            Err(Failure::usage(format!("{what}: {}", ids.join(" "))))
        }
    }
}

/// Vuelve a escribir el archivo leído, con sus permisos; a través de un enlace,
/// el archivo al que lleva.
fn rewrite(
    keyboard: &Keyboard,
    file: &Path,
    keep: &Path,
    version: u32,
    lang: Lang,
) -> Result<(), Failure> {
    let followed = file
        .canonicalize()
        .map_err(|error| Failure::read(file, error))?;
    save(keyboard, &followed, true, keep, lang)?;
    if version == 1 {
        note(lang.pick(
            "aviso: el archivo era de la versión 1 y ahora es de la 2: un zka anterior no lo \
             abrirá",
            "warning: the file was version 1 and is now version 2: an earlier zka will not \
             open it",
        ));
    }
    Ok(())
}

/// Lo que se escribe como `TEXTO`: tal cual, o un punto de código `U+00F1`.
pub(super) fn typed(written: &str, lang: Lang) -> Result<String, Failure> {
    let Some(digits) = written.strip_prefix("U+").filter(|rest| !rest.is_empty()) else {
        return Ok(written.nfc().collect());
    };
    let hexadecimal =
        (4..=6).contains(&digits.len()) && digits.chars().all(|c| c.is_ascii_hexdigit());
    let found = u32::from_str_radix(digits, 16).ok().filter(|_| hexadecimal);
    let found = found.and_then(char::from_u32).ok_or_else(|| {
        let what = lang.pick("no es un carácter", "it is not a character");
        Failure::usage(format!("{what}: {}", table::cited(written)))
    })?;
    Ok(std::iter::once(found).nfc().collect())
}

/// La capa de `--layer`; `None` es la base.
fn layer_of(args: &Args, lang: Lang) -> Result<Option<&str>, Failure> {
    Ok(args.text("--layer", lang)?.filter(|name| *name != "base"))
}

/// Falla si se pide una capa que el teclado no tiene, diciendo las que hay.
fn existing(keyboard: &Keyboard, layer: Option<&str>, lang: Lang) -> Result<(), Failure> {
    let layers = keyboard.layers();
    let Some(name) = layer.filter(|name| !layers.contains(name)) else {
        return Ok(());
    };
    let what = lang.pick("no hay ninguna capa", "there is no layer");
    let name = table::cited(name);
    let has = match layers.is_empty() {
        true => lang
            .pick("el teclado no tiene capas", "the keyboard has no layers")
            .to_owned(),
        false => format!("{}: {}", lang.pick("hay", "there are"), layers.join(" ")),
    };
    Err(Failure::new(MISSING, format!("{what}: {name} ({has})")))
}

/// El nivel de `--level`, si se da.
fn level_of(args: &Args, lang: Lang) -> Result<Option<Level>, Failure> {
    let names = Level::ALL.map(Level::name).join("|");
    choice(args, "--level", Level::from_name, &names, lang)
}

/// Lo que `set` pone: `None` es `--clear`.
fn asked(text: Option<&str>, args: &Args, lang: Lang) -> Result<Option<Legend>, Failure> {
    let function = choice(
        args,
        "--function",
        Function::from_name,
        "shift|altgr|caps|enter",
        lang,
    )?;
    let dead = args.text("--dead", lang)?;
    let dead = dead
        .map(|written| {
            let typed = typed(written, lang)?;
            let mut chars = typed.chars();
            match (chars.next(), chars.next()) {
                (Some(mark), None) => Ok(Legend::Dead(mark)),
                _ => {
                    let what = lang.pick("tecla muerta desconocida", "unknown dead key");
                    let marks: Vec<String> =
                        DEAD_KEYS.iter().map(|dead| dead.0.to_string()).collect();
                    let marks = marks.join(" ");
                    Err(Failure::usage(format!("{what} ({marks})")))
                }
            }
        })
        .transpose()?;
    let text = text
        .map(|text| typed(text, lang).map(Legend::Text))
        .transpose()?;
    let label = args.text("--label", lang)?;
    let held = args.text("--hold-layer", lang)?;
    let mut given: Vec<Option<Legend>> = [
        text,
        label.map(|label| Legend::Label(label.nfc().collect())),
        dead,
        function.map(Legend::Function),
        held.map(|name| Legend::Function(Function::Layer(name.to_owned()))),
    ]
    .into_iter()
    .flatten()
    .map(Some)
    .collect();
    if args.flag("--clear") {
        given.push(None);
    }
    match <[_; 1]>::try_from(given) {
        Ok([one]) => Ok(one),
        Err(_) => Err(Failure::usage(lang.pick(
            "se da una cosa: TEXTO, --label R, --dead M, --function F, --hold-layer N o --clear",
            "give one of TEXT, --label L, --dead M, --function F, --hold-layer N or --clear",
        ))),
    }
}

fn set(
    file: &Path,
    keep: &Path,
    key: &str,
    text: Option<&str>,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let legend = asked(text, args, lang)?;
    let slot = Slot {
        layer: layer_of(args, lang)?,
        level: level_of(args, lang)?.unwrap_or(Level::Plain),
    };
    let (mut keyboard, version) = load_versioned(file)?;
    let id = key_of(&keyboard, key, lang)?;
    let layers: Vec<String> = keyboard.layers().into_iter().map(str::to_owned).collect();
    match legend {
        Some(legend) => keyboard.set_slot(&id, slot, Some(legend)),
        None => keyboard.clear(&id, slot),
    }
    .map_err(|error| refused(error, lang))?;
    rewrite(&keyboard, file, keep, version, lang)?;
    let what = lang.pick("cambiado", "changed");
    let place = placed(&id, slot);
    let now = held(&keyboard, &id, slot, lang);
    confirm(&format!("{what}: {place} {now}"), lang);
    for layer in keyboard.layers() {
        if !layers.iter().any(|known| known == layer) {
            let what = lang.pick("capa creada", "layer created");
            confirm(&format!("{what}: {layer}"), lang);
        }
    }
    Ok(())
}

/// Devuelve la ruta si se puede escribir en ella: no es el proyecto elegido ni
/// un diario suyo, ni una base de SQLite.
pub(super) fn protect<'a>(path: &'a Path, keep: &Path, lang: Lang) -> Result<&'a Path, Failure> {
    files::protect(path, Some(keep), Links::Kept).map_err(|error| output::failure(error, lang))?;
    Ok(path)
}

/// Los bytes de un archivo, y uno de más si pasa de lo admitido.
fn bytes(path: &Path) -> Result<Vec<u8>, Failure> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes))
        .map_err(|error| Failure::read(path, error))?;
    Ok(bytes)
}

/// El teclado de un archivo propio.
pub(super) fn load(path: &Path) -> Result<Keyboard, Failure> {
    load_versioned(path).map(|read| read.0)
}

/// Y la versión del formato en que está escrito.
fn load_versioned(path: &Path) -> Result<(Keyboard, u32), Failure> {
    Keyboard::read_json(&bytes(path)?).map_err(|error| Failure::Keyboard {
        path: path.to_owned(),
        error,
    })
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
        [
            "nombre",
            "teclas",
            "desplazamiento",
            "partido",
            "letras",
            "tamaños",
        ],
        ["name", "keys", "stagger", "split", "letters", "sizes"],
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
            preset
                .sizes()
                .iter()
                .map(|size| size.name())
                .collect::<Vec<_>>()
                .join(" "),
        ]);
    }
    Ok(table::aligned(
        &mut std::io::stdout().lock(),
        rows.into_iter(),
    )?)
}

/// Las distribuciones cuyo nombre, idioma u otra palabra contiene `text`.
fn layouts(text: &str, lang: Lang) -> Result<(), Failure> {
    let header = lang.pick(
        ["nombre", "qué es", "grupo", "teclados"],
        ["name", "what it is", "group", "keyboards"],
    );
    let found = search(text);
    let rows: Vec<[String; 4]> = found
        .iter()
        .filter(|entry| matches!(entry.item, Item::Letters(_)))
        .map(|entry| {
            let shapes: Vec<&str> = entry.shapes().into_iter().map(Preset::name).collect();
            let (title, group) = (entry.title, entry.group.title());
            [
                entry.name.to_owned(),
                lang.pick(title.es, title.en).to_owned(),
                lang.pick(group.es, group.en).to_owned(),
                shapes.join(" "),
            ]
        })
        .collect();
    let all = std::iter::once(header.map(str::to_owned)).chain(rows.iter().cloned());
    // Todo es texto: a la izquierda.
    let mut widths = [0; 4];
    for row in all.clone() {
        for (width, cell) in widths.iter_mut().zip(&row) {
            *width = cell.chars().count().max(*width);
        }
    }
    let mut out = io::stdout().lock();
    for [name, title, group, shapes] in all {
        let [first, second, third, _] = widths;
        writeln!(
            out,
            "{name:<first$}  {title:<second$}  {group:<third$}  {shapes}"
        )?;
    }
    if rows.is_empty() {
        let what = lang.pick("ninguna distribución contiene", "no distribution contains");
        note(&format!("{what}: {}", table::cited(text)));
    }
    Ok(())
}

/// El valor de una opción que es uno de unos nombres.
pub(super) fn choice<T>(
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
fn save(
    keyboard: &Keyboard,
    file: &Path,
    overwrite: bool,
    keep: &Path,
    lang: Lang,
) -> Result<(), Failure> {
    protect(file, keep, lang)?;
    let written = keyboard.to_json();
    // Con muchas capas, los límites del modelo no bastan para poder releerlo.
    if written.len() > MAX_BYTES {
        return Err(Failure::usage(lang.pick(
            "el teclado pasaría de 4 MiB y no se podría volver a leer",
            "the keyboard would exceed 4 MiB and could not be read again",
        )));
    }
    let destination = Destination {
        path: file,
        overwrite,
        keep: Some(keep),
    };
    output::write(destination, lang, |out| {
        Ok(out.write_all(written.as_bytes())?)
    })
}

/// Una letra como se lee; un rótulo, una muerta o una función, entre `‹ ›`.
fn shown(legend: &Legend, lang: Lang) -> String {
    match legend {
        Legend::Text(text) if text == " " => "␠".to_owned(),
        Legend::Text(text) => table::visible(text),
        Legend::Label(label) => format!("‹{}›", table::visible(label)),
        Legend::Dead(mark) => format!("‹{mark} {}›", lang.pick("muerta", "dead")),
        Legend::Function(function) => format!("‹{}›", table::visible(function.name())),
    }
}

fn new(file: &Path, keep: &Path, args: &Args, lang: Lang) -> Result<(), Failure> {
    let names: Vec<&str> = Preset::ALL.iter().map(|preset| preset.name()).collect();
    let names = names.join("|");
    let preset = choice(args, "--preset", Preset::from_name, &names, lang)?;
    let preset = preset.ok_or_else(|| {
        let what = lang.pick("falta", "missing");
        Failure::usage(format!("{what} --preset {names}"))
    })?;
    let admitted = lang.pick(
        "spanish|us|japanese|none o cualquier otra de zka keyboard layouts",
        "spanish|us|japanese|none or any other in zka keyboard layouts",
    );
    let letters = choice(args, "--letters", Letters::from_name, admitted, lang)?;
    let letters = letters.unwrap_or(preset.letters());
    let sizes = Size::ALL.map(Size::name).join("|");
    let size = choice(args, "--size", Size::from_name, &sizes, lang)?;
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
    let recipe = Recipe {
        shape: preset,
        size: size.unwrap_or_default(),
        letters,
        fingering: fingering.unwrap_or(Fingering::Traditional),
    };
    let (mut built, unplaced) = recipe.build().map_err(|error| refused(error, lang))?;
    if let Some(name) = args.text("--name", lang)? {
        built.rename(name).map_err(|error| refused(error, lang))?;
    }
    save(&built, file, args.flag("--overwrite"), keep, lang)?;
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
        let listed: Vec<String> = unplaced.iter().map(|legend| shown(legend, lang)).collect();
        note(&format!("{what}: {}", listed.join(" ")));
    }
    Ok(())
}

/// Un id de fila: `A`–`E` con dos cifras o mano, o un pulgar `LT1`. Devuelve la
/// línea del esquema que le toca.
fn row(id: &str) -> Option<usize> {
    let bytes = id.as_bytes();
    let digits = |from: &[u8]| from.iter().all(u8::is_ascii_digit);
    match bytes {
        [b'L' | b'R', b'T', rest @ ..] if digits(rest) && !rest.is_empty() => Some(5),
        [row @ b'A'..=b'E', rest @ ..]
            if matches!(rest, [b'L' | b'R']) || (rest.len() == 2 && digits(rest)) =>
        {
            // De arriba abajo: E, D, C, B y A.
            Some(usize::from(b'E' - row))
        }
        _ => None,
    }
}

/// El teclado por filas, de izquierda a derecha; `None` si algún id no es de
/// fila ni de los que añade un tamaño.
fn diagram(keyboard: &Keyboard, layer: Option<&str>, lang: Lang) -> Option<Vec<String>> {
    let mut rows: BTreeMap<i64, Vec<&Key>> = BTreeMap::new();
    for key in keyboard.keys() {
        // De una capa, solo las teclas que llevan algo en ella.
        if layer.is_some() && !on_layer(keyboard, &key.id, layer) {
            continue;
        }
        // Lo que añade un tamaño va en la fila en que empieza, contando como
        // las del bloque principal: E es la que empieza en 0.
        let found = match row(&key.id) {
            Some(found) => found as i64,
            None if key.is_added_by_size() => (key.y - key.h / 2.0).floor() as i64,
            None => return None,
        };
        rows.entry(found).or_default().push(key);
    }
    let slot = Slot {
        layer,
        level: Level::Plain,
    };
    let line = |mut keys: Vec<&Key>| {
        keys.sort_by(|one, other| one.x.total_cmp(&other.x));
        let cells = keys.iter().map(|key| held(keyboard, &key.id, slot, lang));
        cells.collect::<Vec<_>>().join(" ")
    };
    Some(rows.into_values().map(line).collect())
}

/// Lo que hace una tecla en un sitio, o [`EMPTY`] si nada.
fn held(keyboard: &Keyboard, id: &str, slot: Slot, lang: Lang) -> String {
    let now = keyboard.effective(id, slot);
    now.map_or_else(|| EMPTY.to_owned(), |legend| shown(&legend, lang))
}

/// La tecla lleva algo en esa capa.
fn on_layer(keyboard: &Keyboard, id: &str, layer: Option<&str>) -> bool {
    let mut slots = keyboard.slots(id).into_iter();
    slots.any(|(slot, _)| slot.layer == layer)
}

/// La tecla y sus cuatro niveles en una capa.
fn levels(keyboard: &Keyboard, id: &str, layer: Option<&str>, lang: Lang) -> Vec<String> {
    let cells = Level::ALL.map(|level| held(keyboard, id, Slot { layer, level }, lang));
    std::iter::once(id.to_owned()).chain(cells).collect()
}

fn show(file: &Path, lang: Lang) -> Result<(), Failure> {
    let (keyboard, version) = load_versioned(file)?;
    let geometry = keyboard.geometry();
    let unknown = lang.pick("desconocido", "unknown");
    let [name, keys, staggered, split, angles] = lang.pick(
        [
            "nombre",
            "teclas",
            "desplazamiento",
            "partido",
            "ángulo de las manos",
        ],
        ["name", "keys", "stagger", "split", "hand angles"],
    );
    let out = &mut io::stdout().lock();
    writeln!(out, "{name}: {}", table::visible(keyboard.name()))?;
    writeln!(out, "{keys}: {}", keyboard.keys().len())?;
    let found = geometry.stagger.map_or(unknown, |s| stagger(s, lang));
    writeln!(out, "{staggered}: {found}")?;
    let found = geometry
        .split
        .map_or(unknown, |split| yes_or_no(split, lang));
    writeln!(out, "{split}: {found}")?;
    let [left, right] = [geometry.left_angle, geometry.right_angle];
    if left != 0.0 || right != 0.0 {
        let [left, right] = [left, right].map(|angle| text::weight(angle, lang));
        writeln!(out, "{angles}: {left} {right}")?;
    }
    writeln!(out)?;
    if let Some(lines) = diagram(&keyboard, None, lang) {
        for line in lines {
            writeln!(out, "{line}")?;
        }
        writeln!(out)?;
    }
    let header = lang.pick(
        ["tecla", "letra", "Shift", "AltGr", "Shift+AltGr"],
        ["key", "legend", "Shift", "AltGr", "Shift+AltGr"],
    );
    let header = header.map(str::to_owned);
    let more = lang.pick(["dedo", "reposo", "x", "y"], ["finger", "rest", "x", "y"]);
    let mut rows = vec![header.to_vec()];
    rows[0].extend(more.map(str::to_owned));
    for key in keyboard.keys() {
        let finger = match keyboard.finger(&key.id) {
            // Una compartida es de los dos, sea cual sea el guardado.
            Some(Finger::Lt | Finger::Rt) if key.shared_thumb => "LT+RT",
            finger => finger.map_or(EMPTY, Finger::code),
        };
        let resting: Vec<&str> = keyboard
            .resting(&key.id)
            .into_iter()
            .map(Finger::code)
            .collect();
        let resting = match resting.join("+") {
            none if none.is_empty() => EMPTY.to_owned(),
            some => some,
        };
        let mut row = levels(&keyboard, &key.id, None, lang);
        row.extend([
            finger.to_owned(),
            resting,
            text::weight(key.x, lang),
            text::weight(key.y, lang),
        ]);
        rows.push(row);
    }
    table::aligned(out, rows.into_iter())?;
    for layer in keyboard.layers() {
        writeln!(out)?;
        writeln!(out, "{} {layer}", lang.pick("capa", "layer"))?;
        writeln!(out)?;
        let layer = Some(layer);
        let keys = keyboard.keys().iter().map(|key| &key.id);
        let keys: Vec<&String> = keys.filter(|id| on_layer(&keyboard, id, layer)).collect();
        if keys.is_empty() {
            continue;
        }
        if let Some(lines) = diagram(&keyboard, layer, lang) {
            for line in lines {
                writeln!(out, "{line}")?;
            }
            writeln!(out)?;
        }
        let mut rows = vec![header.to_vec()];
        rows.extend(keys.iter().map(|id| levels(&keyboard, id, layer, lang)));
        table::aligned(out, rows.into_iter())?;
    }
    warnings(&keyboard, lang);
    if let Some(found) = idle_labels(&keyboard, lang) {
        let old = match version {
            1 => lang.pick("archivo de la versión 1: ", "version 1 file: "),
            _ => "",
        };
        note(&format!("{}: {old}{found}", lang.pick("aviso", "warning")));
    }
    Ok(())
}

/// Lo que le falta al teclado, un aviso por asunto.
fn warnings(keyboard: &Keyboard, lang: Lang) {
    let warning = lang.pick("aviso", "warning");
    let mut orphans = Vec::new();
    let mut letters: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for key in keyboard.keys() {
        if let Some(Legend::Text(text)) = keyboard.legend(&key.id) {
            // Las cifras del numérico no son repetidas (Q140).
            if !key.is_numpad() {
                letters.entry(text).or_default().push(&key.id);
            }
            if keyboard.finger(&key.id).is_none() {
                orphans.push(key.id.as_str());
            }
        }
    }
    if !orphans.is_empty() {
        let what = lang.pick(
            "teclas con letra y sin dedo",
            "keys that write with no finger",
        );
        note(&format!("{warning}: {what}: {}", orphans.join(" ")));
    }
    let used = |finger| {
        let mut keys = keyboard.keys().iter();
        keys.any(|key| keyboard.finger(&key.id) == Some(finger))
    };
    let restless: Vec<&str> = Finger::ALL
        .into_iter()
        .filter(|finger| used(*finger) && keyboard.rest(*finger).is_none())
        .map(Finger::code)
        .collect();
    if !restless.is_empty() {
        let what = lang.pick("dedos sin reposo", "fingers with no rest");
        note(&format!("{warning}: {what}: {}", restless.join(" ")));
    }
    let repeated: Vec<String> = letters
        .into_iter()
        .filter(|(_, keys)| keys.len() > 1)
        .map(|(text, keys)| {
            let text = shown(&Legend::Text(text.to_owned()), lang);
            format!("{text} ({})", keys.join(" "))
        })
        .collect();
    if !repeated.is_empty() {
        let what = lang.pick("letras repetidas", "repeated letters");
        note(&format!("{warning}: {what}: {}", repeated.join(", ")));
    }
    let activates = |name: &str| {
        let mut keys = keyboard.keys().iter();
        keys.any(|key| {
            matches!(keyboard.legend(&key.id),
                Some(Legend::Function(Function::Layer(layer))) if layer == name)
        })
    };
    let layers = keyboard.layers().into_iter();
    let idle: Vec<&str> = layers.filter(|name| !activates(name)).collect();
    if !idle.is_empty() {
        let what = lang.pick(
            "capas sin ninguna tecla que las active (set --hold-layer)",
            "layers no key activates (set --hold-layer)",
        );
        note(&format!("{warning}: {what}: {}", idle.join(" ")));
    }
}
