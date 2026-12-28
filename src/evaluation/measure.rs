//! Las cuentas de un análisis: rutas de los grafemas y ventanas de pulsaciones.

use std::collections::{BTreeMap, HashMap};

use crate::keyboard::Keyboard;
use crate::statistics::Pattern;

use super::amount::Amount;
use super::frequencies::Table;
use super::routes::{Route, Router};
use super::text;
use super::windows::Windows;
use super::{Analysis, Options, Thumbs};

/// Las familias de un texto que se miran.
pub(super) struct Tables<'a> {
    pub one: Option<Table<'a>>,
    pub two: Option<Table<'a>>,
    pub three: Option<Table<'a>>,
    /// Skipgrams a 2 o más.
    pub far: Vec<(usize, Table<'a>)>,
    pub zero: Amount,
}

/// Mide un teclado con sus rutas sobre las familias de un texto.
pub(super) fn measure(
    keyboard: &Keyboard,
    router: &Router,
    tables: &Tables,
    options: &Options,
) -> Analysis {
    let zero = tables.zero;
    let fingers = router.fingers();
    let mut windows = Windows::new(zero, options.thumbs == Thumbs::Exclude);
    let counted = tables.one.is_some();
    let two = counted && tables.two.is_some();
    let three = two && tables.three.is_some();

    let (mut required, mut distinct) = (zero, 0);
    let (mut graphemes, mut activations, mut fallbacks) = (zero, zero, zero);
    let mut missing = BTreeMap::new();
    let mut presses = vec![zero; keyboard.keys().len()];
    let mut routes: BTreeMap<String, Route> = BTreeMap::new();
    // Todo grafema del texto se escribe con una sola pulsación.
    let mut plain = counted;
    for (pattern, count) in tables.one.iter().flat_map(Table::rows) {
        let grapheme = &pattern[0];
        let route = options
            .scope
            .takes(grapheme)
            .then(|| router.route(grapheme));
        let single = route
            .as_ref()
            .is_some_and(|route| route.as_ref().is_some_and(|r| r.keys.len() == 1));
        plain &= single;
        let Some(route) = route else {
            continue;
        };
        required.add(count);
        distinct += 1;
        let Some(route) = route else {
            missing.insert(grapheme.clone(), count);
            continue;
        };
        graphemes.add(count);
        activations.add(count.times(route.keys.len()));
        fallbacks.add(count.times(route.fallbacks));
        for key in &route.keys {
            presses[*key].add(count);
        }
        for pair in route.keys.windows(2) {
            windows.two(&fingers, [pair[0], pair[1]], count);
        }
        for three in route.keys.windows(3) {
            windows.three(&fingers, [three[0], three[1], three[2]], count);
        }
        routes.insert(grapheme.clone(), route);
    }

    let found: HashMap<&str, &Route> = routes.iter().map(|(g, r)| (g.as_str(), r)).collect();
    let route = |pattern: &Pattern, at: usize| found.get(pattern[at].as_str()).copied();
    let first = |route: &Route| route.keys[0];
    let last = |route: &Route| *route.keys.last().expect("una ruta no está vacía");
    for (pattern, count) in tables.two.iter().flat_map(Table::rows) {
        let (Some(one), Some(other)) = (route(pattern, 0), route(pattern, 1)) else {
            continue;
        };
        windows.two(&fingers, [last(one), first(other)], count);
        if let [.., before, end] = one.keys[..] {
            windows.three(&fingers, [before, end, first(other)], count);
        }
        if let [start, second, ..] = other.keys[..] {
            windows.three(&fingers, [last(one), start, second], count);
        }
    }
    for (pattern, count) in tables.three.iter().flat_map(Table::rows) {
        let three = (route(pattern, 0), route(pattern, 1), route(pattern, 2));
        let (Some(one), Some(middle), Some(other)) = three else {
            continue;
        };
        if let [key] = middle.keys[..] {
            windows.three(&fingers, [last(one), key, first(other)], count);
        }
    }

    // A más distancia solo se sabe si cada grafema es una pulsación y nada
    // interrumpe: entonces los skipgrams de pulsaciones son los del texto.
    let far = tables.far.iter().map(|(distance, table)| {
        let events = plain.then(|| {
            let mut events = [zero, zero, table.windows()];
            for (pattern, count) in table.rows() {
                let (Some(one), Some(other)) = (route(pattern, 0), route(pattern, 1)) else {
                    continue;
                };
                let (one, other) = (first(one), first(other));
                if fingers[one] == fingers[other] {
                    events[usize::from(one != other)].add(count);
                }
            }
            events
        });
        (*distance, events)
    });
    let far = far.collect();

    Analysis {
        ids: keyboard.keys().iter().map(|key| key.id.clone()).collect(),
        fingers,
        counted,
        two,
        three,
        far,
        routes,
        required,
        distinct,
        missing,
        presses,
        graphemes,
        activations,
        fallbacks,
        windows,
        comparable: true,
        other_thumb: None,
        capitals: text::capitals(tables),
        starts: text::starts(tables),
    }
}
