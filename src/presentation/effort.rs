//! Cómo se nombran los perfiles de esfuerzo y sus partes, y lo que se da de un
//! análisis (U14-B). Lo comparten la consola y la ventana.

use super::foreign::visible;
use super::names::finger_name;
use super::number::Value;
use super::{profile_read_error, Section, Writer};
use crate::effort::{Damage, Factory, Formula, Profile, SetError, StoreError};
use crate::evaluation::{Analysis, Cost, PairKind};
use crate::keyboard::{Finger, Keyboard};

/// Cómo se llama un perfil: los de fábrica, en el idioma elegido.
pub fn profile_name(writer: Writer, profile: &Profile) -> String {
    match profile.is_factory() {
        true => factory_name(writer, profile.base).to_owned(),
        false => visible(&profile.name),
    }
}

/// El nombre de un perfil de fábrica.
pub fn factory_name(writer: Writer, factory: Factory) -> &'static str {
    let [es, en] = factory.names();
    writer.pick(es, en)
}

/// De dónde sale cada perfil de fábrica.
pub fn factory_origin(writer: Writer, factory: Factory) -> &'static str {
    let [es, en] = match factory {
        Factory::Balanced => [
            "Factores y tabla del modelo de Colemak-DH, a juicio de su autor; el LSB y el \
             pulgar, de ZKA.",
            "Factors and table from the Colemak-DH model, at its author's judgement; LSB and \
             the thumb are ZKA's.",
        ],
        Factory::Light => [
            "De ZKA; sigue el orden de velocidad medido (índice y medio, más rápidos que \
             anular y meñique).",
            "ZKA's own; it follows the measured order of speed (index and middle, faster \
             than ring and pinky).",
        ],
        Factory::Strength => [
            "Inverso del reparto de la fuerza de agarre medida (Li, 2002), que probablemente \
             exagera el meñique.",
            "Inverse of the measured share of grip strength (Li, 2002), which probably \
             overstates the pinky.",
        ],
        Factory::Distance => [
            "Sin juicio sobre dedos ni parejas.",
            "No judgement about fingers or pairs.",
        ],
    };
    writer.pick(es, en)
}

/// El nombre de una fórmula.
pub fn formula_name(writer: Writer, formula: Formula) -> &'static str {
    match formula {
        Formula::Sum => writer.pick("suma", "sum"),
        Formula::Straight => writer.pick("línea recta", "straight line"),
        Formula::Log => writer.pick("logarítmica", "logarithmic"),
    }
}

/// El nombre de una clase de pareja.
pub fn pair_kind_name(writer: Writer, kind: PairKind) -> &'static str {
    match kind {
        PairKind::SameFinger => writer.pick("mismo dedo", "same finger"),
        PairKind::PinkyRing => writer.pick("meñique y anular", "pinky and ring"),
        PairKind::RingMiddle => writer.pick("anular y medio", "ring and middle"),
        PairKind::MiddleIndex => writer.pick("medio e índice", "middle and index"),
        PairKind::Lsb => "LSB",
    }
}

/// Que es un modelo, en una frase.
pub fn effort_sentence(writer: Writer) -> &'static str {
    writer.pick(
        "Es un modelo con pesos elegidos, no una medida: solo se comparan cifras del mismo \
         perfil.",
        "It is a model with chosen weights, not a measurement: only figures of the same \
         profile can be compared.",
    )
}

/// Qué es la cifra del esfuerzo, con su perfil: la ayuda de la lista corta.
pub fn effort_help(writer: Writer, profile: &Profile) -> String {
    let name = profile_name(writer, profile);
    let what = writer.pick(
        format!(
            "Esfuerzo por carácter con el perfil «{name}»: el peso del dedo, que crece \
             con lo que la tecla se aparta de su reposo, y los castigos de dos teclas distintas seguidas; \
             los pulgares no cuentan como contiguos."
        ),
        format!(
            "Effort per character with the profile \"{name}\": the weight of the finger, \
             which grows with how far the key is from its rest, and the penalties of two different keys \
             in a row; thumbs do not count as adjacent."
        ),
    );
    format!("{what} {}", effort_sentence(writer))
}

/// Por qué no vale un valor de un perfil.
pub fn set_error(writer: Writer, error: SetError) -> String {
    let fixed = |es: &str, en: &str| writer.pick(es, en).to_owned();
    match error {
        SetError::Key => fixed(
            "no hay ningún valor con esa clave",
            "there is no such value",
        ),
        SetError::Count => fixed(
            "va un valor; en el objetivo, diez o none",
            "one value is expected; for the target, ten or none",
        ),
        SetError::Formula => fixed(
            "la fórmula es sum, straight o log",
            "the formula is sum, straight or log",
        ),
        SetError::Weight => fixed(
            "va de 0 a 10, con dos decimales como mucho",
            "it goes from 0 to 10, with two decimals at most",
        ),
        SetError::Percent => fixed(
            "va de 0 a 100, con dos decimales como mucho",
            "it goes from 0 to 100, with two decimals at most",
        ),
        SetError::Sum(sum) => {
            let sum = writer.format.percent(Value::Exact(sum.into(), 10_000));
            writer.pick(
                format!("los diez objetivos suman {sum}, no 100"),
                format!("the ten targets add up to {sum}, not 100"),
            )
        }
    }
}

/// Por qué no se usa un archivo de perfil.
pub fn damage_sentence(writer: Writer, why: &Damage) -> String {
    match why {
        Damage::NotFile => writer
            .pick("no es un archivo", "it is not a file")
            .to_owned(),
        Damage::Unreadable(cause) => cause.clone(),
        Damage::Format(error) => profile_read_error(error, writer.lang),
        Damage::Repeated(name) => {
            let what = writer.pick("su nombre ya lo lleva otro", "its name is already taken");
            format!("{what}: {}", visible(name))
        }
    }
}

/// Por qué no se hace algo con los perfiles.
pub fn store_error(writer: Writer, error: &StoreError) -> String {
    match error {
        StoreError::Name => writer
            .pick(
                "el nombre tiene de 1 a 60 caracteres, sin controles ni blancos en los extremos",
                "a name has 1 to 60 characters, without controls or blanks at the ends",
            )
            .to_owned(),
        StoreError::Taken(name) => {
            let what = writer.pick(
                "ya hay un perfil que se llama así",
                "there is already a profile with that name",
            );
            format!("{what}: {}", visible(name))
        }
        StoreError::Missing(name) => {
            let what = writer.pick("no hay ningún perfil", "there is no profile");
            format!("{what}: {}", visible(name))
        }
        StoreError::Factory(factory) => {
            let name = factory_name(writer, *factory);
            writer.pick(
                format!("{name} es de fábrica y no se modifica"),
                format!("{name} is a factory profile and cannot be changed"),
            )
        }
        StoreError::Exists(path) => {
            let what = writer.pick(
                "ya hay un archivo, que no se pisa",
                "there is already a file, which is not overwritten",
            );
            format!("{what}: {}", path.display())
        }
        StoreError::Failed(path, cause) => {
            let what = writer.pick("no se pudo escribir", "could not write");
            format!("{what} {}: {cause}", path.display())
        }
    }
}

impl Writer {
    /// El esfuerzo por cada grafema escrito.
    pub fn cost(self, found: Option<Cost>) -> String {
        let Some(found) = found else {
            return self.unavailable();
        };
        match found.mean() {
            // `percent` multiplica por cien.
            Some(mean) => self.format.percent(Value::Float(mean / 100.0)),
            None => self.pick("indefinido", "undefined").to_owned(),
        }
    }

    /// Unos puntos porcentuales con su signo.
    pub fn points(self, points: f64) -> String {
        let written = self.format.percent(Value::Float(points.abs() / 100.0));
        let sign = match points {
            _ if written == "0" => "",
            points if points > 0.0 => "+",
            _ => "−",
        };
        // «menos de +0,01», no «+<0,01».
        match written.strip_prefix('<') {
            Some(least) => {
                let less = self.pick("menos de", "less than");
                format!("{less} {sign}{least} pp")
            }
            None => format!("{sign}{written} pp"),
        }
    }
}

/// Las partes del esfuerzo: la suya, sus parejas, los demás perfiles y, si el
/// perfil lo lleva, la carga objetivo.
pub(super) fn sections(
    writer: Writer,
    board: &Keyboard,
    profile: &Profile,
    found: &Analysis,
    key_name: impl Fn(&str) -> String,
) -> Vec<Section> {
    let mut sections = vec![
        summary(writer, profile, found),
        heaviest(writer, found, key_name),
        by_profile(writer, board, profile, found),
    ];
    sections.extend(profile.target.map(|target| loads(writer, target, found)));
    sections
}

fn summary(writer: Writer, profile: &Profile, found: &Analysis) -> Section {
    let title = writer.pick("Esfuerzo", "Effort");
    let mut section = Section::new("effort", title);
    let name = profile_name(writer, profile);
    let formula = formula_name(writer, profile.formula);
    section.notes.push(writer.pick(
        format!("Perfil: {name}. Fórmula: {formula}."),
        format!("Profile: {name}. Formula: {formula}."),
    ));
    section.notes.push(effort_sentence(writer).to_owned());
    section.row([
        writer.pick("Medida", "Measure"),
        writer.pick("Por carácter", "Per character"),
    ]);
    let effort = found.effort();
    let mut row = |name: &str, cost: Option<Cost>| {
        section.row([name, &writer.cost(cost)]);
    };
    row("Total", effort.and_then(|effort| effort.total));
    row(
        writer.pick("Teclas", "Keys"),
        effort.map(|effort| effort.keys),
    );
    let pairs = writer.pick("Parejas", "Pairs");
    row(pairs, effort.and_then(|effort| effort.pairs));
    for (at, kind) in PairKind::ALL.into_iter().enumerate() {
        let name = format!("{pairs}: {}", pair_kind_name(writer, kind));
        row(&name, effort.and_then(|effort| Some(effort.kinds?[at])));
    }
    for finger in Finger::ALL {
        let cost = effort.map(|effort| effort.fingers[finger as usize]);
        row(&finger_name(writer, finger), cost);
    }
    section.explain(title, &effort_help(writer, profile));
    section
}

/// Las parejas de teclas con más castigo acumulado.
fn heaviest(writer: Writer, found: &Analysis, key_name: impl Fn(&str) -> String) -> Section {
    let title = writer.pick(
        "Parejas que más pesan en el esfuerzo",
        "Heaviest pairs by effort",
    );
    let mut section = Section::new("effort_pairs", title);
    match found.effort_heaviest() {
        None => section.notes.push(writer.unavailable()),
        Some(pairs) if pairs.is_empty() => section
            .notes
            .push(writer.pick("ninguna", "none").to_owned()),
        Some(pairs) => {
            section.row([
                writer.pick("Primera", "First"),
                writer.pick("Segunda", "Second"),
                writer.pick("Por carácter", "Per character"),
            ]);
            for pair in pairs {
                let [first, second] = pair.keys.map(&key_name);
                section.row([&first, &second, &writer.cost(Some(pair.cost))]);
            }
        }
    }
    section
}

/// El total con cada perfil de fábrica y con el elegido si es propio.
fn by_profile(writer: Writer, board: &Keyboard, profile: &Profile, found: &Analysis) -> Section {
    let title = writer.pick("Según el perfil", "By profile");
    let mut section = Section::new("effort_profiles", title);
    section.row([
        writer.pick("Perfil", "Profile"),
        writer.pick("Total por carácter", "Total per character"),
    ]);
    let mut listed: Vec<Profile> = Factory::ALL.into_iter().map(Profile::factory).collect();
    if !profile.is_factory() {
        listed.push(profile.clone());
    }
    for profile in listed {
        let total = found
            .effort_with(board, &profile)
            .and_then(|effort| effort.total);
        section.row([&profile_name(writer, &profile), &writer.cost(total)]);
    }
    section
}

/// La carga de cada dedo frente a la que se busca.
fn loads(writer: Writer, target: [u32; 10], found: &Analysis) -> Section {
    let title = writer.pick("Carga objetivo", "Target load");
    let mut section = Section::new("target", title);
    section.row([
        writer.pick("Dedo", "Finger"),
        writer.pick("Carga", "Load"),
        writer.pick("Objetivo", "Target"),
        writer.pick("Desviación", "Deviation"),
    ]);
    let deviation = found.target_deviation();
    let points = |found: Option<f64>| {
        found.map_or_else(|| writer.unavailable(), |points| writer.points(points))
    };
    let percent = |value| {
        let written = writer.format.percent(value);
        writer.pick(format!("{written} %"), format!("{written}%"))
    };
    for finger in Finger::ALL {
        let at = finger as usize;
        section.row([
            &finger_name(writer, finger),
            &writer.percent(found.finger(finger)),
            &percent(Value::Exact(target[at].into(), 10_000)),
            &points(deviation.map(|deviation| deviation.fingers[at])),
        ]);
    }
    // La total no tiene signo.
    let total = deviation.map_or_else(
        || writer.unavailable(),
        |deviation| writer.points(deviation.total).replacen('+', "", 1),
    );
    section.row(["Total", "", "", &total]);
    section.explain(
        title,
        writer.pick(
            "Desviación: la carga menos el objetivo, en puntos porcentuales; la total, la \
             mitad de la suma de sus valores absolutos. No entra en el esfuerzo.",
            "Deviation: load minus target, in percentage points; the total is half the sum \
             of their absolute values. It is not part of the effort.",
        ),
    );
    section
}
