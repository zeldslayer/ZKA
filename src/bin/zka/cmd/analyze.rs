//! `keyboard analyze`: presenta el análisis de `zka_core::evaluation`. No
//! calcula métricas: pide, da formato y escribe.

use std::io::{self, Write};
use std::path::Path;

use zka_core::evaluation::{
    analyze, Analysis, AnalysisError, Frequencies, LsbThreshold, Options, Scope, ShiftHand, Split,
    Thumbs,
};
use zka_core::keyboard::{is_text, Key, Keyboard};
use zka_core::presentation::{sections, Analyzed, Section, Text, Writer};
use zka_core::statistics::Family;

use crate::args::Args;
use crate::cmd::effort;
use crate::cmd::keyboard;
use crate::cmd::unicode;
use crate::fail::{Failure, CONFLICT, INVALID, MISSING};
use crate::note;
use crate::number::Format;
use crate::output::{self, Destination};
use crate::project::Project;
use crate::source;
use crate::table;
use crate::text::Lang;
use zka_core::explore::{Data, Source};

#[path = "analyze_html.rs"]
mod html;

pub fn run(args: &Args, lang: Lang) -> Result<(), Failure> {
    let words = args.positionals();
    let [_, _, file, target] = words else {
        return Err(crate::cmd::unknown(lang));
    };
    args.allow(
        &[
            "--caps-lock",
            "--decimals",
            "--effort",
            "--key",
            "--lsb",
            "--numpad",
            "--overwrite",
            "--report",
            "--scope",
            "--shift",
            "--thumbs",
        ],
        lang,
    )?;
    let project = Project::locate(args, lang)?;
    let writer = Writer {
        lang,
        format: Format {
            decimals: decimals(args, lang)?,
            separator: lang.pick(',', '.'),
        },
    };
    let mut options = options(args, lang)?;
    if let Some(written) = args.text("--effort", lang)? {
        options.effort = effort::chosen(written, lang)?;
    }
    let target = unicode(target, lang)?;
    // Llega en otra unidad: no se busca siquiera.
    if target.starts_with("external:") {
        return Err(external(lang));
    }
    let report = args.value("--report").map(Path::new);
    if report.is_none() && args.flag("--overwrite") {
        return Err(Failure::usage(lang.pick(
            "--overwrite solo vale con --report",
            "--overwrite is only for --report",
        )));
    }
    let file = Path::new(file);
    let board = keyboard::load(file)?;
    if options.numpad && !board.keys().iter().any(Key::is_numpad) {
        note(lang.pick(
            "aviso: el teclado no tiene teclado numérico",
            "warning: the keyboard has no numeric pad",
        ));
    }
    // La tecla se nombra como en las demás órdenes: id o lo que escribe.
    for key in options.chosen.values_mut() {
        *key = keyboard::key_of(&board, key, lang)?;
    }
    let source = source::load(&project, target)?;
    let text = text(&source, lang)?;
    let frequencies = text.frequencies();
    let found = analyzed(&board, &frequencies, &options, lang)?;
    let analyzed = Analyzed {
        board: &board,
        file: &file.display().to_string(),
        label: &source.label,
        text,
        options: &options,
    };
    let mut sections = sections(writer, &analyzed, &found).map_err(|error| refused(error, lang))?;
    if let Some(report) = report {
        let overwrite = args.flag("--overwrite");
        let destination = destination(report, file, &project, overwrite, lang)?;
        output::write(destination, lang, |out| {
            Ok(html::write(out, writer, &board, &found, &sections)?)
        })?;
        let (written, label) = (report.display(), &source.label);
        note(&lang.pick(
            format!(
                "escrito {written}: análisis con las frecuencias de {label}. Los grafemas y \
                 sus frecuencias pueden revelar partes de los textos."
            ),
            format!(
                "wrote {written}: analysis with the frequencies of {label}. Graphemes and \
                 their frequencies can reveal parts of the texts."
            ),
        ));
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    // El informe ya los declara en sus límites.
    let halves = found
        .by_thumb()
        .is_some_and(|by_thumb| by_thumb.split() == Split::Halves);
    let shared = match halves {
        true => writer.pick(
            " (las que comparten los pulgares, a medias)",
            " (keys shared by both thumbs go half and half)",
        ),
        false => "",
    };
    sections[0].notes.push(writer.pick(
        format!(
            "Supuestos: Shift en cada carácter que lo necesita, un dedo fijo por tecla{shared} y \
             un orden de los modificadores convenido."
        ),
        format!(
            "Assumptions: Shift for each character that needs it, a fixed finger per key\
             {shared} and an agreed order of modifiers."
        ),
    ));
    print(&mut out, &sections)?;
    Ok(())
}

/// Dónde escribir el informe: ni el teclado, ni el proyecto, ni una base de
/// SQLite, aunque se pida reemplazar.
fn destination<'a>(
    report: &'a Path,
    board: &Path,
    project: &'a Project,
    overwrite: bool,
    lang: Lang,
) -> Result<Destination<'a>, Failure> {
    output::not_the_project(report, board, lang).map_err(|_| {
        let what = lang.pick(
            "el destino es el teclado que se analiza",
            "the destination is the keyboard being analysed",
        );
        Failure::new(CONFLICT, format!("{what}: {}", report.display()))
    })?;
    keyboard::protect(report, &project.path, lang)?;
    Ok(Destination {
        path: report,
        overwrite,
        keep: Some(&project.path),
    })
}

fn decimals(args: &Args, lang: Lang) -> Result<usize, Failure> {
    let Some(written) = args.text("--decimals", lang)? else {
        return Ok(2);
    };
    let found = written.parse().ok().filter(|decimals| *decimals <= 8);
    found.ok_or_else(|| crate::text::invalid("--decimals", lang))
}

fn options(args: &Args, lang: Lang) -> Result<Options, Failure> {
    let mut options = Options::default();
    let scope = |name: &str| match name {
        "text" => Some(Scope::Text),
        "alphabetic" => Some(Scope::Alphabetic),
        _ => None,
    };
    let scope = keyboard::choice(args, "--scope", scope, "text|alphabetic", lang)?;
    options.scope = scope.unwrap_or_default();
    let thumbs = |name: &str| match name {
        "include" => Some(Thumbs::Include),
        "exclude" => Some(Thumbs::Exclude),
        _ => None,
    };
    let thumbs = keyboard::choice(args, "--thumbs", thumbs, "include|exclude", lang)?;
    options.thumbs = thumbs.unwrap_or_default();
    let shift = |name: &str| match name {
        "opposite" => Some(ShiftHand::Opposite),
        "left" => Some(ShiftHand::Left),
        "right" => Some(ShiftHand::Right),
        _ => None,
    };
    let shift = keyboard::choice(args, "--shift", shift, "opposite|left|right", lang)?;
    options.shift = shift.unwrap_or_default();
    options.caps_lock = args.flag("--caps-lock");
    options.numpad = args.flag("--numpad");
    if let Some(written) = args.text("--lsb", lang)? {
        options.lsb = threshold(written).ok_or_else(|| {
            Failure::usage(lang.pick(
                "--lsb va de 0,25 a 3, con dos decimales como mucho",
                "--lsb goes from 0.25 to 3, with two decimals at most",
            ))
        })?;
    }
    for written in args.values("--key") {
        let invalid = || crate::text::invalid("--key", lang);
        let written = written.to_str().ok_or_else(invalid)?;
        // El carácter o la tecla pueden ser `=`.
        let split = match written.strip_suffix("==") {
            Some(character) => Some((character, "=")),
            None => written.rsplit_once('='),
        };
        let (character, key) = split.ok_or_else(invalid)?;
        let character = keyboard::typed(character, lang)?;
        if (!is_text(&character) && character != "\n") || key.is_empty() {
            return Err(invalid());
        }
        if options.chosen.insert(character, key.to_owned()).is_some() {
            return Err(invalid());
        }
    }
    Ok(options)
}

/// El umbral de LSB escrito en `u`, con punto o coma, sin pasar por un `f64`.
fn threshold(written: &str) -> Option<LsbThreshold> {
    let (units, decimals) = written.split_once([',', '.']).unwrap_or((written, "0"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(units) || !digits(decimals) || decimals.len() > 2 {
        return None;
    }
    let hundredths: u32 = format!("{decimals:0<2}").parse().ok()?;
    let units: u32 = units.parse().ok()?;
    LsbThreshold::from_hundredths(units.checked_mul(100)?.checked_add(hundredths)?)
}

/// El texto del objetivo; una tabla externa todavía no se analiza.
fn text(source: &Source, lang: Lang) -> Result<Text<'_>, Failure> {
    match &source.data {
        Data::Corpus(profile) => Ok(Text::Corpus(profile)),
        Data::Composite(composite) => Ok(Text::Composite(composite)),
        Data::External(_) => Err(external(lang)),
    }
}

fn external(lang: Lang) -> Failure {
    Failure::new(
        INVALID,
        lang.pick(
            "analizar con estadística externa llega en otra unidad",
            "analysing with external statistics comes in a later unit",
        ),
    )
}

fn analyzed(
    board: &Keyboard,
    frequencies: &Frequencies,
    options: &Options,
    lang: Lang,
) -> Result<Analysis, Failure> {
    analyze(board, frequencies, options).map_err(|error| refused(error, lang))
}

/// Por qué no se analiza, con la orden que lo arregla.
fn refused(error: AnalysisError, lang: Lang) -> Failure {
    match error {
        AnalysisError::NoCapsKey => Failure::usage(lang.pick(
            "--caps-lock necesita una tecla Caps con dedo (zka keyboard set ARCHIVO TECLA \
             --function caps)",
            "--caps-lock needs a Caps key with a finger (zka keyboard set FILE KEY \
             --function caps)",
        )),
        AnalysisError::NoFingers => Failure::new(
            INVALID,
            lang.pick(
                "no se puede escribir nada: faltan dedos en las teclas; se asignan con \
                 zka keyboard finger ARCHIVO TECLA DEDO",
                "nothing can be typed: keys have no fingers; assign them with \
                 zka keyboard finger FILE KEY FINGER",
            ),
        ),
        AnalysisError::NumpadKey(id) => Failure::usage(lang.pick(
            format!("la tecla {id} es del teclado numérico: pide usarlo con --numpad"),
            format!("key {id} is on the numeric pad: ask to use it with --numpad"),
        )),
        AnalysisError::UnknownKey(id) => {
            let what = lang.pick("no hay ninguna tecla", "there is no key");
            Failure::new(MISSING, format!("{what}: {}", table::cited(&id)))
        }
        AnalysisError::KeyDoesNotType { key, grapheme } => {
            let grapheme = table::readable(&vec![grapheme], Family::Unigrams);
            Failure::usage(lang.pick(
                format!("--key: la tecla {key} no escribe {grapheme}"),
                format!("--key: key {key} does not write {grapheme}"),
            ))
        }
        other => Failure::new(INVALID, other.to_string()),
    }
}

/// En la consola: el título, las frases y la tabla alineada.
fn print(out: &mut impl Write, sections: &[Section]) -> io::Result<()> {
    for (at, section) in sections.iter().enumerate() {
        if at > 0 {
            writeln!(out)?;
        }
        writeln!(out, "{}", section.title)?;
        for note in &section.notes {
            writeln!(out, "{note}")?;
        }
        table::aligned(out, section.rows.iter().cloned())?;
    }
    out.flush()
}
