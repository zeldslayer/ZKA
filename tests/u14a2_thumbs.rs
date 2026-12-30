//! U14-A2: la barra con los dos pulgares. Los valores son los de §8 del encargo.

mod u11_eval_common;
use u11_eval_common::{board, evaluate, shift, text};
use zka_core::evaluation::{Amount, Analysis, Fraction, Metric, Options, Split, Thumbs};
use zka_core::keyboard::{
    Finger, Fingering, Function, Geometry, Hand, Key, Keyboard, Legend, Letters, Level, Preset,
    Slot,
};

fn iso() -> Keyboard {
    Preset::Iso
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap()
        .0
}

fn on(board: &Keyboard, written: &str) -> Analysis {
    evaluate(board, written, &Options::default())
}

/// `(parte, total)`, en medios.
fn halves(found: Option<Fraction>) -> (u128, u128) {
    let found = found.expect("disponible");
    let doubled = |amount: Amount| match amount {
        Amount::Count(count) => 2 * count,
        Amount::Halves(halves) => halves,
        Amount::Rate(_) => panic!("conteos"),
    };
    (doubled(found.part), doubled(found.whole))
}

#[test]
fn a_shared_bar_is_half_with_each_thumb() {
    let found = on(&iso(), "a b");
    // 2,5 de 3.
    assert_eq!(halves(found.hand(Hand::Left)), (5, 6));
}

/// La cifra de una métrica en el izquierdo, el derecho y los dos, en medios.
#[track_caller]
fn three(found: &Analysis, metric: Metric, expected: [(u128, u128); 3]) {
    let by_thumb = found.by_thumb().expect("repartido");
    let each = [by_thumb.left(), by_thumb.right(), found];
    let got = each.map(|found| halves(found.metric(metric)));
    assert_eq!(got, expected, "{metric:?}");
}

#[test]
fn the_windows_are_half_of_each_scenario() {
    use Metric::*;
    let found = on(&iso(), "a b");
    three(&found, Alternation, [(0, 4), (4, 4), (2, 4)]);
    three(&found, InwardThumb2, [(2, 4), (0, 4), (1, 4)]);
    three(&found, OutwardThumb2, [(2, 4), (0, 4), (1, 4)]);
    three(&found, Redirect, [(2, 2), (0, 2), (1, 2)]);
    three(&found, RedirectThumb, [(2, 2), (0, 2), (1, 2)]);
    three(&found, FullAlternation, [(0, 2), (2, 2), (1, 2)]);
    let found = on(&iso(), " @");
    three(&found, Sfb, [(0, 4), (2, 4), (1, 4)]);
    three(&found, Alternation, [(4, 4), (2, 4), (3, 4)]);
    three(&found, FullAlternation, [(2, 2), (0, 2), (1, 2)]);
    three(&found, TwoThenSwitch, [(0, 2), (2, 2), (1, 2)]);
    // Dos espacios seguidos los pulsa el mismo pulgar.
    let found = on(&iso(), "a  b");
    three(&found, Skb, [(2, 6), (2, 6), (2, 6)]);
}

#[track_caller]
fn close(found: f64, expected: f64) {
    assert!((found - expected).abs() < 1e-6, "{found} no es {expected}");
}

#[test]
fn the_travel_is_the_mean_of_both_thumbs() {
    let travel = on(&iso(), "a b").travel().unwrap();
    close(travel.total.u, 3.605_551_3);
    let mut board = iso();
    board.set_rest(Finger::Rt, Some("A04")).unwrap();
    let travel = on(&board, "a b").travel().unwrap();
    close(travel.fingers[Finger::Rt as usize].u, 3.75);
    close(travel.total.u, 7.355_551_3);
}

/// Las teclas de `shared` dadas solo a ese pulgar, sin compartir: lo de antes.
fn only(board: &Keyboard, shared: &[&str], thumb: Finger) -> Keyboard {
    let mut board = board.clone();
    for id in shared {
        let resting = board.resting(id);
        board.set_shared_thumb(id, false).unwrap();
        board.assign(id, Some(thumb)).unwrap();
        if resting.contains(&thumb) {
            board.set_rest(thumb, Some(id)).unwrap();
        }
    }
    board
}

#[track_caller]
fn middle(found: Option<Fraction>, left: Option<Fraction>, right: Option<Fraction>, what: &str) {
    let (Some(left), Some(right)) = (left, right) else {
        assert!(found.is_none(), "{what}");
        return;
    };
    let found = found.unwrap_or_else(|| panic!("{what}: no disponible"));
    let mean = |of: fn(Fraction) -> Amount| (of(left).value() + of(right).value()) / 2.0;
    assert_eq!(found.part.value(), mean(|f| f.part), "{what}: parte");
    assert_eq!(found.whole.value(), mean(|f| f.whole), "{what}: total");
}

/// Cada cifra de `found` es la media de la de `left` y la de `right`.
fn is_the_middle(board: &Keyboard, found: &Analysis, left: &Analysis, right: &Analysis) {
    let skips = [1, 2, 3].map(|d| [Metric::SfsSame(d), Metric::SfsOther(d)]);
    let listed = found.metrics().into_iter();
    for metric in listed.chain(Metric::OF_REACH).chain(skips.concat()) {
        let of = |a: &Analysis| a.metric(metric);
        middle(of(found), of(left), of(right), &format!("{metric:?}"));
    }
    for finger in Finger::ALL {
        let of = |a: &Analysis| a.finger(finger);
        middle(of(found), of(left), of(right), finger.code());
    }
    for hand in [Hand::Left, Hand::Right] {
        middle(found.hand(hand), left.hand(hand), right.hand(hand), "mano");
        let of = |a: &Analysis| a.non_thumb_hand(hand);
        middle(of(found), of(left), of(right), "mano sin pulgar");
    }
    middle(found.thumbs(), left.thumbs(), right.thumbs(), "pulgares");
    middle(
        found.coverage(),
        left.coverage(),
        right.coverage(),
        "cobertura",
    );
    let of = Analysis::keys_per_grapheme;
    middle(of(found), of(left), of(right), "KPG");
    for key in board.keys() {
        let of = |a: &Analysis| a.key_share(&key.id);
        middle(of(found), of(left), of(right), &key.id);
        for (slot, _) in board.slots(&key.id) {
            let of = |a: &Analysis| a.key_share_in(&key.id, slot);
            middle(of(found), of(left), of(right), &key.id);
        }
    }
    let amount = |a: Option<Amount>| a.map(Amount::value);
    let halfway = |one: Option<f64>, other: Option<f64>| Some((one? + other?) / 2.0);
    let of = |a: &Analysis| amount(a.fallbacks());
    assert_eq!(
        of(found),
        halfway(of(left), of(right)),
        "sin el Shift preferido"
    );
    let of = |a: &Analysis| a.travel().map(|travel| travel.total.u);
    assert_eq!(of(found), halfway(of(left), of(right)), "recorrido");
    let of = |a: &Analysis| a.travel().map(|travel| travel.without_thumbs.u);
    assert_eq!(of(found), halfway(of(left), of(right)), "sin pulgares");
    for finger in Finger::ALL {
        let of = |a: &Analysis| a.travel().map(|travel| travel.fingers[finger as usize].u);
        assert_eq!(of(found), halfway(of(left), of(right)), "{}", finger.code());
    }
    let of = |a: &Analysis| a.reach().map(|reach| reach.u);
    assert_eq!(of(found), halfway(of(left), of(right)), "alcance");
    let of = |a: &Analysis| amount(a.reach().map(|reach| reach.per));
    assert_eq!(of(found), halfway(of(left), of(right)), "alcance, entre");
    let rows = |a: &Analysis| {
        a.rows()
            .map(|r| [r.two_up, r.one_up, r.home, r.one_down, r.two_down, r.thumbs])
    };
    for at in 0..6 {
        let of = |a: &Analysis| rows(a).map(|rows| rows[at]);
        middle(of(found), of(left), of(right), "fila");
    }
    for metric in [Metric::Lsb, Metric::ScissorsTwo] {
        let pairs = |a: &Analysis| {
            let found = a.heaviest(metric).unwrap_or_default().into_iter();
            let pairs = found.map(|p| (p.keys.map(str::to_owned), p.share.part.value()));
            pairs.collect::<Vec<_>>()
        };
        let mut all = std::collections::BTreeMap::new();
        for (keys, times) in pairs(left).into_iter().chain(pairs(right)) {
            *all.entry(keys).or_insert(0.0) += times / 2.0;
        }
        for (keys, times) in pairs(found) {
            assert_eq!(all.remove(&keys), Some(times), "{metric:?} {keys:?}");
        }
        assert!(all.is_empty(), "{metric:?}: faltan {all:?}");
    }
}

/// Una `x` con Shift en la barra entre dos teclas: el Shift es el de la mano
/// contraria al pulgar, así que las parejas que pesan cambian con él.
fn shifted_bar() -> Keyboard {
    let key = |id: &str, x: f64, y: f64| Key {
        id: id.to_owned(),
        x,
        y,
        w: 1.0,
        h: 1.0,
        angle: 0.0,
        extra: None,
        shared_thumb: id == "A01",
    };
    let geometry = Geometry {
        stagger: None,
        split: None,
        left_angle: 0.0,
        right_angle: 0.0,
        keys: vec![
            key("B01", 0.0, 2.0),
            key("C01", 1.0, 0.0),
            key("C02", 8.0, 0.0),
            key("B02", 9.0, 2.0),
            key("A01", 4.0, 3.0),
        ],
    };
    let mut board = Keyboard::new("Prueba", geometry).unwrap();
    for (id, finger, slot, legend) in [
        ("B01", Finger::Lp, Slot::PLAIN, shift()),
        ("C01", Finger::Lr, Slot::PLAIN, text("a")),
        ("C02", Finger::Rr, Slot::PLAIN, text("b")),
        ("B02", Finger::Rp, Slot::PLAIN, shift()),
        (
            "A01",
            Finger::Lt,
            Slot {
                layer: None,
                level: Level::Shift,
            },
            text("X"),
        ),
    ] {
        board.assign(id, Some(finger)).unwrap();
        board.set_slot(id, slot, Some(legend)).unwrap();
    }
    for (finger, id) in [
        (Finger::Lp, "B01"),
        (Finger::Lr, "C01"),
        (Finger::Rr, "C02"),
        (Finger::Rp, "B02"),
        (Finger::Lt, "A01"),
        (Finger::Rt, "A01"),
    ] {
        board.set_rest(finger, Some(id)).unwrap();
    }
    board
}

#[test]
fn every_figure_is_the_mean_of_the_bar_given_to_each_thumb_alone() {
    // Sin AltGr: al darla a uno solo, el otro pierde en ella su reposo.
    let written = "Hola qué tal, a b ñandú y  Luz. Ea, que de té\nen el bar ¿sí? A B";
    for (board, shared, written) in [
        (iso(), ["A03"], written),
        // Cada grafema, una pulsación: hay SFS a más distancia.
        (iso(), ["A03"], "la casa y el sol de la tarde a a"),
        (shifted_bar(), ["A01"], "aXaXbXbXXab aX b"),
    ] {
        let [left, right] =
            [Finger::Lt, Finger::Rt].map(|thumb| on(&only(&board, &shared, thumb), written));
        let found = on(&board, written);
        let by_thumb = found.by_thumb().expect("repartido");
        is_the_middle(&board, &found, &left, &right);
        is_the_middle(&board, by_thumb.left(), &left, &left);
        is_the_middle(&board, by_thumb.right(), &right, &right);
    }
}

/// `X` pide el Shift del pulgar izquierdo y `€` el AltGr del derecho; los dos
/// están en la tecla compartida, que se asigna a `assigned`.
fn one_thumb_each(assigned: Finger) -> Keyboard {
    let mut built = board(&[
        ("A01", Finger::Lt, shift()),
        ("A02", Finger::Rt, Legend::Function(Function::AltGr)),
        ("A03", assigned, text("x")),
    ]);
    for (level, legend) in [(Level::Shift, "X"), (Level::AltGr, "€")] {
        let slot = Slot { layer: None, level };
        built.set_slot("A03", slot, Some(text(legend))).unwrap();
    }
    built.set_shared_thumb("A03", true).unwrap();
    built
}

/// Q180: se usa solo el pulgar que escribe más, sea cual sea el asignado.
#[test]
fn a_thumb_that_cannot_type_everything_is_left_out() {
    for assigned in [Finger::Lt, Finger::Rt] {
        let found = on(&one_thumb_each(assigned), "XXx€");
        let by_thumb = found.by_thumb().expect("con pulgar");
        assert_eq!(by_thumb.split(), Split::Right);
        assert_eq!(found.unique(), Some((2, 3)));
        assert_eq!(halves(found.hand(Hand::Left)), (4, 10));
        // El descartado solo da su cobertura.
        assert_eq!(by_thumb.left().unique(), Some((2, 3)));
        assert_eq!(by_thumb.left().graphemes(), Some(Amount::Count(2)));
        assert_eq!(by_thumb.left().metric(Metric::Sfb), None);
        assert_eq!(by_thumb.left().hand(Hand::Left), None);
    }
}

#[test]
fn a_tie_without_the_same_coverage_goes_to_the_assigned_thumb() {
    for (assigned, split) in [(Finger::Lt, Split::Left), (Finger::Rt, Split::Right)] {
        let found = on(&one_thumb_each(assigned), "X€");
        assert_eq!(found.by_thumb().expect("con pulgar").split(), split);
        assert_eq!(found.graphemes(), Some(Amount::Count(1)));
    }
}

#[test]
fn the_rest_of_the_values_of_the_brief() {
    let found = on(&iso(), "a b");
    assert_eq!(halves(found.finger(Finger::Lt)), (1, 6));
    assert_eq!(halves(found.finger(Finger::Rt)), (1, 6));
    assert_eq!(found.by_thumb().unwrap().split(), Split::Halves);
    let found = on(&iso(), " @");
    assert_eq!(halves(found.finger(Finger::Rt)), (3, 6));
    // La barra dada solo a RT: lo de antes.
    let mut board = iso();
    board.set_shared_thumb("A03", false).unwrap();
    let found = on(&board, "a b");
    assert!(found.by_thumb().is_none());
    assert_eq!(halves(found.metric(Metric::Alternation)), (4, 4));
    assert_eq!(halves(found.hand(Hand::Left)), (4, 6));
}

/// El pulgar asignado de una compartida no importa: los mismos bits.
#[test]
fn the_assigned_thumb_of_a_shared_key_does_not_matter() {
    for written in ["a b @ ñ  ¿sí? A B", "ab"] {
        for thumbs in [Thumbs::Include, Thumbs::Exclude] {
            let options = Options {
                thumbs,
                ..Options::default()
            };
            let [one, other] = [Finger::Lt, Finger::Rt].map(|thumb| {
                let mut board = iso();
                board.assign("A03", Some(thumb)).unwrap();
                format!("{:?}", evaluate(&board, written, &options))
            });
            assert_eq!(one, other, "{written}");
        }
    }
}

/// Con los pulgares excluidos también se reparte.
#[test]
fn without_thumbs_in_the_rhythm_the_bar_is_still_shared() {
    let options = Options {
        thumbs: Thumbs::Exclude,
        ..Options::default()
    };
    let found = evaluate(&iso(), "a b", &options);
    assert_eq!(halves(found.hand(Hand::Left)), (5, 6));
    assert_eq!(halves(found.metric(Metric::Alternation)), (0, 0));
}

/// Q168: faltan los dedos sin reposo de cualquiera de los dos escenarios.
#[test]
fn a_finger_without_rest_in_either_scenario_is_missing() {
    let mut board = iso();
    board.set_rest(Finger::Rt, None).unwrap();
    let found = on(&board, "a b");
    assert_eq!(found.unrested(), [Finger::Rt]);
    assert!(found.travel().is_none() && found.metric(Metric::Lsb).is_none());
    assert!(found.by_thumb().unwrap().left().travel().is_some());
}
