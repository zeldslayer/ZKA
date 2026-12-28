//! U11-B: las métricas de METRICS §3, con sus ejemplos sobre QWERTY.

mod u11_eval_common;
use u11_eval_common::{board, evaluate, metric, text};
use zka_core::evaluation::{Analysis, Metric, Options};
use zka_core::keyboard::Finger::{Li, Lp, Lr, Lt, Rm};
use zka_core::keyboard::{Fingering, Letters, Preset};

fn qwerty(written: &str) -> Analysis {
    let (board, _) = Preset::Iso
        .build(Letters::Spanish, Fingering::Traditional)
        .unwrap();
    evaluate(&board, written, &Options::default())
}

#[test]
fn pairs_of_the_norm() {
    let pair = |written: &str| {
        let found = qwerty(written);
        [
            Metric::Sfb,
            Metric::Skb,
            Metric::Alternation,
            Metric::SameHand,
            Metric::Inward2,
            Metric::Outward2,
        ]
        .map(|m| {
            let (part, whole) = metric(&found, m);
            assert_eq!(whole, 1, "{written}");
            part
        })
    };
    assert_eq!(pair("de"), [1, 0, 0, 1, 0, 0]);
    assert_eq!(pair("ee"), [0, 1, 0, 1, 0, 0]);
    assert_eq!(pair("fj"), [0, 0, 1, 0, 0, 0]);
    assert_eq!(pair("sd"), [0, 0, 0, 1, 1, 0]);
    assert_eq!(pair("ds"), [0, 0, 0, 1, 0, 1]);
}

#[test]
fn a_roll_with_a_thumb_is_also_counted_apart() {
    let built = board(&[("C04", Li, text("f")), ("A03", Lt, text(" "))]);
    let found = evaluate(&built, "f ", &Options::default());
    assert_eq!(metric(&found, Metric::Inward2), (1, 1));
    assert_eq!(metric(&found, Metric::InwardThumb2), (1, 1));
    assert_eq!(metric(&found, Metric::OutwardThumb2), (0, 1));
    let found = evaluate(&built, " f", &Options::default());
    assert_eq!(metric(&found, Metric::OutwardThumb2), (1, 1));
}
