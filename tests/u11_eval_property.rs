//! T-094.2: al azar, las cuentas coinciden con escribir el texto tecla a tecla,
//! con y sin Bloq Mayús.

mod u11_eval_common;
use std::collections::BTreeMap;

use u11_eval_common::{all_families, board, counts_of, exact, shift, text};
use zka_core::evaluation::{analyze, Frequencies, Metric, Options, Scope};
use zka_core::keyboard::Finger::{self, Li, Lm, Lp, Lr, Lt, Ri, Rm, Rp, Rr, Rt};
use zka_core::keyboard::{Function, Keyboard, Legend, Level, Slot};

/// Lo que se escribe y las teclas que pulsa; `z` no está.
const ROUTES: [(&str, &[&str]); 13] = [
    ("a", &["C01"]),
    ("b", &["C02"]),
    ("c", &["C03"]),
    ("A", &["B11", "C01"]),
    ("B", &["B11", "C02"]),
    ("C", &["B11", "C03"]),
    ("1", &["C08"]),
    (" ", &["A03"]),
    ("á", &["C10", "C01"]),
    ("Á", &["C10", "B11", "C01"]),
    ("@", &["A04", "C02"]),
    ("2", &["LT3", "C01"]),
    ("z", &[]),
];

/// Las mayúsculas que Bloq Mayús escribe, con las teclas de su minúscula.
const CAPITALS: [(&str, &str); 4] = [("A", "a"), ("B", "b"), ("C", "c"), ("Á", "á")];

const FINGERS: [(&str, Finger); 10] = [
    ("C00", Lp),
    ("C01", Lr),
    ("C02", Lm),
    ("C03", Li),
    ("C08", Ri),
    ("C10", Rm),
    ("B11", Rp),
    ("A03", Lt),
    ("A04", Rt),
    ("LT3", Rr),
];

fn keys() -> Keyboard {
    let function = |function| Legend::Function(function);
    let mut built = board(&[
        ("C00", Lp, function(Function::Caps)),
        ("C01", Lr, text("a")),
        ("C02", Lm, text("b")),
        ("C03", Li, text("c")),
        ("C08", Ri, text("1")),
        ("C10", Rm, Legend::Dead('´')),
        ("B11", Rp, shift()),
        ("A03", Lt, text(" ")),
        ("A04", Rt, function(Function::AltGr)),
        ("LT3", Rr, function(Function::Layer("s".into()))),
    ]);
    built
        .set_slot("C02", Slot::base(Level::AltGr), Some(text("@")))
        .unwrap();
    built
        .set_slot("C01", Slot::on("s", Level::Plain), Some(text("2")))
        .unwrap();
    built
}

/// El generador congruencial de Knuth: las mismas pruebas en cada ejecución.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % limit
    }
}

/// Las pulsaciones seguidas de unos documentos, cortadas donde algo interrumpe,
/// y si hubo alguna racha de mayúsculas.
fn typed(documents: &[Vec<usize>], scope: Scope, caps: bool) -> (Vec<Vec<&'static str>>, bool) {
    let capital = |at: usize| CAPITALS.iter().find(|(c, _)| *c == ROUTES[at].0);
    let mut streams = vec![Vec::new()];
    let mut any = false;
    for document in documents {
        for (at, &grapheme) in document.iter().enumerate() {
            let (written, mut route) = ROUTES[grapheme];
            let taken = scope == Scope::Text || written.starts_with(char::is_alphabetic);
            if !taken || route.is_empty() {
                streams.push(Vec::new());
                continue;
            }
            let neighbour = |at: Option<usize>| {
                at.and_then(|at| document.get(at))
                    .is_some_and(|g| capital(*g).is_some())
            };
            let before = neighbour(at.checked_sub(1));
            let after = neighbour(Some(at + 1));
            let in_run = caps && capital(grapheme).is_some() && (before || after);
            if in_run {
                any = true;
                let lower = capital(grapheme).unwrap().1;
                route = ROUTES.iter().find(|r| r.0 == lower).unwrap().1;
            }
            let stream = streams.last_mut().unwrap();
            if in_run && !before {
                stream.push("C00");
            }
            stream.extend_from_slice(route);
            if in_run && !after {
                stream.push("C00");
            }
        }
        streams.push(Vec::new());
    }
    (streams, any)
}

fn finger(key: &str) -> Finger {
    FINGERS.iter().find(|f| f.0 == key).unwrap().1
}

/// Mano (0 izquierda) y rango.
fn anatomy(key: &str) -> (usize, usize) {
    let at = finger(key) as usize;
    (at / 5, at.min(9 - at))
}

#[test]
fn counting_matches_typing_key_by_key() {
    let mut random = Random(94);
    let keyboard = keys();
    let mut with_runs = 0;
    for case in 0..400 {
        // Pocos grafemas en cada caso: así salen rachas y repeticiones.
        let alphabet: Vec<usize> = (0..5).map(|_| random.below(ROUTES.len())).collect();
        let documents: Vec<Vec<usize>> = (0..1 + random.below(3))
            .map(|_| {
                let length = random.below(20);
                (0..length)
                    .map(|_| alphabet[random.below(alphabet.len())])
                    .collect()
            })
            .collect();
        let written: Vec<String> = documents
            .iter()
            .map(|d| d.iter().map(|&g| ROUTES[g].0).collect())
            .collect();
        let written: Vec<&str> = written.iter().map(String::as_str).collect();
        let counts = counts_of(&written, &all_families());
        for scope in [Scope::Text, Scope::Alphabetic] {
            for caps_lock in [false, true] {
                let what = format!("{case} {written:?} {scope:?} {caps_lock}");
                let options = Options {
                    scope,
                    caps_lock,
                    ..Options::default()
                };
                let frequencies = Frequencies::from_counts(&counts);
                let found = analyze(&keyboard, &frequencies, &options).unwrap();
                let (streams, runs) = typed(&documents, scope, caps_lock);
                with_runs += usize::from(runs);
                let mut presses = BTreeMap::new();
                for key in streams.iter().flatten() {
                    *presses.entry(*key).or_insert(0u128) += 1;
                }
                for (id, _) in FINGERS {
                    let expected = presses.get(id).copied().unwrap_or(0);
                    assert_eq!(
                        found.key(id).unwrap().count(),
                        Some(expected),
                        "{what} {id}"
                    );
                }
                let pairs: Vec<[&str; 2]> = streams
                    .iter()
                    .flat_map(|s| s.windows(2).map(|w| [w[0], w[1]]))
                    .collect();
                let among = |wanted: &dyn Fn(&[&str; 2]) -> bool| {
                    let part = pairs.iter().filter(|p| wanted(p)).count();
                    (part as u128, pairs.len() as u128)
                };
                let metric = |m| exact(found.metric(m));
                let same_hand = |p: &[&str; 2]| anatomy(p[0]).0 == anatomy(p[1]).0;
                assert_eq!(metric(Metric::Skb), among(&|p| p[0] == p[1]), "{what}");
                let sfb = among(&|p| p[0] != p[1] && finger(p[0]) == finger(p[1]));
                assert_eq!(metric(Metric::Sfb), sfb, "{what}");
                assert_eq!(metric(Metric::SameHand), among(&same_hand), "{what}");
                let alternation = among(&|p| !same_hand(p));
                assert_eq!(metric(Metric::Alternation), alternation, "{what}");
                let inward = among(&|p| same_hand(p) && anatomy(p[0]).1 < anatomy(p[1]).1);
                assert_eq!(metric(Metric::Inward2), inward, "{what}");
                if runs {
                    assert_eq!(found.metric(Metric::OneHand), None, "{what}");
                    continue;
                }
                let triples: Vec<&[&str]> = streams.iter().flat_map(|s| s.windows(3)).collect();
                let among = |wanted: &dyn Fn(&[&str]) -> bool| {
                    let part = triples.iter().filter(|p| wanted(p)).count();
                    (part as u128, triples.len() as u128)
                };
                let hands = |t: &[&str]| [0, 1, 2].map(|at| anatomy(t[at]).0);
                let one_hand = among(&|t| hands(t) == [hands(t)[0]; 3]);
                assert_eq!(metric(Metric::OneHand), one_hand, "{what}");
                let sfs = among(&|t| t[0] != t[2] && finger(t[0]) == finger(t[2]));
                assert_eq!(metric(Metric::SfsOther(1)), sfs, "{what}");
                let same = among(&|t| t[0] == t[2]);
                assert_eq!(metric(Metric::SfsSame(1)), same, "{what}");
                let redirect = among(&|t| {
                    let [one, two, three] = [0, 1, 2].map(|at| anatomy(t[at]).1);
                    hands(t) == [hands(t)[0]; 3]
                        && ((one < two && two > three) || (one > two && two < three))
                });
                assert_eq!(metric(Metric::Redirect), redirect, "{what}");
            }
        }
    }
    assert!(with_runs > 50, "{with_runs}");
}
