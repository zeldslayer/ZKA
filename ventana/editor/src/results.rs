//! Las cifras ya escritas. Las calcula `zka_core::evaluation` y las escribe
//! `zka_core::presentation`; aquí solo se restan para la diferencia.

use std::cmp::Ordering;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use zka_core::effort::Profile;
use zka_core::evaluation::{
    Amount, Analysis, AnalysisError, Fraction, LsbThreshold, Metric, Options as Core, Scope,
    ShiftHand, Thumbs,
};
use zka_core::keyboard::{Finger, Hand, Keyboard};
use zka_core::presentation::number::Value;
use zka_core::presentation::{
    effort_help, finger_name, idle_labels, lsb_sentence, named, sections_while, travel_sentence,
    unrested, Analyzed,
};

use crate::open::idle_words;
use crate::project::Loaded;
use crate::words::{LANG, WRITER};

/// Las opciones del cálculo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    /// Qué grafemas cuentan: `text` o `alphabetic`.
    #[serde(with = "ScopeName")]
    pub scope: Scope,
    /// Los pulgares en el ritmo: `include` o `exclude`.
    #[serde(with = "ThumbsName")]
    pub thumbs: Thumbs,
    /// El Shift preferido: `opposite`, `left` o `right`.
    #[serde(with = "ShiftName")]
    pub shift: ShiftHand,
    /// Las rachas de mayúsculas, con Bloq Mayús.
    pub caps_lock: bool,
    /// Las cifras, con el teclado numérico (Q140).
    pub numpad: bool,
    /// Desde qué separación hay LSB, en centésimas de `u`: de 25 a 300.
    #[serde(deserialize_with = "threshold")]
    pub lsb: LsbThreshold,
}

fn threshold<'de, D: Deserializer<'de>>(from: D) -> Result<LsbThreshold, D::Error> {
    let written = u32::deserialize(from)?;
    let found = LsbThreshold::from_hundredths(written);
    found.ok_or_else(|| D::Error::custom("el umbral de LSB va de 25 a 300 centésimas"))
}

#[derive(Deserialize)]
#[serde(remote = "Scope", rename_all = "snake_case")]
enum ScopeName {
    Text,
    Alphabetic,
}

#[derive(Deserialize)]
#[serde(remote = "Thumbs", rename_all = "snake_case")]
enum ThumbsName {
    Include,
    Exclude,
}

#[derive(Deserialize)]
#[serde(remote = "ShiftHand", rename_all = "snake_case")]
enum ShiftName {
    Opposite,
    Left,
    Right,
}

impl Options {
    pub(crate) fn core(self, profile: &Profile) -> Core {
        Core {
            scope: self.scope,
            thumbs: self.thumbs,
            shift: self.shift,
            caps_lock: self.caps_lock,
            chosen: Default::default(),
            numpad: self.numpad,
            lsb: self.lsb,
            effort: profile.clone(),
        }
    }
}

/// En qué están las cifras.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Sin proyecto no hay cifras.
    #[default]
    NoProject,
    /// Hay proyecto y falta elegir el texto o abrir un teclado.
    NoText,
    /// Se calcula; las que haya son de antes.
    Computing,
    /// Son las del teclado, el texto y las opciones de ahora.
    Current,
    /// No se pueden calcular.
    Error,
}

/// Una cifra.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Figure {
    /// Para reconocerla: `sfb`, `LP`, `left`…
    pub id: &'static str,
    /// Su nombre.
    pub name: String,
    /// Qué cuenta, en una frase.
    pub sentence: String,
    /// El valor escrito.
    pub value: String,
    /// La diferencia con lo guardado, en puntos porcentuales y con signo;
    /// `None` si en un lado no está disponible.
    pub delta: Option<String>,
}

/// La carga de un dedo o una mano, con lo que hace falta para su barra.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Load {
    /// La cifra.
    #[serde(flatten)]
    pub figure: Figure,
    /// Su parte frente a la mayor de su grupo, de 0 a 1: el largo de la barra.
    pub ratio: f64,
    /// Su raíz, que es el paso de la escala de color.
    pub heat: f64,
}

/// Una parte de «Ver todas».
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SectionView {
    /// Cuál es: `metrics`, `coverage`…
    pub id: &'static str,
    /// El título.
    pub title: String,
    /// Frases antes de la tabla.
    pub notes: Vec<String>,
    /// La tabla.
    pub rows: Vec<Vec<String>>,
    /// La primera fila es la cabecera.
    pub headed: bool,
    /// Qué significa cada medida: nombre y frase.
    pub explained: Vec<(String, String)>,
}

/// Las cifras y en qué estado están.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Results {
    /// El estado.
    pub state: State,
    /// Por qué no hay cifras, en el estado de error.
    pub message: Option<String>,
    /// El texto de las cifras que se dan.
    pub label: Option<String>,
    /// Cobertura, SFB, SKB, SFS, alternancia, redirects, LSB, tijeras de dos
    /// filas y recorrido.
    pub main: Vec<Figure>,
    /// Los diez dedos.
    pub fingers: Vec<Load>,
    /// Las dos manos, con o sin pulgares según la opción.
    pub hands: Vec<Load>,
    /// Todo lo demás, si se ha pedido con `show_all`.
    pub sections: Vec<SectionView>,
    /// Las secciones son las de ahora; si no, son de antes o no las hay.
    pub sections_current: bool,
    /// Qué dedos pulsan sin reposo, si alguno (Q168).
    pub warning: Option<String>,
}

/// Lo calculado de un teclado.
#[derive(Debug)]
pub(crate) struct Figures {
    pub label: String,
    pub main: Vec<Figure>,
    pub fingers: Vec<Load>,
    pub hands: Vec<Load>,
    pub warning: Option<String>,
}

/// Las frases que `presentation` da con estas cifras en «Ver todas».
const COVERAGE: &str =
    "De las apariciones de grafemas del ámbito, las que el teclado puede escribir.";
const LOAD: &str = "Su parte de las pulsaciones; sin pulgares, de las que no son de un pulgar.";

/// Por qué no se analiza, sin órdenes de consola.
pub(crate) fn refused(error: &AnalysisError) -> String {
    match error {
        AnalysisError::NoCapsKey => {
            "para usar Bloq Mayús hace falta una tecla con la función Caps y un dedo".to_owned()
        }
        AnalysisError::NoFingers => {
            "no se puede escribir nada: faltan dedos en las teclas".to_owned()
        }
        other => other.to_string(),
    }
}

/// Parte menos parte, en puntos porcentuales y sobre las fracciones exactas.
fn delta(now: Option<Fraction>, saved: Option<Fraction>) -> Option<String> {
    let (now, saved) = (now?, saved?);
    if now.whole.is_zero() || saved.whole.is_zero() {
        return None;
    }
    // En medios, las dos partes de cada cociente siguen siendo enteras.
    let terms = [now.part, now.whole, saved.part, saved.whole].map(Amount::doubled);
    let exact = match terms {
        [Some(a), Some(b), Some(c), Some(d)] => {
            let found = a.checked_mul(d).zip(c.checked_mul(b)).zip(b.checked_mul(d));
            found.map(|((one, other), whole)| {
                (one.cmp(&other), Value::Exact(one.abs_diff(other), whole))
            })
        }
        _ => None,
    };
    let (sign, value) = match exact {
        Some(found) => found,
        None => {
            let points = now.ratio()? - saved.ratio()?;
            // Lo que no llega al error de un `f64` es cero.
            let points = if points.abs() < 1e-12 { 0.0 } else { points };
            (points.total_cmp(&0.0), Value::Float(points.abs()))
        }
    };
    Some(points_written(sign, value))
}

/// El recorrido por carácter, escrito; `None` si no está disponible o no hay
/// entre qué dividirlo.
fn travelled(found: &Analysis) -> Option<f64> {
    found.travel()?.total.mean()
}

/// Lo que cambia el recorrido por carácter, en `u` y con signo.
fn length_delta(now: Option<f64>, saved: Option<f64>) -> Option<String> {
    let points = now? - saved?;
    // Lo que no llega al error de un `f64` es cero.
    let points = if points.abs() < 1e-12 { 0.0 } else { points };
    let (sign, written) = signed(points.total_cmp(&0.0), Value::Float(points.abs() / 100.0));
    Some(match written.strip_prefix('<') {
        Some(least) => format!("menos de {sign}{least} u"),
        None => format!("{sign}{written} u"),
    })
}

/// El esfuerzo por carácter; `None` si no está disponible o no hay entre qué
/// dividirlo.
fn exerted(found: &Analysis) -> Option<f64> {
    found.effort()?.total?.mean()
}

/// Lo que cambia el esfuerzo por carácter, con signo y sin unidad.
fn effort_delta(now: Option<f64>, saved: Option<f64>) -> Option<String> {
    let points = now? - saved?;
    // Lo que no llega al error de un `f64` es cero.
    let points = if points.abs() < 1e-12 { 0.0 } else { points };
    let (sign, written) = signed(points.total_cmp(&0.0), Value::Float(points.abs() / 100.0));
    Some(match written.strip_prefix('<') {
        Some(least) => format!("menos de {sign}{least}"),
        None => format!("{sign}{written}"),
    })
}

/// El signo y la cifra sin él.
fn signed(sign: Ordering, value: Value) -> (&'static str, String) {
    let sign = match sign {
        Ordering::Greater => "+",
        Ordering::Less => "−",
        Ordering::Equal => "",
    };
    (sign, WRITER.format.percent(value))
}

fn points_written(sign: Ordering, value: Value) -> String {
    let (sign, written) = signed(sign, value);
    // «menos de +0,01», no «+<0,01».
    match written.strip_prefix('<') {
        Some(least) => format!("menos de {sign}{least} pp"),
        None => format!("{sign}{written} pp"),
    }
}

fn loads(mut found: Vec<(Figure, Option<Fraction>)>) -> Vec<Load> {
    let share = |fraction: &Option<Fraction>| fraction.and_then(Fraction::ratio).unwrap_or(0.0);
    let most = found.iter().map(|(_, f)| share(f)).fold(0.0, f64::max);
    found
        .drain(..)
        .map(|(figure, fraction)| {
            let ratio = if most > 0.0 {
                share(&fraction) / most
            } else {
                0.0
            };
            Load {
                figure,
                ratio,
                heat: ratio.sqrt(),
            }
        })
        .collect()
}

/// Escribe las cifras de `found` frente a las de `saved`, que es `None` si lo
/// guardado no se puede analizar.
pub(crate) fn figures(
    label: &str,
    options: Options,
    profile: &Profile,
    found: &Analysis,
    saved: Option<&Analysis>,
) -> Figures {
    let figure = |id, name: String, sentence: &str, of: &dyn Fn(&Analysis) -> Option<Fraction>| {
        let now = of(found);
        let figure = Figure {
            id,
            name,
            sentence: sentence.to_owned(),
            value: WRITER.percent(now),
            delta: delta(now, saved.and_then(of)),
        };
        (figure, now)
    };
    let coverage = figure("coverage", "Cobertura".to_owned(), COVERAGE, &|found| {
        found.coverage()
    });
    let mut main = vec![coverage.0];
    for (id, metric) in [
        ("sfb", Metric::Sfb),
        ("skb", Metric::Skb),
        ("sfs_same", Metric::SfsSame(1)),
        ("sfs_other", Metric::SfsOther(1)),
        ("alternation", Metric::Alternation),
        ("redirect", Metric::Redirect),
        ("lsb", Metric::Lsb),
        ("scissors_two", Metric::ScissorsTwo),
    ] {
        let (name, mut sentence) = named(WRITER, metric);
        if metric == Metric::Lsb {
            sentence = lsb_sentence(WRITER, options.lsb);
        }
        main.push(figure(id, name, &sentence, &|found| found.metric(metric)).0);
    }
    let now = travelled(found);
    main.push(Figure {
        id: "travel",
        name: "Recorrido".to_owned(),
        sentence: travel_sentence(WRITER).to_owned(),
        value: match found.travel() {
            Some(travel) if now.is_some() => {
                format!("{} u/car.", WRITER.length(Some(travel.total)))
            }
            travel => WRITER.length(travel.map(|travel| travel.total)),
        },
        delta: length_delta(now, saved.and_then(travelled)),
    });
    let now = exerted(found);
    let cost = found.effort().and_then(|effort| effort.total);
    main.push(Figure {
        id: "effort",
        name: "Esfuerzo".to_owned(),
        sentence: effort_help(WRITER, profile),
        value: match now {
            Some(_) => format!("{} /car.", WRITER.cost(cost)),
            None => WRITER.cost(cost),
        },
        delta: effort_delta(now, saved.and_then(exerted)),
    });
    let fingers = Finger::ALL.map(|finger| {
        let name = finger_name(WRITER, finger);
        figure(finger.code(), name, LOAD, &|found| found.finger(finger))
    });
    // Las manos que corresponden a la política de pulgares (D-108).
    let hands = [
        ("left", "Mano izquierda", Hand::Left),
        ("right", "Mano derecha", Hand::Right),
    ]
    .map(|(id, name, hand)| {
        figure(id, name.to_owned(), LOAD, &|found| match options.thumbs {
            Thumbs::Include => found.hand(hand),
            Thumbs::Exclude => found.non_thumb_hand(hand),
        })
    });
    Figures {
        label: label.to_owned(),
        main,
        fingers: loads(fingers.into()),
        hands: loads(hands.into()),
        warning: unrested(WRITER, found.unrested()),
    }
}

/// El orden de «Ver todas» (Q183), de lo que más se mira a los datos. La consola
/// y el informe tienen el suyo.
const ORDER: [&str; 16] = [
    "metrics",
    "loads",
    "travel",
    "effort",
    "effort_pairs",
    "effort_profiles",
    "target",
    "rows",
    "pairs",
    "by_thumb",
    "shifts",
    "capitals",
    "coverage",
    "missing",
    "warnings",
    "subject",
];

/// Todas las secciones de un análisis; `None` si `proceed` dice que se dejen.
pub(crate) fn full_view(
    board: &Keyboard,
    file: &str,
    label: &str,
    text: &Loaded,
    core: &Core,
    found: &Analysis,
    proceed: &dyn Fn() -> bool,
) -> Result<Option<Vec<SectionView>>, AnalysisError> {
    let analyzed = Analyzed {
        board,
        file,
        label,
        text: text.text(),
        options: core,
    };
    let Some(mut all) = sections_while(WRITER, &analyzed, found, proceed)? else {
        return Ok(None);
    };
    all.sort_by_key(|section| ORDER.iter().position(|id| *id == section.id));
    let idle = idle_labels(board, LANG);
    Ok(Some(
        all.into_iter()
            .map(|section| SectionView {
                id: section.id,
                title: section.title,
                notes: section
                    .notes
                    .into_iter()
                    .map(|note| match Some(&note) == idle.as_ref() {
                        true => idle_words(&board.idle_function_labels()),
                        false => note,
                    })
                    .collect(),
                rows: section.rows,
                headed: section.headed,
                explained: section.explained,
            })
            .collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una millonésima son 0,0001 pp: no llega a la última cifra que se escribe.
    #[test]
    fn a_tiny_difference_is_said_as_less_than() {
        let millionths = |part| Value::Exact(part, 1_000_000);
        let said = |sign, part| points_written(sign, millionths(part));
        assert_eq!(said(Ordering::Greater, 1), "menos de +0,01 pp");
        assert_eq!(said(Ordering::Less, 1), "menos de −0,01 pp");
        assert_eq!(said(Ordering::Greater, 100), "+0,01 pp");
        assert_eq!(said(Ordering::Equal, 0), "0 pp");
    }
}
