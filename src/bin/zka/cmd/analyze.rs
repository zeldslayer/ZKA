//! `keyboard analyze`: presenta el análisis de `zka_core::evaluation`. No
//! calcula métricas: pide, da formato y escribe.

use std::io::{self, Write};
use std::path::Path;

use zka_core::corpus::{Action, Profile};
use zka_core::evaluation::{
    analyze, Amount, Analysis, AnalysisError, Fraction, Frequencies, Metric, Options, Scope,
    ShiftHand, Starts, Thumbs, Unreachable,
};
use zka_core::keyboard::{is_text, Finger, Hand, Keyboard};
use zka_core::statistics::Family;

use crate::args::Args;
use crate::cmd::unicode;
use crate::cmd::{keyboard, report};
use crate::fail::{Failure, CONFLICT, INVALID, MISSING};
use crate::note;
use crate::number::{self, Format, Value};
use crate::output::{self, Destination};
use crate::project::Project;
use crate::source::{Data, Source};
use crate::table;
use crate::text::Lang;

#[path = "analyze_html.rs"]
mod html;

/// Los que se dan de lo que no se puede escribir.
const MOST_MISSING: usize = 10;

/// Una parte de lo que se dice: un título, unas frases y una tabla.
struct Section {
    title: String,
    notes: Vec<String>,
    /// La primera fila es la cabecera, salvo que no tenga.
    rows: Vec<Vec<String>>,
    headed: bool,
    /// Qué significa cada medida; solo va en el informe.
    explained: Vec<(String, String)>,
    /// Detrás va el mapa del informe.
    map: bool,
}

impl Section {
    fn new(title: &str) -> Self {
        Self {
            title: title.to_owned(),
            notes: Vec::new(),
            rows: Vec::new(),
            headed: true,
            explained: Vec::new(),
            map: false,
        }
    }

    fn explain(&mut self, name: &str, sentence: &str) {
        self.explained.push((name.to_owned(), sentence.to_owned()));
    }

    fn row<const N: usize>(&mut self, cells: [&str; N]) {
        self.rows.push(cells.map(str::to_owned).to_vec());
    }
}

/// Cómo se escriben las cifras.
#[derive(Clone, Copy)]
struct Writer {
    lang: Lang,
    format: Format,
}

impl Writer {
    fn pick<T>(self, es: T, en: T) -> T {
        self.lang.pick(es, en)
    }

    fn unavailable(self) -> String {
        self.pick("no disponible", "not available").to_owned()
    }

    fn undefined(self) -> String {
        self.pick("indefinido", "undefined").to_owned()
    }

    /// El cociente por `times`, con las cifras pedidas; `%` o no.
    fn quotient(self, found: Option<Fraction>, times: u128, hundred: u128) -> Option<String> {
        let found = match found {
            None => return Some(self.unavailable()),
            Some(found) => found,
        };
        let value = match (found.part, found.whole) {
            _ if found.whole.is_zero() => return Some(self.undefined()),
            (Amount::Count(part), Amount::Count(whole)) => {
                Value::Exact(part * times, whole * hundred)
            }
            (part, whole) => {
                Value::Float(part.value() * times as f64 / (whole.value() * hundred as f64))
            }
        };
        Some(self.format.percent(value))
    }

    fn percent(self, found: Option<Fraction>) -> String {
        let defined = found.is_some_and(|found| !found.whole.is_zero());
        let mut text = self.quotient(found, 1, 1).unwrap_or_default();
        // Lo que no llega al total no se escribe como el total.
        let short = found.is_some_and(|found| match (found.part, found.whole) {
            (Amount::Count(part), Amount::Count(whole)) => part < whole,
            (part, whole) => number::significant(part.value() / whole.value()) < 1.0,
        });
        if defined && short && text == self.format.percent(Value::Exact(1, 1)) {
            // La mayor cantidad por debajo de 100 que se puede escribir.
            let nines = "9".repeat(self.format.decimals);
            text = match self.format.decimals {
                0 => ">99".to_owned(),
                _ => format!(">99{}{nines}", self.format.separator),
            };
        }
        if defined {
            text.push_str(self.pick(" %", "%"));
        }
        text
    }

    /// La parte entre el total, sin multiplicar.
    fn plain_quotient(self, found: Option<Fraction>) -> String {
        self.quotient(found, 1, 100).unwrap_or_default()
    }

    /// Un conteo; una mezcla no los tiene.
    fn amount(self, amount: Option<Amount>) -> String {
        match amount {
            None => self.unavailable(),
            Some(Amount::Count(count)) => count.to_string(),
            Some(Amount::Rate(_)) => "—".to_owned(),
        }
    }

    /// `12 de 14` y su porcentaje.
    fn covered(self, found: Option<Fraction>) -> [String; 2] {
        let of = self.pick("de", "of");
        let counted = match found.map(|found| (found.part, found.whole)) {
            None => self.unavailable(),
            Some((Amount::Count(produced), Amount::Count(required))) => {
                format!("{produced} {of} {required}")
            }
            Some(_) => "—".to_owned(),
        };
        [counted, self.percent(found)]
    }
}

pub fn run(args: &Args, lang: Lang) -> Result<(), Failure> {
    let words = args.positionals();
    let [_, _, file, target] = words else {
        return Err(crate::cmd::unknown(lang));
    };
    args.allow(
        &[
            "--caps-lock",
            "--decimals",
            "--key",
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
    // La tecla se nombra como en las demás órdenes: id o lo que escribe.
    for key in options.chosen.values_mut() {
        *key = keyboard::key_of(&board, key, lang)?;
    }
    let source = Source::load(&project, target)?;
    let frequencies = frequencies(&source, lang)?;
    let found = analyzed(&board, &frequencies, &options, lang)?;
    let mut sections = vec![
        subject(writer, &board, file, &source, &options, &found),
        coverage(writer, &found),
        missing(writer, &found),
        loads(writer, &found, options.thumbs),
        metrics(writer, &found),
        shifts(writer, &board, &frequencies, &options, lang)?,
        capitals(writer, &found),
    ];
    sections.extend(other_thumb(writer, &found));
    sections.push(warnings(writer, &board, &source, &found));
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
    sections[0].notes.push(
        writer
            .pick(
                "Supuestos: Shift en cada carácter que lo necesita, un dedo fijo por tecla y un \
                 orden de los modificadores convenido.",
                "Assumptions: Shift for each character that needs it, a fixed finger per key \
                 and an agreed order of modifiers.",
            )
            .to_owned(),
    );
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

fn frequencies<'a>(source: &'a Source, lang: Lang) -> Result<Frequencies<'a>, Failure> {
    match &source.data {
        Data::Corpus(profile) => Ok(Frequencies::from_counts(profile.counts())),
        Data::Composite(composite) => Ok(Frequencies::from_composite(composite)),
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
    analyze(board, frequencies, options).map_err(|error| match error {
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
    })
}

fn shift_name(writer: Writer, shift: ShiftHand) -> &'static str {
    match shift {
        ShiftHand::Opposite => writer.pick("la mano contraria", "the opposite hand"),
        ShiftHand::Left => writer.pick("la izquierda", "the left hand"),
        ShiftHand::Right => writer.pick("la derecha", "the right hand"),
    }
}

/// De qué es el análisis.
fn subject(
    writer: Writer,
    board: &Keyboard,
    file: &Path,
    source: &Source,
    options: &Options,
    found: &Analysis,
) -> Section {
    let mut section = Section::new(writer.pick("Análisis de teclado", "Keyboard analysis"));
    let name = table::visible(board.name());
    let file = table::visible(&file.display().to_string());
    let scope = match options.scope {
        Scope::Text => writer.pick("todo lo escrito", "everything written"),
        Scope::Alphabetic => writer.pick("solo lo alfabético", "alphabetic only"),
    };
    section.headed = false;
    let (major, minor, patch) = found.unicode_version();
    section.row([
        writer.pick("Teclado", "Keyboard"),
        &format!("{name} ({file})"),
    ]);
    section.row([writer.pick("Texto", "Text"), &source.label]);
    let rules = match &source.data {
        Data::Composite(composite) => report::component_rules(composite, writer.lang),
        _ => source.rules().first().map_or_else(String::new, |rules| {
            crate::rules::describe(rules, writer.lang)
        }),
    };
    section.row([writer.pick("Reglas", "Rules"), &rules]);
    let removes = |rules: &&Profile| {
        let mut actions = rules.rules().map(|(_, action)| action);
        actions.any(|action| !matches!(action, Action::Preserve))
    };
    if source.rules().iter().any(removes) {
        section.notes.push(
            writer
                .pick(
                    "Lo que las reglas quitan del texto no está en ninguna cifra.",
                    "What the rules take out of the text is in none of the figures.",
                )
                .to_owned(),
        );
    }
    section.row([writer.pick("Ámbito", "Scope"), scope]);
    let thumbs = match options.thumbs {
        Thumbs::Include => writer.pick("incluidos", "included"),
        Thumbs::Exclude => writer.pick("excluidos del ritmo", "left out of hand rhythm"),
    };
    section.row([writer.pick("Pulgares", "Thumbs"), thumbs]);
    section.row([
        writer.pick("Shift preferido", "Preferred Shift"),
        shift_name(writer, options.shift),
    ]);
    let caps = if options.caps_lock {
        writer.pick(
            "se usa en las rachas de mayúsculas",
            "used for runs of capitals",
        )
    } else {
        writer.pick("no se usa", "not used")
    };
    section.row([writer.pick("Bloq Mayús", "Caps Lock"), caps]);
    if !options.chosen.is_empty() {
        let chosen = options.chosen.iter().map(|(character, key)| {
            let character = table::readable(&vec![character.clone()], Family::Unigrams);
            format!("{character}={key}")
        });
        let chosen = chosen.collect::<Vec<_>>().join(" ");
        section.row([writer.pick("Teclas elegidas", "Chosen keys"), &chosen]);
    }
    section.row(["Unicode", &format!("{major}.{minor}.{patch}")]);
    section
}

/// Cuánto del texto se puede escribir.
fn coverage(writer: Writer, found: &Analysis) -> Section {
    let mut section = Section::new(writer.pick("Cobertura", "Coverage"));
    section.row([
        writer.pick("Medida", "Measure"),
        writer.pick("Cuántos", "How many"),
        "%",
    ]);
    for (what, fraction) in [
        (
            writer.pick("Grafemas escritos", "Graphemes typed"),
            found.coverage(),
        ),
        (
            writer.pick("Grafemas distintos", "Distinct graphemes"),
            found.unique_coverage(),
        ),
        (
            writer.pick("De todo lo contado", "Of everything counted"),
            found.total_coverage(),
        ),
    ] {
        let [counted, percent] = writer.covered(fraction);
        section.row([what, &counted, &percent]);
    }
    section.map = true;
    section.explain(
        writer.pick("Grafemas escritos", "Graphemes typed"),
        writer.pick(
            "De las apariciones de grafemas del ámbito, las que el teclado puede escribir.",
            "Of the grapheme occurrences in scope, those the keyboard can type.",
        ),
    );
    section.explain(
        writer.pick("Grafemas distintos", "Distinct graphemes"),
        writer.pick(
            "Lo mismo contando cada grafema una sola vez.",
            "The same, counting each grapheme once.",
        ),
    );
    section.explain(
        writer.pick("De todo lo contado", "Of everything counted"),
        writer.pick(
            "Lo escrito sobre todo lo contado, también lo que queda fuera del ámbito.",
            "What is typed over everything counted, including what is out of scope.",
        ),
    );
    section
}

/// Lo que no se puede escribir, lo más frecuente primero.
fn missing(writer: Writer, found: &Analysis) -> Section {
    let title = writer.pick(
        "Lo que no se puede escribir (los diez más frecuentes)",
        "What cannot be typed (the ten most frequent)",
    );
    let mut section = Section::new(title);
    let mut missing: Vec<(&String, Amount)> = match found.missing() {
        Some(missing) => missing.iter().map(|(g, n)| (g, *n)).collect(),
        None => {
            section.notes.push(writer.unavailable());
            return section;
        }
    };
    if missing.is_empty() {
        section
            .notes
            .push(writer.pick("nada", "nothing").to_owned());
        return section;
    }
    missing.sort_by(|one, other| other.1.value().total_cmp(&one.1.value()));
    section.row([
        writer.pick("Grafema", "Grapheme"),
        writer.pick("Veces", "Times"),
        writer.pick("% de lo contado", "% of what was counted"),
        writer.pick("Por qué", "Why"),
    ]);
    for (grapheme, times) in missing.into_iter().take(MOST_MISSING) {
        let shown = table::readable(&vec![grapheme.clone()], Family::Unigrams);
        let why = found.why_missing(grapheme);
        section.row([
            &shown,
            &writer.amount(Some(times)),
            &writer.percent(found.missing_share(grapheme)),
            &why.map_or_else(|| writer.unavailable(), |why| reason(writer, why)),
        ]);
    }
    section
}

/// La causa en claro.
fn reason(writer: Writer, why: Unreachable) -> String {
    let [es, en] = match why {
        Unreachable::NotOnKeyboard => ["no está en el teclado", "not on the keyboard"],
        Unreachable::NoFinger => ["en una tecla sin dedo", "on a key with no finger"],
        Unreachable::IdleLayer => [
            "en una capa que nada activa",
            "on a layer nothing activates",
        ],
        Unreachable::NoModifier => ["falta Shift o AltGr", "no Shift or AltGr key"],
        Unreachable::FingerClash => ["los dedos chocan", "the fingers clash"],
        Unreachable::ChosenKey => ["por --key", "because of --key"],
    };
    writer.pick(es, en).to_owned()
}

fn finger_name(writer: Writer, finger: Finger) -> String {
    let name = match finger {
        Finger::Lp => writer.pick("Meñique izquierdo", "Left pinky"),
        Finger::Lr => writer.pick("Anular izquierdo", "Left ring"),
        Finger::Lm => writer.pick("Corazón izquierdo", "Left middle"),
        Finger::Li => writer.pick("Índice izquierdo", "Left index"),
        Finger::Lt => writer.pick("Pulgar izquierdo", "Left thumb"),
        Finger::Rt => writer.pick("Pulgar derecho", "Right thumb"),
        Finger::Ri => writer.pick("Índice derecho", "Right index"),
        Finger::Rm => writer.pick("Corazón derecho", "Right middle"),
        Finger::Rr => writer.pick("Anular derecho", "Right ring"),
        Finger::Rp => writer.pick("Meñique derecho", "Right pinky"),
    };
    format!("{name} ({})", finger.code())
}

/// La carga de cada dedo y de cada mano.
fn loads(writer: Writer, found: &Analysis, thumbs: Thumbs) -> Section {
    let mut section = Section::new(writer.pick("Carga por dedo y mano", "Load by finger and hand"));
    section.row([
        writer.pick("Dedo o mano", "Finger or hand"),
        writer.pick("Pulsaciones", "Key presses"),
        "%",
    ]);
    let mut row = |name: &str, load: Option<Fraction>| {
        let presses = writer.amount(load.map(|load| load.part));
        section.row([name, &presses, &writer.percent(load)]);
    };
    for finger in Finger::ALL {
        row(&finger_name(writer, finger), found.finger(finger));
    }
    // Las dos vistas van; se marca la de la política de pulgares (D-108).
    let mark = writer.pick(" (equilibrio)", " (balance)");
    let with = |name: &str, chosen: Thumbs| match thumbs == chosen {
        true => format!("{name}{mark}"),
        false => name.to_owned(),
    };
    for (hand, name) in [
        (
            Hand::Left,
            writer.pick("Mano izquierda, con pulgar", "Left hand, with thumb"),
        ),
        (
            Hand::Right,
            writer.pick("Mano derecha, con pulgar", "Right hand, with thumb"),
        ),
    ] {
        row(&with(name, Thumbs::Include), found.hand(hand));
    }
    for (hand, name) in [
        (
            Hand::Left,
            writer.pick("Mano izquierda, sin pulgares", "Left hand, without thumbs"),
        ),
        (
            Hand::Right,
            writer.pick("Mano derecha, sin pulgares", "Right hand, without thumbs"),
        ),
    ] {
        row(&with(name, Thumbs::Exclude), found.non_thumb_hand(hand));
    }
    row(
        writer.pick("Los dos pulgares", "Both thumbs"),
        found.thumbs(),
    );
    row("Total", found.total_load());
    let per = writer.pick("Pulsaciones por carácter", "Key presses per character");
    let found = writer.plain_quotient(found.keys_per_grapheme());
    section.row([per, &found]);
    section.explain(
        writer.pick("Carga de un dedo o una mano", "Load of a finger or a hand"),
        writer.pick(
            "Su parte de las pulsaciones; sin pulgares, de las que no son de un pulgar.",
            "Its share of key presses; without thumbs, of those not made by a thumb.",
        ),
    );
    section.explain(
        per,
        writer.pick(
            "Cuántas teclas se pulsan de media por cada grafema escrito (KPG).",
            "How many keys are pressed on average for each grapheme typed (KPG).",
        ),
    );
    section.explain(
        writer.pick("Equilibrio", "Balance"),
        writer.pick(
            "El reparto entre manos que corresponde a la política de pulgares elegida: con \
             pulgar si cuentan, sin pulgares si se excluyen.",
            "The split between hands that matches the chosen thumb policy: with thumbs if \
             they count, without them if they are left out.",
        ),
    );
    section
}

/// El nombre en claro de una métrica y qué cuenta, en una frase.
fn named(writer: Writer, metric: Metric) -> (String, String) {
    use Metric::*;
    let (name, [es, en]): (String, [&str; 2]) = match metric {
        Sfb => (
            writer
                .pick(
                    "SFB: mismo dedo, otra tecla, seguidas",
                    "SFB: same finger, other key, in a row",
                )
                .to_owned(),
            [
                "Parejas de pulsaciones seguidas con un mismo dedo en dos teclas distintas.",
                "Pairs of consecutive key presses by one finger on two different keys.",
            ],
        ),
        Skb => (
            writer
                .pick(
                    "SKB: la misma tecla dos veces seguidas",
                    "SKB: the same key twice in a row",
                )
                .to_owned(),
            [
                "Parejas de pulsaciones seguidas en la misma tecla.",
                "Pairs of consecutive key presses on the same key.",
            ],
        ),
        SfsSame(between) => (
            writer.pick(
                format!("SFS a {between}: mismo dedo y tecla, con {between} en medio"),
                format!("SFS at {between}: same finger and key, {between} in between"),
            ),
            [
                "Dos pulsaciones de una misma tecla separadas por otras.",
                "Two presses of one key with others in between.",
            ],
        ),
        SfsOther(between) => (
            writer.pick(
                format!("SFS a {between}: mismo dedo, otra tecla, con {between} en medio"),
                format!("SFS at {between}: same finger, other key, {between} in between"),
            ),
            [
                "Dos teclas distintas de un mismo dedo, con otras pulsaciones en medio.",
                "Two different keys of one finger with other presses in between.",
            ],
        ),
        Alternation => (
            writer
                .pick("ALT: cambio de mano", "ALT: hands alternate")
                .to_owned(),
            [
                "Parejas seguidas en que la segunda pulsación es de la otra mano.",
                "Consecutive pairs where the second press is by the other hand.",
            ],
        ),
        SameHand => (
            writer
                .pick("Misma mano dos veces", "Same hand twice")
                .to_owned(),
            [
                "Parejas seguidas pulsadas con una misma mano.",
                "Consecutive pairs pressed by one hand.",
            ],
        ),
        Inward2 => (
            writer
                .pick("Roll de dos hacia dentro", "Two-key inward roll")
                .to_owned(),
            [
                "Pulsaciones seguidas de una mano que van del meñique hacia el pulgar.",
                "Consecutive presses of one hand moving from the pinky towards the thumb.",
            ],
        ),
        Outward2 => (
            writer
                .pick("Roll de dos hacia fuera", "Two-key outward roll")
                .to_owned(),
            [
                "Pulsaciones seguidas de una mano que van del pulgar hacia el meñique.",
                "Consecutive presses of one hand moving from the thumb towards the pinky.",
            ],
        ),
        InwardThumb2 => (
            writer
                .pick(
                    "Roll de dos hacia dentro, con pulgar",
                    "Two-key inward roll, with a thumb",
                )
                .to_owned(),
            [
                "Los rolls anteriores en que interviene un pulgar; ya están contados en ellos.",
                "The rolls above that involve a thumb; they are already counted there.",
            ],
        ),
        OutwardThumb2 => (
            writer
                .pick(
                    "Roll de dos hacia fuera, con pulgar",
                    "Two-key outward roll, with a thumb",
                )
                .to_owned(),
            [
                "Los rolls anteriores en que interviene un pulgar; ya están contados en ellos.",
                "The rolls above that involve a thumb; they are already counted there.",
            ],
        ),
        Inward3 => (
            writer
                .pick("Roll de tres hacia dentro", "Three-key inward roll")
                .to_owned(),
            [
                "Pulsaciones seguidas de una mano que van del meñique hacia el pulgar.",
                "Consecutive presses of one hand moving from the pinky towards the thumb.",
            ],
        ),
        Outward3 => (
            writer
                .pick("Roll de tres hacia fuera", "Three-key outward roll")
                .to_owned(),
            [
                "Pulsaciones seguidas de una mano que van del pulgar hacia el meñique.",
                "Consecutive presses of one hand moving from the thumb towards the pinky.",
            ],
        ),
        InwardThumb3 => (
            writer
                .pick(
                    "Roll de tres hacia dentro, con pulgar",
                    "Three-key inward roll, with a thumb",
                )
                .to_owned(),
            [
                "Los rolls anteriores en que interviene un pulgar; ya están contados en ellos.",
                "The rolls above that involve a thumb; they are already counted there.",
            ],
        ),
        OutwardThumb3 => (
            writer
                .pick(
                    "Roll de tres hacia fuera, con pulgar",
                    "Three-key outward roll, with a thumb",
                )
                .to_owned(),
            [
                "Los rolls anteriores en que interviene un pulgar; ya están contados en ellos.",
                "The rolls above that involve a thumb; they are already counted there.",
            ],
        ),
        Redirect => (
            writer
                .pick(
                    "Redirect: una mano cambia de sentido",
                    "Redirect: one hand turns back",
                )
                .to_owned(),
            [
                "Tres pulsaciones de una mano que van en un sentido y vuelven.",
                "Three presses of one hand that go one way and come back.",
            ],
        ),
        RedirectThumb => (
            writer
                .pick("Redirect con pulgar", "Redirect with a thumb")
                .to_owned(),
            [
                "Los redirects en que interviene un pulgar; ya están contados en ellos.",
                "The redirects that involve a thumb; they are already counted there.",
            ],
        ),
        WeakRedirect => (
            writer
                .pick(
                    "Redirect débil: sin índice ni pulgar",
                    "Weak redirect: no index or thumb",
                )
                .to_owned(),
            [
                "Los redirects sin índice ni pulgar.",
                "The redirects without an index finger or a thumb.",
            ],
        ),
        FullAlternation => (
            writer
                .pick("Alternación completa", "Full alternation")
                .to_owned(),
            [
                "Tres pulsaciones que cambian de mano cada vez.",
                "Three presses that switch hands every time.",
            ],
        ),
        TwoThenSwitch => (
            writer.pick("Dos y cambio", "Two, then switch").to_owned(),
            [
                "Dos pulsaciones de una mano y la tercera de la otra.",
                "Two presses of one hand and the third of the other.",
            ],
        ),
        SwitchThenTwo => (
            writer.pick("Cambio y dos", "Switch, then two").to_owned(),
            [
                "Una pulsación de una mano y dos de la otra.",
                "One press of one hand and two of the other.",
            ],
        ),
        OneHand => (
            writer
                .pick("Tres con una mano", "Three with one hand")
                .to_owned(),
            [
                "Tres pulsaciones de una misma mano.",
                "Three presses of one hand.",
            ],
        ),
        CommunityRollIn => (
            "community.roll_in".to_owned(),
            [
                "Vista comunitaria: dos dedos seguidos de una mano hacia dentro y una pulsación \
             de la otra, antes o después.",
                "Community view: two fingers of one hand in a row moving inwards, and one press \
             of the other hand before or after.",
            ],
        ),
        CommunityRollOut => (
            "community.roll_out".to_owned(),
            [
                "Como la anterior, hacia fuera.",
                "Like the one above, moving outwards.",
            ],
        ),
        CommunityOnehandIn => (
            "community.onehand_in".to_owned(),
            [
                "Nombre comunitario del roll de tres hacia dentro.",
                "Community name of the three-key inward roll.",
            ],
        ),
        CommunityOnehandOut => (
            "community.onehand_out".to_owned(),
            [
                "Nombre comunitario del roll de tres hacia fuera.",
                "Community name of the three-key outward roll.",
            ],
        ),
        CommunityAlternate => (
            "community.alternate".to_owned(),
            [
                "Nombre comunitario de la alternación completa.",
                "Community name of full alternation.",
            ],
        ),
        CommunityRedirect => (
            "community.redirect".to_owned(),
            [
                "Nombre comunitario del redirect.",
                "Community name of the redirect.",
            ],
        ),
        CommunityBadRedirect => (
            "community.bad_redirect".to_owned(),
            [
                "Nombre comunitario del redirect débil.",
                "Community name of the weak redirect.",
            ],
        ),
    };
    (name, writer.pick(es, en).to_owned())
}

fn metrics(writer: Writer, found: &Analysis) -> Section {
    let mut section = Section::new(writer.pick("Métricas", "Metrics"));
    section.row([
        writer.pick("Métrica", "Metric"),
        writer.pick("Veces", "Times"),
        "%",
        writer.pick("Por 1000 grafemas", "Per 1000 graphemes"),
    ]);
    for metric in found.metrics() {
        let fraction = found.metric(metric);
        let (name, sentence) = named(writer, metric);
        section.row([
            &name,
            &writer.amount(fraction.map(|f| f.part)),
            &writer.percent(fraction),
            &writer.plain_quotient(found.per_thousand(metric)),
        ]);
        section.explain(&name, &sentence);
    }
    section
}

/// Lo mismo con cada Shift preferido.
fn shifts(
    writer: Writer,
    board: &Keyboard,
    frequencies: &Frequencies,
    options: &Options,
    lang: Lang,
) -> Result<Section, Failure> {
    let title = writer.pick("Modos de Shift", "Ways to use Shift");
    let mut section = Section::new(title);
    let modes = [ShiftHand::Opposite, ShiftHand::Left, ShiftHand::Right];
    let measures = [
        "SFB",
        "ALT",
        writer.pick("Meñique izquierdo", "Left pinky"),
        writer.pick("Meñique derecho", "Right pinky"),
        writer.pick("Pulsaciones por carácter", "Key presses per character"),
        writer.pick(
            "Veces sin el Shift preferido",
            "Times without the preferred Shift",
        ),
    ];
    let mut columns = Vec::new();
    for shift in modes {
        let options = Options {
            shift,
            ..options.clone()
        };
        let found = analyzed(board, frequencies, &options, lang)?;
        columns.push([
            writer.percent(found.metric(Metric::Sfb)),
            writer.percent(found.metric(Metric::Alternation)),
            writer.percent(found.finger(Finger::Lp)),
            writer.percent(found.finger(Finger::Rp)),
            writer.plain_quotient(found.keys_per_grapheme()),
            writer.amount(found.fallbacks()),
        ]);
    }
    section.row([
        writer.pick("Medida", "Measure"),
        writer.pick("contraria", "opposite"),
        writer.pick("izquierdo", "left"),
        writer.pick("derecho", "right"),
    ]);
    for (at, measure) in measures.into_iter().enumerate() {
        section.row([measure, &columns[0][at], &columns[1][at], &columns[2][at]]);
    }
    section.explain(
        title,
        writer.pick(
            "El mismo análisis prefiriendo cada vez un Shift: el de la mano contraria a la \
             de la tecla, el izquierdo o el derecho. Si el preferido no puede ser, se usa \
             el otro y se cuenta.",
            "The same analysis preferring one Shift each time: that of the hand opposite \
             the key, the left one or the right one. If the preferred one cannot be used, \
             the other is, and it is counted.",
        ),
    );
    Ok(section)
}

fn capitals(writer: Writer, found: &Analysis) -> Section {
    let mut section = Section::new(writer.pick("Mayúsculas seguidas", "Capitals in a row"));
    let capitals = found.capitals();
    section.row([
        writer.pick("Medida", "Measure"),
        writer.pick("Veces", "Times"),
    ]);
    for (name, amount) in [
        (writer.pick("Mayúsculas", "Capitals"), capitals.total),
        (
            writer.pick("En rachas de dos o más", "In runs of two or more"),
            capitals.in_runs,
        ),
        (writer.pick("Rachas", "Runs"), capitals.runs),
    ] {
        section.row([name, &writer.amount(amount)]);
    }
    section.explain(
        writer.pick("Rachas", "Runs"),
        writer.pick(
            "Dos o más mayúsculas seguidas en el texto, con cualquier teclado.",
            "Two or more capitals in a row in the text, whatever the keyboard.",
        ),
    );
    section
}

/// El escenario con el pulgar contrario, si lo hay.
fn other_thumb(writer: Writer, found: &Analysis) -> Option<Section> {
    let other = found.other_thumb()?;
    let mut section = Section::new(writer.pick("Con el pulgar contrario", "With the other thumb"));
    if !other.is_comparable() {
        section.notes.push(
            writer
                .pick(
                    "Con el otro pulgar no se escribe lo mismo: sus cifras no se comparan.",
                    "The other thumb does not type the same: its figures are not compared.",
                )
                .to_owned(),
        );
    }
    section.row([
        writer.pick("Medida", "Measure"),
        writer.pick("Dedos asignados", "Assigned fingers"),
        writer.pick("Pulgar contrario", "Other thumb"),
    ]);
    let [both, contrary] = [found, other].map(|found| {
        let [_, coverage] = writer.covered(found.coverage());
        [
            coverage,
            writer.percent(found.metric(Metric::Alternation)),
            writer.percent(found.metric(Metric::SameHand)),
            writer.percent(found.hand(Hand::Left)),
            writer.percent(found.hand(Hand::Right)),
            writer.percent(found.metric(Metric::Sfb)),
            writer.percent(found.metric(Metric::SfsSame(1))),
            writer.percent(found.metric(Metric::SfsOther(1))),
        ]
    });
    let names = [
        writer.pick("Cobertura", "Coverage").to_owned(),
        named(writer, Metric::Alternation).0,
        named(writer, Metric::SameHand).0,
        writer
            .pick("Mano izquierda, con pulgar", "Left hand, with thumb")
            .to_owned(),
        writer
            .pick("Mano derecha, con pulgar", "Right hand, with thumb")
            .to_owned(),
        named(writer, Metric::Sfb).0,
        named(writer, Metric::SfsSame(1)).0,
        named(writer, Metric::SfsOther(1)).0,
    ];
    for ((name, one), other) in names.iter().zip(&both).zip(&contrary) {
        section.row([name, one, other]);
    }
    section.explain(
        writer.pick("Pulgar contrario", "Other thumb"),
        writer.pick(
            "El mismo análisis pulsando con el otro pulgar las teclas que comparten los dos.",
            "The same analysis pressing the keys shared by both thumbs with the other one.",
        ),
    );
    Some(section)
}

/// Lo que hay que saber antes de fiarse de las cifras.
fn warnings(writer: Writer, board: &Keyboard, source: &Source, found: &Analysis) -> Section {
    let mut section = Section::new(writer.pick("Avisos", "Warnings"));
    let notes = &mut section.notes;
    if found.other_thumb().is_some() {
        let shared = board.keys().iter().filter(|key| {
            key.shared_thumb && found.key(&key.id).is_some_and(|presses| !presses.is_zero())
        });
        let shared: Vec<&str> = shared.map(|key| key.id.as_str()).collect();
        // Sin pulsaciones que decir no hay teclas que nombrar.
        let shared = match shared.is_empty() {
            true => String::new(),
            false => format!(" ({})", shared.join(" ")),
        };
        notes.push(writer.pick(
            format!(
                "Se pulsan teclas que comparten los pulgares{shared}: el ritmo de las manos \
                 depende de con cuál se pulsen."
            ),
            format!(
                "Keys shared by both thumbs are pressed{shared}: hand rhythm depends on \
                 which thumb presses them."
            ),
        ));
    }
    if let Some(labels) = keyboard::idle_labels(board, writer.lang) {
        notes.push(labels);
    }
    match found.starts() {
        Starts::Dominant { grapheme, part } => {
            let grapheme = table::readable(&vec![grapheme.clone()], Family::Unigrams);
            let part = writer.percent(Some(*part));
            notes.push(writer.pick(
                format!(
                    "«{grapheme}» empieza el {part} de las líneas: puede ser el formato de los \
                     textos, como viñetas o sangrías, y no lo que se escribe."
                ),
                format!(
                    "\"{grapheme}\" starts {part} of the lines: it may be the layout of the \
                     texts, such as bullets or indentation, rather than what gets typed."
                ),
            ));
        }
        Starts::NoLineBreaks => notes.push(
            writer
                .pick(
                    "Inicios de línea: no aplicable, no hay saltos de línea en el texto.",
                    "Line starts: not applicable, the text has no line breaks.",
                )
                .to_owned(),
        ),
        Starts::Unavailable => notes.push(
            writer
                .pick(
                    "Inicios de línea: no disponible (faltan los pares, o es una mezcla).",
                    "Line starts: not available (pairs are missing, or it is a mix).",
                )
                .to_owned(),
        ),
        Starts::Few | Starts::Spread => {}
    }
    let mixed = matches!(&source.data, Data::Composite(c) if c.counts().is_none());
    if mixed {
        notes.push(
            writer
                .pick(
                    "Una mezcla promedia proporciones: no tiene conteos (—).",
                    "A mix averages proportions: it has no counts (—).",
                )
                .to_owned(),
        );
    }
    if found.metrics().iter().any(|m| found.metric(*m).is_none()) {
        notes.push(
            writer
                .pick(
                    "«no disponible»: faltan n-gramas en el corpus, o hay rachas escritas con \
                     Bloq Mayús (lo que mira tres pulsaciones), o, con 2 o más en medio, algún \
                     grafema no se escribe con una sola pulsación o algo interrumpe.",
                    "\"not available\": the corpus lacks n-grams, or runs are typed with Caps \
                     Lock (anything looking at three key presses), or, with 2 or more in \
                     between, some grapheme takes more than one key press or something \
                     interrupts.",
                )
                .to_owned(),
        );
    }
    if notes.is_empty() {
        notes.push(writer.pick("ninguno", "none").to_owned());
    }
    section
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
