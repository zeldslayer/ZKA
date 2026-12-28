//! Las cuentas de un análisis: rutas de los grafemas y ventanas de pulsaciones.

use std::collections::{BTreeMap, HashMap};

use crate::keyboard::Keyboard;
use crate::statistics::Pattern;

use super::amount::Amount;
use super::caps::{Entry, Runs};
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
    /// Todos los grafemas contados: en una mezcla, 1.
    pub graphemes: Amount,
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
    // Las rutas de cada grafema del texto que entra en el ámbito.
    let mut entries: HashMap<&str, Entry> = HashMap::new();
    let mut written = Vec::new();
    for (pattern, count) in tables.one.iter().flat_map(Table::rows) {
        let grapheme = pattern[0].as_str();
        if !options.scope.takes(grapheme) {
            continue;
        }
        let run = router.caps().and_then(|caps| {
            let lower = router.unshifted(&text::lower_of_capital(grapheme)?)?;
            Some(Entry::run_of(&lower, caps))
        });
        let lone = router.route(grapheme);
        entries.insert(grapheme, Entry { lone, run });
        written.push((grapheme, count));
    }
    let runs = Runs::count(tables, &entries);
    let counted = tables.one.is_some() && !runs.unknown;
    let two = counted && tables.two.is_some();
    let three = two && !runs.any && tables.three.is_some();

    let (mut required, mut distinct, mut produced) = (zero, 0, 0);
    let (mut graphemes, mut activations, mut fallbacks) = (zero, zero, zero);
    let mut missing = BTreeMap::new();
    let mut why = BTreeMap::new();
    let mut presses = vec![zero; keyboard.keys().len()];
    // Todo grafema del texto se escribe con una sola pulsación.
    let mut plain =
        counted && !runs.any && written.len() == tables.one.iter().flat_map(Table::rows).count();
    for (grapheme, count) in written {
        let entry = &entries[grapheme];
        plain &= entry.lone.as_ref().is_some_and(|r| r.keys.len() == 1);
        required.add(count);
        distinct += 1;
        let mut typed = false;
        for (how, times) in runs.split(grapheme, count) {
            if times.is_zero() {
                continue;
            }
            let Some(route) = entry.route(how) else {
                missing.insert(grapheme.to_owned(), times);
                why.insert(grapheme.to_owned(), router.why_not(grapheme));
                continue;
            };
            typed = true;
            graphemes.add(times);
            activations.add(times.times(route.keys.len()));
            fallbacks.add(times.times(route.fallbacks));
            for key in &route.keys {
                presses[*key].add(times);
            }
            for pair in route.keys.windows(2) {
                windows.two(&fingers, [pair[0], pair[1]], times);
            }
            for three in route.keys.windows(3) {
                windows.three(&fingers, [three[0], three[1], three[2]], times);
            }
        }
        produced += u64::from(typed);
    }

    let first = |route: &Route| route.keys[0];
    let last = |route: &Route| *route.keys.last().expect("una ruta no está vacía");
    let entry = |pattern: &Pattern, at: usize| entries.get(pattern[at].as_str());
    for (pattern, count) in tables.two.iter().flat_map(Table::rows) {
        let (Some(one), Some(other)) = (entry(pattern, 0), entry(pattern, 1)) else {
            continue;
        };
        let pair = (pattern[0].as_str(), pattern[1].as_str());
        let in_run = [one.run.is_some(), other.run.is_some()];
        for ((how, then), times) in runs.split_pair(pair, in_run, count) {
            let (Some(one), Some(other)) = (one.route(how), other.route(then)) else {
                continue;
            };
            if times.is_zero() {
                continue;
            }
            windows.two(&fingers, [last(one), first(other)], times);
            if let [.., before, end] = one.keys[..] {
                windows.three(&fingers, [before, end, first(other)], times);
            }
            if let [start, second, ..] = other.keys[..] {
                windows.three(&fingers, [last(one), start, second], times);
            }
        }
    }
    // Sin rachas, cada aparición se escribe con la ruta del grafema suelto.
    let route = |pattern: &Pattern, at: usize| entry(pattern, at)?.lone.as_ref();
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
    let routes = entries
        .into_iter()
        .filter_map(|(grapheme, entry)| Some((grapheme.to_owned(), entry.lone?)))
        .collect();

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
        produced,
        missing,
        why,
        counted_graphemes: tables.graphemes,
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
