//! Análisis de un teclado (U11): la ruta de cada grafema y las métricas de
//! METRICS §3. No conoce archivos ni consola. Su contrato está en
//! `docs/ENCARGO-U11.md`, partes B y C.

use std::collections::BTreeMap;
use std::fmt;

use crate::effort::Profile;
use crate::keyboard::{Finger, Hand, Key, Keyboard, Slot};
use crate::statistics::Family;

mod amount;
mod caps;
mod effort;
mod frequencies;
mod measure;
mod reach;
mod routes;
mod text;
mod thumbs;
mod windows;

pub use amount::{Amount, Fraction};
pub use effort::{key_effort, key_parts, Cost, Deviation, Effort, EffortPair, KeyParts, PairKind};
pub use frequencies::Frequencies;
use measure::{measure, Far, Tables};
use reach::Reached;
pub use reach::{Length, LsbThreshold, Rows, Travel};
use routes::{Route, Router, Spot};
pub use text::{Capitals, Starts};
pub use thumbs::{ByThumb, Split};
pub use windows::Metric;
use windows::Windows;

/// Qué grafemas cuentan (METRICS §3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scope {
    /// Todo lo que se escribe.
    #[default]
    Text,
    /// Solo los que empiezan por un carácter alfabético; los demás
    /// interrumpen.
    Alphabetic,
}

impl Scope {
    fn takes(self, grapheme: &str) -> bool {
        self == Self::Text || grapheme.starts_with(char::is_alphabetic)
    }
}

/// Qué Shift se prefiere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShiftHand {
    /// El de la mano contraria a la de la tecla que se pulsa.
    #[default]
    Opposite,
    /// El de la izquierda.
    Left,
    /// El de la derecha.
    Right,
}

/// Qué se hace con los pulgares en el ritmo de las manos (METRICS §3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Thumbs {
    /// Cuentan como cualquier dedo.
    #[default]
    Include,
    /// Las ventanas con pulgar no cuentan en alternación, misma mano, ritmo,
    /// rolls ni redirects.
    Exclude,
}

/// Cómo se analiza.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Options {
    /// Qué grafemas cuentan.
    pub scope: Scope,
    /// Si los pulgares cuentan en el ritmo de las manos.
    pub thumbs: Thumbs,
    /// Qué Shift se prefiere. Si ninguno de esa mano sirve, se usa otro y se
    /// cuenta.
    pub shift: ShiftHand,
    /// Las rachas de mayúsculas se escriben con Bloq Mayús.
    pub caps_lock: bool,
    /// Por grafema, la tecla en que deben acabar sus rutas.
    pub chosen: BTreeMap<String, String>,
    /// Se usa el teclado numérico para las cifras. Lo demás que escribe se
    /// sigue escribiendo en el bloque principal si está en él. Si no se usa,
    /// ninguna de sus teclas cuenta (Q140).
    pub numpad: bool,
    /// La separación desde la que dos dedos contiguos hacen LSB.
    pub lsb: LsbThreshold,
    /// Los pesos del esfuerzo.
    pub effort: Profile,
}

/// Por qué no se puede analizar.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnalysisError {
    /// Se pide Bloq Mayús y no hay ninguna tecla `caps` con dedo.
    NoCapsKey,
    /// No se puede escribir nada porque faltan dedos en las teclas.
    NoFingers,
    /// Se elige una tecla que el teclado no tiene.
    UnknownKey(String),
    /// Se elige una tecla del numérico sin pedir que se use.
    NumpadKey(String),
    /// La tecla elegida para un grafema no lo escribe.
    KeyDoesNotType {
        /// La tecla.
        key: String,
        /// El grafema.
        grapheme: String,
    },
}

impl fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCapsKey => f.write_str("no hay ninguna tecla Caps con dedo"),
            Self::NoFingers => f.write_str("ninguna ruta es posible: faltan dedos en las teclas"),
            Self::UnknownKey(id) => write!(f, "no hay ninguna tecla {id}"),
            Self::NumpadKey(id) => {
                write!(f, "la tecla {id} es del teclado numérico, que no se usa")
            }
            Self::KeyDoesNotType { key, grapheme } => {
                write!(f, "la tecla {key} no escribe {grapheme:?}")
            }
        }
    }
}

impl std::error::Error for AnalysisError {}

/// Por qué no se puede escribir un grafema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreachable {
    /// Ninguna tecla lo lleva.
    NotOnKeyboard,
    /// Está, o se activa, en una tecla sin dedo.
    NoFinger,
    /// Está en una capa que ninguna tecla activa.
    IdleLayer,
    /// Pide Shift o AltGr y el teclado no tiene esa tecla.
    NoModifier,
    /// Las teclas que hay que pulsar a la vez son de un mismo dedo.
    FingerClash,
    /// La tecla elegida no da ninguna ruta y otra sí.
    ChosenKey,
}

/// Una pareja de pulsaciones seguidas y la parte de B que se lleva.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct HeavyPair<'a> {
    /// La primera tecla y la segunda.
    pub keys: [&'a str; 2],
    /// Sus veces sobre B.
    pub share: Fraction,
}

/// Lo que resulta de analizar un teclado con un texto.
#[derive(Debug, Clone)]
pub struct Analysis {
    /// El id de cada tecla.
    ids: Vec<String>,
    /// Las pulsaciones de cada dedo, en el orden de [`Finger::ALL`].
    loads: [Amount; 10],
    /// Están los grafemas sueltos: sin ellos no hay pulsaciones ni cobertura.
    counted: bool,
    /// Hay las familias que dan las ventanas de dos y de tres pulsaciones.
    two: bool,
    three: bool,
    /// Por separación de 2 o más; `None` si no se puede saber.
    far: BTreeMap<usize, Option<Far>>,
    routes: BTreeMap<String, Route>,
    required: Amount,
    /// Grafemas distintos requeridos y escritos.
    distinct: u64,
    produced: u64,
    missing: BTreeMap<String, Amount>,
    why: BTreeMap<String, Unreachable>,
    /// Todos los grafemas contados, entren o no en el ámbito.
    counted_graphemes: Amount,
    /// Por tecla.
    presses: Vec<Amount>,
    /// Lo mismo, repartido por la capa y el nivel en que cuenta.
    by_spot: BTreeMap<Spot, Vec<Amount>>,
    graphemes: Amount,
    activations: Amount,
    fallbacks: Amount,
    windows: Windows,
    reached: Reached,
    /// El dedo de cada tecla.
    fingers: Vec<Option<Finger>>,
    /// El umbral de LSB de las opciones.
    lsb: LsbThreshold,
    effort: Option<Effort>,
    /// El objetivo del perfil, en centésimas de punto.
    target: Option<[u32; 10]>,
    /// Falso en el escenario que se descarta por escribir menos.
    comparable: bool,
    by_thumb: Option<Box<ByThumb>>,
    capitals: Capitals,
    starts: Starts,
}

impl Analysis {
    /// Las mayúsculas del texto, escriba lo que escriba el teclado.
    pub fn capitals(&self) -> Capitals {
        self.capitals
    }

    /// Con qué empiezan las líneas.
    pub fn starts(&self) -> &Starts {
        &self.starts
    }

    /// Cada pulgar por su lado, si se pulsa alguna tecla de las que comparten
    /// (D-107, Q180). Las cifras de [`Analysis`] salen de los dos según
    /// [`ByThumb::split`].
    pub fn by_thumb(&self) -> Option<&ByThumb> {
        self.by_thumb.as_deref()
    }

    /// Hay grafemas sueltos y las pulsaciones se pueden mostrar.
    fn pressed(&self) -> bool {
        self.counted && self.comparable
    }

    /// Las teclas que se pulsan para escribir un grafema del texto, en orden.
    pub fn route(&self, grapheme: &str) -> Option<Vec<&str>> {
        let route = self.routes.get(grapheme)?;
        Some(route.keys.iter().map(|at| self.ids[*at].as_str()).collect())
    }

    /// A: las pulsaciones.
    pub fn activations(&self) -> Option<Amount> {
        self.pressed().then_some(self.activations)
    }

    /// G: los grafemas que se producen.
    pub fn graphemes(&self) -> Option<Amount> {
        self.counted.then_some(self.graphemes)
    }

    /// Las pulsaciones de Shift en que no sirvió la mano preferida.
    pub fn fallbacks(&self) -> Option<Amount> {
        self.pressed().then_some(self.fallbacks)
    }

    /// La versión de Unicode que decide qué es alfabético.
    pub fn unicode_version(&self) -> (u8, u8, u8) {
        char::UNICODE_VERSION
    }

    /// Los grafemas que pide el texto.
    pub fn required(&self) -> Option<Amount> {
        self.counted.then_some(self.required)
    }

    /// Lo que no se puede escribir, con sus veces.
    pub fn missing(&self) -> Option<&BTreeMap<String, Amount>> {
        self.counted.then_some(&self.missing)
    }

    /// Por qué no se puede escribir un grafema de [`Analysis::missing`].
    pub fn why_missing(&self, grapheme: &str) -> Option<Unreachable> {
        self.why.get(grapheme).copied()
    }

    /// Lo que no se escribe de un grafema, sobre todo lo contado.
    pub fn missing_share(&self, grapheme: &str) -> Option<Fraction> {
        let part = *self.missing()?.get(grapheme)?;
        Some(Fraction::new(part, self.counted_graphemes))
    }

    /// Los grafemas distintos que se escriben y los que se piden.
    pub fn unique(&self) -> Option<(u64, u64)> {
        let unique = (self.produced, self.distinct);
        self.counted.then_some(unique)
    }

    /// La parte de las pulsaciones que hace un dedo.
    pub fn finger(&self, finger: Finger) -> Option<Fraction> {
        self.load(|own| own == finger)
    }

    /// La parte de las pulsaciones que hace una mano, con su pulgar.
    pub fn hand(&self, hand: Hand) -> Option<Fraction> {
        self.load(|own| own.hand() == hand)
    }

    fn load(&self, wanted: impl Fn(Finger) -> bool) -> Option<Fraction> {
        let mut part = self.activations.zero();
        for (finger, presses) in Finger::ALL.into_iter().zip(self.loads) {
            if wanted(finger) {
                part.add(presses);
            }
        }
        self.pressed()
            .then(|| Fraction::new(part, self.activations))
    }

    /// La parte de las pulsaciones sin pulgares que hace una mano.
    pub fn non_thumb_hand(&self, hand: Hand) -> Option<Fraction> {
        let whole = self.load(|own| !own.is_thumb())?.part;
        let part = self.load(|own| !own.is_thumb() && own.hand() == hand)?;
        Some(Fraction::new(part.part, whole))
    }

    /// La parte de las pulsaciones que hacen los dos pulgares.
    pub fn thumbs(&self) -> Option<Fraction> {
        self.load(Finger::is_thumb)
    }

    /// Las pulsaciones de una tecla.
    pub fn key(&self, id: &str) -> Option<Amount> {
        let at = self.ids.iter().position(|own| own == id)?;
        self.pressed().then_some(self.presses[at])
    }

    /// La parte de las pulsaciones que hace una tecla.
    pub fn key_share(&self, id: &str) -> Option<Fraction> {
        Some(Fraction::new(self.key(id)?, self.activations))
    }

    /// Las pulsaciones de una tecla que cuentan en una capa y un nivel: la
    /// suma por todos es [`Analysis::key`].
    pub fn key_in(&self, id: &str, slot: Slot) -> Option<Amount> {
        let at = self.ids.iter().position(|own| own == id)?;
        let spot = (slot.layer.map(str::to_owned), slot.level);
        let there = self.by_spot.get(&spot);
        self.pressed()
            .then(|| there.map_or(self.activations.zero(), |keys| keys[at]))
    }

    /// La parte que hacen de todas las pulsaciones.
    pub fn key_share_in(&self, id: &str, slot: Slot) -> Option<Fraction> {
        Some(Fraction::new(self.key_in(id, slot)?, self.activations))
    }

    /// Todas las pulsaciones sobre sí mismas: la fila del total.
    pub fn total_load(&self) -> Option<Fraction> {
        let all = self.activations()?;
        Some(Fraction::new(all, all))
    }

    /// Los grafemas que se escriben de los que pide el texto.
    pub fn coverage(&self) -> Option<Fraction> {
        Some(Fraction::new(self.graphemes()?, self.required))
    }

    /// Lo mismo contando cada grafema una vez.
    pub fn unique_coverage(&self) -> Option<Fraction> {
        let (produced, distinct) = self.unique()?;
        let amount = |count: u64| Amount::Count(count.into());
        Some(Fraction::new(amount(produced), amount(distinct)))
    }

    /// Los grafemas que se escriben de todo lo contado, también lo de fuera
    /// del ámbito.
    pub fn total_coverage(&self) -> Option<Fraction> {
        Some(Fraction::new(self.graphemes()?, self.counted_graphemes))
    }

    /// Los sucesos de una métrica por cada mil grafemas escritos.
    pub fn per_thousand(&self, metric: Metric) -> Option<Fraction> {
        let events = self.metric(metric)?.part;
        Some(Fraction::new(events.times(1000), self.graphemes()?))
    }

    /// El esfuerzo con los pesos de [`Options::effort`]; `None` si no está
    /// disponible.
    pub fn effort(&self) -> Option<&Effort> {
        self.effort.as_ref()
    }

    /// El mismo con otros pesos. `keyboard` es el que se analizó.
    pub fn effort_with(&self, keyboard: &Keyboard, profile: &Profile) -> Option<Effort> {
        thumbs::weighed(keyboard, self, profile)
    }

    /// Lo que se aparta la carga de cada dedo del objetivo del perfil; `None`
    /// sin objetivo o sin carga.
    pub fn target_deviation(&self) -> Option<Deviation> {
        let target = self.target?;
        let mut fingers = [0.0; 10];
        for ((own, target), finger) in fingers.iter_mut().zip(target).zip(Finger::ALL) {
            let load = self.finger(finger)?.ratio()?;
            // Primero en centésimas de punto, que el objetivo da exactas.
            *own = (load * 10_000.0 - f64::from(target)) / 100.0;
        }
        let total = fingers.iter().map(|own: &f64| own.abs()).sum::<f64>() / 2.0;
        Some(Deviation { fingers, total })
    }

    /// Las diez parejas ordenadas de teclas con más castigo de esfuerzo; `None`
    /// sin las parejas del texto o sin [`Analysis::effort`].
    pub fn effort_heaviest(&self) -> Option<Vec<EffortPair<'_>>> {
        let effort = self
            .effort
            .as_ref()
            .filter(|effort| effort.pairs.is_some())?;
        let pairs = effort.heaviest().into_iter();
        let named = pairs.map(|(keys, cost)| EffortPair {
            keys: keys.map(|at| self.ids[at].as_str()),
            cost,
        });
        Some(named.collect())
    }

    /// Los dedos que pulsan algo y no tienen reposo: con alguno no hay
    /// recorrido, alcance, LSB, tijeras ni filas (Q168).
    pub fn unrested(&self) -> &[Finger] {
        match self.pressed() {
            true => &self.reached.unrested,
            false => &[],
        }
    }

    /// Lo que se mide desde los reposos.
    fn reached(&self) -> Option<&Reached> {
        let reached = self.pressed().then_some(&self.reached)?;
        reached.unrested.is_empty().then_some(reached)
    }

    /// El recorrido; `None` si no está disponible.
    pub fn travel(&self) -> Option<Travel> {
        // Sin las parejas faltaría lo que va de una tecla a otra.
        let reached = self.reached().filter(|_| self.two)?;
        Some(reached.travel)
    }

    /// El alcance: las `u` de cada tecla a su reposo, sobre las pulsaciones.
    pub fn reach(&self) -> Option<Length> {
        Some(self.reached()?.reach)
    }

    /// Las filas; `None` si no están disponibles.
    pub fn rows(&self) -> Option<Rows> {
        Some(self.reached()?.rows)
    }

    /// Las diez parejas ordenadas de teclas con más sucesos de LSB o de
    /// tijeras de dos filas, las más pesadas primero; `None` de otra métrica
    /// o si no está disponible.
    pub fn heaviest(&self, metric: Metric) -> Option<Vec<HeavyPair<'_>>> {
        let whole = self.metric(metric)?.whole;
        let found = reach::heaviest(self.reached.weighted.get(&metric)?).into_iter();
        let pairs = found.map(|(keys, times)| HeavyPair {
            keys: keys.map(|at| self.ids[at].as_str()),
            share: Fraction::new(times, whole),
        });
        Some(pairs.collect())
    }

    /// KPG: A/G.
    pub fn keys_per_grapheme(&self) -> Option<Fraction> {
        let found = Fraction::new(self.activations, self.graphemes);
        self.pressed().then_some(found)
    }

    /// Las métricas que hay que enseñar, en orden: la distancia 1 de SFS va
    /// aunque no esté disponible.
    pub fn metrics(&self) -> Vec<Metric> {
        let mut distances = self.skip_distances();
        if !distances.contains(&1) {
            distances.insert(0, 1);
        }
        Metric::listed(distances)
    }

    /// Los sucesos de una métrica y las ventanas en que se buscan; `None` si
    /// no está disponible.
    pub fn metric(&self, metric: Metric) -> Option<Fraction> {
        if !self.comparable {
            return None;
        }
        match metric {
            _ if metric.of_pairs() && self.reached().is_none() => None,
            Metric::SfsSame(d @ 2..) => self.farther(d, |far| far.same),
            Metric::SfsOther(d @ 2..) => self.farther(d, |far| far.other),
            _ => {
                let known = if metric.of_three() {
                    self.three
                } else {
                    self.two
                };
                known.then(|| self.windows.fraction(metric)).flatten()
            }
        }
    }

    fn farther(&self, distance: usize, which: fn(&Far) -> Amount) -> Option<Fraction> {
        let found = self.far.get(&distance)?.as_ref()?;
        Some(Fraction::new(which(found), found.windows))
    }

    /// Las separaciones de las que se habla en SFS: la 1 si hay sus familias y
    /// cada una mayor que traiga el texto.
    pub fn skip_distances(&self) -> Vec<usize> {
        let one = self.three.then_some(1);
        one.into_iter().chain(self.far.keys().copied()).collect()
    }
}

/// Analiza un teclado con las frecuencias de un texto.
pub fn analyze(
    keyboard: &Keyboard,
    frequencies: &Frequencies,
    options: &Options,
) -> Result<Analysis, AnalysisError> {
    let mut chosen = options.chosen.values();
    if let Some(id) = chosen.find(|id| keyboard.position(id).is_none()) {
        return Err(AnalysisError::UnknownKey(id.clone()));
    }
    let tables = Tables {
        one: frequencies.table(Family::Unigrams),
        two: frequencies.table(Family::Bigrams),
        three: frequencies.table(Family::Trigrams),
        far: frequencies.far_skips().collect(),
        zero: frequencies.zero(),
        graphemes: frequencies.graphemes(),
    };
    let unused = |id: &&String| {
        let at = keyboard.position(id);
        at.is_some_and(|at| !options.numpad && keyboard.keys()[at].is_numpad())
    };
    if let Some(id) = options.chosen.values().find(unused) {
        return Err(AnalysisError::NumpadKey(id.clone()));
    }
    let router = Router::new(keyboard, options);
    let idle = |(grapheme, id): &(&String, &String)| {
        let key = keyboard.position(id);
        !key.is_some_and(|key| router.written_by(grapheme, key))
    };
    if let Some((grapheme, key)) = options.chosen.iter().find(idle) {
        return Err(AnalysisError::KeyDoesNotType {
            key: key.clone(),
            grapheme: grapheme.clone(),
        });
    }
    if options.caps_lock && router.caps().is_none() {
        return Err(AnalysisError::NoCapsKey);
    }
    // Sin usar el numérico, sus teclas no existen: tampoco las que no tienen dedo.
    let unfingered = |key: &Key| {
        (options.numpad || !key.is_numpad())
            && keyboard.finger(&key.id).is_none()
            && !keyboard.slots(&key.id).is_empty()
    };
    let shared = thumbs::shared(keyboard, &router);
    let types_something = match shared.is_empty() {
        true => router.types_something(),
        false => thumbs::types_something(keyboard, options, &shared),
    };
    if !types_something && keyboard.keys().iter().any(unfingered) {
        return Err(AnalysisError::NoFingers);
    }
    let mut found = match shared.is_empty() {
        true => measure(keyboard, &router, &tables, options),
        false => thumbs::measured(keyboard, router, &tables, options, &shared),
    };
    found.target = options.effort.target;
    thumbs::exert(keyboard, &mut found, &options.effort);
    Ok(found)
}
