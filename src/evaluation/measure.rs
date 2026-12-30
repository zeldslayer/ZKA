//! Las cuentas de un análisis: rutas de los grafemas y ventanas de pulsaciones.

use std::collections::{BTreeMap, HashMap};

use crate::keyboard::{Finger, Keyboard};
use crate::statistics::Pattern;

use super::amount::Amount;
use super::caps::{Entry, InRun, Runs};
use super::frequencies::Table;
use super::reach;
use super::routes::{Route, Router, Spot};
use super::text;
use super::windows::Windows;
use super::{Analysis, Options, Thumbs, Unreachable};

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

/// Los skipgrams de una separación: los sucesos con la misma tecla y con otra
/// del mismo dedo, y las ventanas.
#[derive(Debug, Clone, Copy)]
pub(super) struct Far {
    pub same: Amount,
    pub other: Amount,
    pub windows: Amount,
}

/// Las rutas de cada grafema del texto que entra en el ámbito.
type Entries<'a> = HashMap<&'a str, Entry>;

/// Mide un teclado con sus rutas sobre las familias de un texto.
pub(super) fn measure(
    keyboard: &Keyboard,
    router: &Router,
    tables: &Tables,
    options: &Options,
) -> Analysis {
    let fingers = router.fingers();
    let (entries, written) = routes_of(router, tables, options);
    let runs = Runs::count(tables, &entries);
    let counted = tables.one.is_some() && !runs.unknown;
    let two = counted && tables.two.is_some();
    let three = two && !runs.any && tables.three.is_some();

    let mut windows = Windows::new(tables.zero, options.thumbs == Thumbs::Exclude);
    let keys = keyboard.keys().len();
    let typed = typed(
        router,
        keys,
        &entries,
        &written,
        &runs,
        &fingers,
        &mut windows,
    );
    across_pairs(tables, &entries, &runs, &fingers, &mut windows);
    across_triples(tables, &entries, &fingers, &mut windows);

    // A más distancia solo se sabe si cada grafema es una pulsación y nada
    // interrumpe: entonces los skipgrams de pulsaciones son los del texto.
    let all_written = written.len() == tables.one.iter().flat_map(Table::rows).count();
    let single = |entry: &Entry| entry.lone.as_ref().is_some_and(|r| r.keys.len() == 1);
    let plain = counted && !runs.any && all_written && entries.values().all(single);
    let far = far_skips(tables, plain.then_some(&entries), &fingers);

    let routes = entries
        .into_iter()
        .filter_map(|(grapheme, entry)| Some((grapheme.to_owned(), entry.lone?)))
        .collect();
    let reached = reach::measure(
        keyboard,
        &fingers,
        &typed.presses,
        &windows.pairs,
        typed.graphemes,
        options.lsb,
    );
    for (&metric, &events) in &reached.events {
        windows.found(metric, events);
    }
    Analysis {
        ids: keyboard.keys().iter().map(|key| key.id.clone()).collect(),
        loads: loads(&fingers, &typed.presses, windows.zero()),
        counted,
        two,
        three,
        far,
        routes,
        required: typed.required,
        distinct: typed.distinct,
        produced: typed.produced,
        missing: typed.missing,
        why: typed.why,
        counted_graphemes: tables.graphemes,
        presses: typed.presses,
        by_spot: typed.by_spot,
        graphemes: typed.graphemes,
        activations: typed.activations,
        fallbacks: typed.fallbacks,
        windows,
        reached,
        fingers,
        lsb: options.lsb,
        effort: None,
        target: None,
        comparable: true,
        by_thumb: None,
        capitals: text::capitals(tables),
        starts: text::starts(tables),
    }
}

/// Las pulsaciones de cada dedo, de las de sus teclas.
fn loads(fingers: &[Option<Finger>], presses: &[Amount], zero: Amount) -> [Amount; 10] {
    let mut loads = [zero; 10];
    for (finger, presses) in fingers.iter().zip(presses) {
        if let Some(finger) = finger {
            loads[*finger as usize].add(*presses);
        }
    }
    loads
}

/// Busca las rutas, y da con ellas las veces de cada grafema del ámbito.
fn routes_of<'a>(
    router: &Router,
    tables: &'a Tables,
    options: &Options,
) -> (Entries<'a>, Vec<(&'a str, Amount)>) {
    let mut entries = Entries::new();
    let mut written = Vec::new();
    for (pattern, count) in tables.one.iter().flat_map(Table::rows) {
        let grapheme = pattern[0].as_str();
        if !options.scope.takes(grapheme) {
            continue;
        }
        let run = router.caps().and_then(|caps| {
            let lower = router.unshifted(&text::lower_of_capital(grapheme)?)?;
            Some(InRun::new(&lower, caps))
        });
        let lone = router.route(grapheme);
        entries.insert(grapheme, Entry { lone, run });
        written.push((grapheme, count));
    }
    (entries, written)
}

/// Lo que sale de escribir los grafemas uno a uno.
struct Typed {
    required: Amount,
    distinct: u64,
    produced: u64,
    missing: BTreeMap<String, Amount>,
    why: BTreeMap<String, Unreachable>,
    presses: Vec<Amount>,
    by_spot: BTreeMap<Spot, Vec<Amount>>,
    graphemes: Amount,
    activations: Amount,
    fallbacks: Amount,
}

/// Las pulsaciones de cada grafema y las ventanas que caen dentro de su ruta.
fn typed(
    router: &Router,
    keys: usize,
    entries: &Entries,
    written: &[(&str, Amount)],
    runs: &Runs,
    fingers: &[Option<Finger>],
    windows: &mut Windows,
) -> Typed {
    let zero = windows.zero();
    let mut typed = Typed {
        required: zero,
        distinct: 0,
        produced: 0,
        missing: BTreeMap::new(),
        why: BTreeMap::new(),
        presses: vec![zero; keys],
        by_spot: BTreeMap::new(),
        graphemes: zero,
        activations: zero,
        fallbacks: zero,
    };
    for &(grapheme, count) in written {
        let entry = &entries[grapheme];
        typed.required.add(count);
        typed.distinct += 1;
        let mut some = false;
        for (place, times) in runs.split(grapheme, count) {
            if times.is_zero() {
                continue;
            }
            let Some(route) = entry.route(place) else {
                typed.missing.insert(grapheme.to_owned(), times);
                let why = router.why_not(grapheme);
                typed.why.insert(grapheme.to_owned(), why);
                continue;
            };
            some = true;
            typed.graphemes.add(times);
            typed.activations.add(times.times(route.keys.len()));
            typed.fallbacks.add(times.times(route.fallbacks));
            for (key, spot) in route.keys.iter().zip(&route.at) {
                typed.presses[*key].add(times);
                if !typed.by_spot.contains_key(spot) {
                    typed.by_spot.insert(spot.clone(), vec![zero; keys]);
                }
                let there = typed.by_spot.get_mut(spot).expect("recién puesto");
                there[*key].add(times);
            }
            for pair in route.keys.windows(2) {
                windows.two(fingers, [pair[0], pair[1]], times);
            }
            for three in route.keys.windows(3) {
                windows.three(fingers, [three[0], three[1], three[2]], times);
            }
        }
        typed.produced += u64::from(some);
    }
    typed
}

fn first(route: &Route) -> usize {
    route.keys[0]
}

fn last(route: &Route) -> usize {
    *route.keys.last().expect("una ruta no está vacía")
}

/// Las rutas del grafema que ocupa esa posición de un patrón.
fn entry<'e>(entries: &'e Entries, pattern: &Pattern, at: usize) -> Option<&'e Entry> {
    entries.get(pattern[at].as_str())
}

/// Las ventanas que cruzan de un grafema al siguiente.
fn across_pairs(
    tables: &Tables,
    entries: &Entries,
    runs: &Runs,
    fingers: &[Option<Finger>],
    windows: &mut Windows,
) {
    for (pattern, count) in tables.two.iter().flat_map(Table::rows) {
        let found = (entry(entries, pattern, 0), entry(entries, pattern, 1));
        let (Some(one), Some(other)) = found else {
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
            windows.two(fingers, [last(one), first(other)], times);
            if let [.., before, end] = one.keys[..] {
                windows.three(fingers, [before, end, first(other)], times);
            }
            if let [start, second, ..] = other.keys[..] {
                windows.three(fingers, [last(one), start, second], times);
            }
        }
    }
}

/// Las ventanas que abarcan tres grafemas: el de en medio es una pulsación. Sin
/// rachas, cada aparición se escribe con la ruta del grafema suelto.
fn across_triples(
    tables: &Tables,
    entries: &Entries,
    fingers: &[Option<Finger>],
    windows: &mut Windows,
) {
    let route = |pattern, at| entry(entries, pattern, at)?.lone.as_ref();
    for (pattern, count) in tables.three.iter().flat_map(Table::rows) {
        let three = (route(pattern, 0), route(pattern, 1), route(pattern, 2));
        let (Some(one), Some(middle), Some(other)) = three else {
            continue;
        };
        if let [key] = middle.keys[..] {
            windows.three(fingers, [last(one), key, first(other)], count);
        }
    }
}

/// Los skipgrams a 2 o más; sin `entries` no se saben.
fn far_skips(
    tables: &Tables,
    entries: Option<&Entries>,
    fingers: &[Option<Finger>],
) -> BTreeMap<usize, Option<Far>> {
    let measured = |entries: &Entries, table: &Table| {
        let mut far = Far {
            same: tables.zero,
            other: tables.zero,
            windows: table.windows(),
        };
        let route = |pattern, at| entry(entries, pattern, at)?.lone.as_ref();
        for (pattern, count) in table.rows() {
            let (Some(one), Some(other)) = (route(pattern, 0), route(pattern, 1)) else {
                continue;
            };
            let (one, other) = (first(one), first(other));
            if fingers[one] == fingers[other] {
                match one == other {
                    true => far.same.add(count),
                    false => far.other.add(count),
                }
            }
        }
        far
    };
    let skips = tables.far.iter();
    skips
        .map(|(distance, table)| {
            let far = entries.map(|entries| measured(entries, table));
            (*distance, far)
        })
        .collect()
}
