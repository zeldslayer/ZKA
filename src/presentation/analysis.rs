//! Las partes de un análisis de teclado, en el orden en que se dan. No calcula
//! métricas: pide, da formato y ordena.

use super::foreign::{readable, visible};
use super::names::{finger_name, named, reason, shift_name};
use super::rules::{self, component_rules};
use super::warnings::warnings;
use super::Writer;
use crate::composite::Composite;
use crate::corpus::{Action, Profile};
use crate::evaluation::{
    analyze, Amount, Analysis, AnalysisError, Fraction, Frequencies, Metric, Options, Scope,
    ShiftHand, Thumbs,
};
use crate::keyboard::{Finger, Hand, Key, Keyboard};
use crate::profile::CorpusProfile;
use crate::statistics::Family;

/// Los que se dan de lo que no se puede escribir.
const MOST_MISSING: usize = 10;

/// Una parte de lo que se dice: un título, unas frases y una tabla.
#[derive(Debug, Clone)]
pub struct Section {
    /// El título de la parte.
    pub title: String,
    /// Las frases que van antes de la tabla.
    pub notes: Vec<String>,
    /// La primera fila es la cabecera, salvo que no tenga.
    pub rows: Vec<Vec<String>>,
    /// La primera fila es la cabecera.
    pub headed: bool,
    /// Qué significa cada medida; solo va en el informe.
    pub explained: Vec<(String, String)>,
    /// Detrás va el mapa del informe.
    pub map: bool,
}

impl Section {
    pub(super) fn new(title: &str) -> Self {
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

/// El texto con que se analiza.
#[derive(Debug, Clone, Copy)]
pub enum Text<'a> {
    /// Un corpus.
    Corpus(&'a CorpusProfile),
    /// Un compuesto: mezcla o suma.
    Composite(&'a Composite),
}

impl<'a> Text<'a> {
    /// Sus frecuencias, para calcular.
    pub fn frequencies(self) -> Frequencies<'a> {
        match self {
            Self::Corpus(profile) => Frequencies::from_counts(profile.counts()),
            Self::Composite(composite) => Frequencies::from_composite(composite),
        }
    }

    /// Las reglas con que se procesó lo que interviene.
    pub fn rules(self) -> Vec<&'a Profile> {
        match self {
            Self::Corpus(profile) => vec![&profile.configuration().processing],
            Self::Composite(composite) => composite
                .members()
                .iter()
                .filter(|member| match member.given() {
                    Some(weight) => weight > 0.0,
                    None => member.component().profile.counts().graphemes() > 0,
                })
                .map(|member| &member.component().profile.configuration().processing)
                .collect(),
        }
    }
}

/// Qué se ha analizado.
#[derive(Debug, Clone, Copy)]
pub struct Analyzed<'a> {
    /// El teclado.
    pub board: &'a Keyboard,
    /// De qué archivo es.
    pub file: &'a str,
    /// El nombre del texto, con su versión.
    pub label: &'a str,
    /// El texto.
    pub text: Text<'a>,
    /// Las opciones del cálculo.
    pub options: &'a Options,
}

/// Todas las partes de un análisis; la primera dice de qué es y la última son
/// los avisos. `found` es el análisis de ese texto con esas opciones; los modos
/// de Shift se calculan aquí.
pub fn sections(
    writer: Writer,
    analyzed: &Analyzed,
    found: &Analysis,
) -> Result<Vec<Section>, AnalysisError> {
    let given = sections_while(writer, analyzed, found, &|| true)?;
    Ok(given.unwrap_or_default())
}

/// Como [`sections`], preguntando a `proceed` antes de cada análisis que hace;
/// `None` si dice que no.
pub fn sections_while(
    writer: Writer,
    analyzed: &Analyzed,
    found: &Analysis,
    proceed: &dyn Fn() -> bool,
) -> Result<Option<Vec<Section>>, AnalysisError> {
    let Analyzed { board, options, .. } = *analyzed;
    let frequencies = analyzed.text.frequencies();
    let Some(shifts) = shifts(writer, board, &frequencies, options, proceed)? else {
        return Ok(None);
    };
    let mut sections = vec![
        subject(writer, analyzed, found),
        coverage(writer, found),
        missing(writer, found),
        loads(writer, found, options.thumbs),
        metrics(writer, found),
        shifts,
        capitals(writer, found),
    ];
    sections.extend(other_thumb(writer, found));
    sections.push(warnings(writer, analyzed, found));
    Ok(Some(sections))
}

/// De qué es el análisis.
fn subject(writer: Writer, analyzed: &Analyzed, found: &Analysis) -> Section {
    let Analyzed {
        board,
        file,
        label,
        text,
        options,
    } = *analyzed;
    let mut section = Section::new(writer.pick("Análisis de teclado", "Keyboard analysis"));
    let name = visible(board.name());
    let file = visible(file);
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
    section.row([writer.pick("Texto", "Text"), label]);
    let rules = match text {
        Text::Composite(composite) => component_rules(composite, writer.lang),
        _ => text
            .rules()
            .first()
            .map_or_else(String::new, |rules| rules::describe(rules, writer.lang)),
    };
    section.row([writer.pick("Reglas", "Rules"), &rules]);
    let removes = |rules: &&Profile| {
        let mut actions = rules.rules().map(|(_, action)| action);
        actions.any(|action| !matches!(action, Action::Preserve))
    };
    if text.rules().into_iter().any(|rules| removes(&rules)) {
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
    // Solo si lo hay: sin él no hay nada que decir.
    if board.keys().iter().any(Key::is_numpad) {
        let numpad = if options.numpad {
            writer.pick("para cifras y signos", "for figures and signs")
        } else {
            writer.pick("no se usa", "not used")
        };
        section.row([writer.pick("Teclado numérico", "Numeric pad"), numpad]);
    }
    if !options.chosen.is_empty() {
        let chosen = options.chosen.iter().map(|(character, key)| {
            let character = readable(&vec![character.clone()], Family::Unigrams);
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
        let shown = readable(&vec![grapheme.clone()], Family::Unigrams);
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
    proceed: &dyn Fn() -> bool,
) -> Result<Option<Section>, AnalysisError> {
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
        if !proceed() {
            return Ok(None);
        }
        let options = Options {
            shift,
            ..options.clone()
        };
        let found = analyze(board, frequencies, &options)?;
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
    Ok(Some(section))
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
