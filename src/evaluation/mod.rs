//! Análisis de un teclado (U11): la ruta de cada grafema y las métricas de
//! METRICS §3. No conoce archivos ni consola. Su contrato está en
//! `docs/ENCARGO-U11.md`, partes B y C.

use std::collections::{BTreeMap, HashMap};
use std::num::NonZeroUsize;

use crate::keyboard::{Finger, Hand, Keyboard};
use crate::statistics::{Counts, Family};

mod amount;
mod routes;
mod windows;

pub use amount::{Amount, Fraction};
use routes::{hand_of, Route, Router};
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

/// La mayor separación de skipgrams que se busca: `Counts` no dice cuáles trae.
const FARTHEST_SKIP: usize = 1000;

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
    /// Por grafema, la tecla en que deben acabar sus rutas.
    pub chosen: BTreeMap<String, String>,
}

/// Las frecuencias de un texto. No las copia.
#[derive(Debug, Clone, Copy)]
pub struct Frequencies<'a> {
    counts: &'a Counts,
}

impl<'a> Frequencies<'a> {
    /// Las de unos conteos enteros exactos.
    pub fn from_counts(counts: &'a Counts) -> Self {
        Self { counts }
    }
}

/// Por qué no se puede analizar.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnalysisError {}

/// Lo que resulta de analizar un teclado con un texto.
#[derive(Debug, Clone)]
pub struct Analysis {
    /// El id de cada tecla.
    ids: Vec<String>,
    fingers: Vec<Option<Finger>>,
    /// Están los grafemas sueltos: sin ellos no hay pulsaciones ni cobertura.
    counted: bool,
    /// Hay las familias que dan las ventanas de dos y de tres pulsaciones.
    two: bool,
    three: bool,
    /// Por separación de 2 o más: los sucesos con la misma tecla y con otra, y
    /// las ventanas; `None` si no se pueden saber.
    far: BTreeMap<usize, Option<[Amount; 3]>>,
    routes: BTreeMap<String, Route>,
    required: Amount,
    /// Grafemas distintos requeridos.
    distinct: u64,
    missing: BTreeMap<String, Amount>,
    /// Por tecla.
    presses: Vec<Amount>,
    graphemes: Amount,
    activations: Amount,
    fallbacks: Amount,
    windows: Windows,
}

impl Analysis {
    /// Las teclas que se pulsan para escribir un grafema del texto, en orden.
    pub fn route(&self, grapheme: &str) -> Option<Vec<&str>> {
        let route = self.routes.get(grapheme)?;
        Some(route.keys.iter().map(|at| self.ids[*at].as_str()).collect())
    }

    /// A: las pulsaciones.
    pub fn activations(&self) -> Option<Amount> {
        self.counted.then_some(self.activations)
    }

    /// G: los grafemas que se producen.
    pub fn graphemes(&self) -> Option<Amount> {
        self.counted.then_some(self.graphemes)
    }

    /// Las pulsaciones de Shift en que no sirvió la mano preferida.
    pub fn fallbacks(&self) -> Option<Amount> {
        self.counted.then_some(self.fallbacks)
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

    /// Los grafemas distintos que se escriben y los que se piden.
    pub fn unique(&self) -> Option<(u64, u64)> {
        let unique = (self.routes.len() as u64, self.distinct);
        self.counted.then_some(unique)
    }

    /// La parte de las pulsaciones que hace un dedo.
    pub fn finger(&self, finger: Finger) -> Option<Fraction> {
        self.load(|own| own == finger)
    }

    /// La parte de las pulsaciones que hace una mano, con su pulgar.
    pub fn hand(&self, hand: Hand) -> Option<Fraction> {
        self.load(|own| hand_of(own) == hand)
    }

    fn load(&self, wanted: impl Fn(Finger) -> bool) -> Option<Fraction> {
        let mut part = self.activations.zero();
        for (presses, finger) in self.presses.iter().zip(&self.fingers) {
            if finger.is_some_and(&wanted) {
                part.add(*presses);
            }
        }
        self.counted
            .then(|| Fraction::new(part, self.activations))
    }

    /// La parte de las pulsaciones sin pulgares que hace una mano.
    pub fn non_thumb_hand(&self, hand: Hand) -> Option<Fraction> {
        let whole = self.load(|own| !own.is_thumb())?.part;
        let part = self.load(|own| !own.is_thumb() && hand_of(own) == hand)?;
        Some(Fraction::new(part.part, whole))
    }

    /// La parte de las pulsaciones que hacen los dos pulgares.
    pub fn thumbs(&self) -> Option<Fraction> {
        self.load(Finger::is_thumb)
    }

    /// Las pulsaciones de una tecla.
    pub fn key(&self, id: &str) -> Option<Amount> {
        let at = self.ids.iter().position(|own| own == id)?;
        self.counted.then_some(self.presses[at])
    }

    /// KPG: A/G.
    pub fn keys_per_grapheme(&self) -> Option<Fraction> {
        let found = Fraction::new(self.activations, self.graphemes);
        self.counted.then_some(found)
    }

    /// Los sucesos de una métrica y las ventanas en que se buscan; `None` si
    /// no está disponible.
    pub fn metric(&self, metric: Metric) -> Option<Fraction> {
        match metric {
            Metric::SfsSame(d @ 2..) => self.farther(d, 0),
            Metric::SfsOther(d @ 2..) => self.farther(d, 1),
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

    fn farther(&self, distance: usize, which: usize) -> Option<Fraction> {
        let found = self.far.get(&distance)?.as_ref()?;
        Some(Fraction::new(found[which], found[2]))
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
    let router = Router::new(keyboard, options);
    let counts = frequencies.counts;
    let zero = Amount::Count(0);
    let (mut graphemes, mut activations) = (zero, zero);
    let mut fallbacks = zero;
    let mut windows = Windows::new(zero, options.thumbs == Thumbs::Exclude);
    let fingers: Vec<Option<Finger>> = router.fingers();

    let mut routes = BTreeMap::new();
    let (mut required, mut distinct) = (zero, 0);
    let mut missing = BTreeMap::new();
    let mut presses = vec![zero; keyboard.keys().len()];
    let unigrams = counts.family(Family::Unigrams);
    for (pattern, count) in unigrams.into_iter().flat_map(|family| family.patterns()) {
        if !options.scope.takes(&pattern[0]) {
            continue;
        }
        let count = Amount::Count((*count).into());
        required.add(count);
        distinct += 1;
        let Some(route) = router.route(&pattern[0]) else {
            missing.insert(pattern[0].clone(), count);
            continue;
        };
        for key in &route.keys {
            presses[*key].add(count);
        }
        graphemes.add(count);
        activations.add(count.times(route.keys.len()));
        fallbacks.add(count.times(route.fallbacks));
        routes.insert(pattern[0].clone(), route);
    }
    let counted = unigrams.is_some();
    let two = counted && counts.family(Family::Bigrams).is_some();
    let three = two && counts.family(Family::Trigrams).is_some();
    let found: HashMap<&str, &Route> = routes.iter().map(|(g, r)| (g.as_str(), r)).collect();
    for (grapheme, route) in &found {
        let count = counts.pattern(Family::Unigrams, &[grapheme]);
        let count = count.ok().and_then(|found| found.count.ok()).unwrap_or(0);
        for pair in route.keys.windows(2) {
            windows.two(&fingers, [pair[0], pair[1]], Amount::Count(count.into()));
        }
        for three in route.keys.windows(3) {
            windows.three(&fingers, [three[0], three[1], three[2]], Amount::Count(count.into()));
        }
    }
    let last = |route: &Route| *route.keys.last().expect("una ruta no está vacía");
    let bigrams = counts.family(Family::Bigrams);
    for (pattern, count) in bigrams.into_iter().flat_map(|family| family.patterns()) {
        let both = (found.get(pattern[0].as_str()), found.get(pattern[1].as_str()));
        let (Some(one), Some(other)) = both else {
            continue;
        };
        let count = Amount::Count((*count).into());
        windows.two(&fingers, [last(one), other.keys[0]], count);
        if let [.., before, end] = one.keys[..] {
            windows.three(&fingers, [before, end, other.keys[0]], count);
        }
        if let [first, second, ..] = other.keys[..] {
            windows.three(&fingers, [last(one), first, second], count);
        }
    }
    let trigrams = counts.family(Family::Trigrams);
    for (pattern, count) in trigrams.into_iter().flat_map(|family| family.patterns()) {
        let three: Vec<_> = pattern.iter().filter_map(|g| found.get(g.as_str())).collect();
        let [one, middle, other] = three[..] else {
            continue;
        };
        if let [key] = middle.keys[..] {
            let count = Amount::Count((*count).into());
            windows.three(&fingers, [last(one), key, other.keys[0]], count);
        }
    }
    // A más distancia solo se sabe si cada grafema es una pulsación y nada
    // interrumpe: entonces los skipgrams de pulsaciones son los del texto.
    let plain = counted
        && unigrams.is_some_and(|family| {
            let single = |route: &Route| route.keys.len() == 1;
            family
                .patterns()
                .keys()
                .all(|pattern| found.get(pattern[0].as_str()).is_some_and(|r| single(r)))
        });
    let far = (2..=FARTHEST_SKIP).filter_map(|distance| {
        let family = counts.family(Family::Skipgrams(NonZeroUsize::new(distance)?))?;
        let found = plain.then(|| {
            let windows = Amount::Count(family.windows().into());
            let mut events = [zero, zero, windows];
            for (pattern, count) in family.patterns() {
                let keys = [0, 1].map(|at| Some(found.get(pattern[at].as_str())?.keys[0]));
                let [Some(one), Some(other)] = keys else {
                    continue;
                };
                if fingers[one] == fingers[other] {
                    let which = usize::from(one != other);
                    events[which].add(Amount::Count((*count).into()));
                }
            }
            events
        });
        Some((distance, found))
    });
    let far = far.collect();
    Ok(Analysis {
        counted,
        two,
        three,
        far,
        ids: keyboard.keys().iter().map(|key| key.id.clone()).collect(),
        fingers,
        routes,
        required,
        distinct,
        missing,
        presses,
        graphemes,
        activations,
        fallbacks,
        windows,
    })
}
