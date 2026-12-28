//! Análisis de un teclado (U11): la ruta de cada grafema y las métricas de
//! METRICS §3. No conoce archivos ni consola. Su contrato está en
//! `docs/ENCARGO-U11.md`, partes B y C.

use std::collections::{BTreeMap, HashMap};

use crate::keyboard::{Finger, Keyboard};
use crate::statistics::{Counts, Family};

mod amount;
mod routes;
mod windows;

pub use amount::{Amount, Fraction};
use routes::{Route, Router};
pub use windows::Metric;
use windows::Windows;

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

/// Cómo se analiza.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Options {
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
    routes: BTreeMap<String, Route>,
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
        Some(self.activations)
    }

    /// G: los grafemas que se producen.
    pub fn graphemes(&self) -> Option<Amount> {
        Some(self.graphemes)
    }

    /// Las pulsaciones de Shift en que no sirvió la mano preferida.
    pub fn fallbacks(&self) -> Option<Amount> {
        Some(self.fallbacks)
    }

    /// KPG: A/G.
    pub fn keys_per_grapheme(&self) -> Option<Fraction> {
        Some(Fraction::new(self.activations, self.graphemes))
    }

    /// Los sucesos de una métrica y las ventanas en que se buscan; `None` si
    /// no está disponible.
    pub fn metric(&self, metric: Metric) -> Option<Fraction> {
        self.windows.fraction(metric)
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
    let mut windows = Windows::new(zero);
    let fingers: Vec<Option<Finger>> = router.fingers();

    let mut routes = BTreeMap::new();
    let unigrams = counts.family(Family::Unigrams);
    for (pattern, count) in unigrams.into_iter().flat_map(|family| family.patterns()) {
        let count = Amount::Count((*count).into());
        let Some(route) = router.route(&pattern[0]) else {
            continue;
        };
        graphemes.add(count);
        activations.add(count.times(route.keys.len()));
        fallbacks.add(count.times(route.fallbacks));
        routes.insert(pattern[0].clone(), route);
    }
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
    Ok(Analysis {
        ids: keyboard.keys().iter().map(|key| key.id.clone()).collect(),
        routes,
        graphemes,
        activations,
        fallbacks,
        windows,
    })
}
