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

/// Las métricas de tres pulsaciones que ocurren en la única ventana.
fn three(written: &str) -> Vec<Metric> {
    let found = qwerty(written);
    [
        Metric::SfsSame(1),
        Metric::SfsOther(1),
        Metric::Inward3,
        Metric::Outward3,
        Metric::Redirect,
        Metric::WeakRedirect,
        Metric::FullAlternation,
        Metric::TwoThenSwitch,
        Metric::SwitchThenTwo,
        Metric::OneHand,
        Metric::CommunityRollIn,
        Metric::CommunityRollOut,
        Metric::CommunityOnehandIn,
        Metric::CommunityOnehandOut,
        Metric::CommunityAlternate,
        Metric::CommunityRedirect,
        Metric::CommunityBadRedirect,
    ]
    .into_iter()
    .filter(|m| {
        let (part, whole) = metric(&found, *m);
        assert_eq!(whole, 1, "{written}");
        part == 1
    })
    .collect()
}

#[test]
fn triples_of_the_norm() {
    use Metric::*;
    assert!(three("doe").contains(&SfsOther(1)));
    assert!(three("eoe").contains(&SfsSame(1)));
    assert_eq!(three("sdf"), [Inward3, OneHand, CommunityOnehandIn]);
    assert_eq!(three("fds"), [Outward3, OneHand, CommunityOnehandOut]);
    assert_eq!(three("sfd"), [Redirect, OneHand, CommunityRedirect]);
    assert_eq!(
        three("sds"),
        [
            SfsSame(1),
            Redirect,
            WeakRedirect,
            OneHand,
            CommunityRedirect,
            CommunityBadRedirect
        ]
    );
    let sde = three("sde");
    assert!(!sde.contains(&Inward3) && !sde.contains(&Outward3));
}

/// T-099.1 y T-099.2, y el 1+2 y 2+1 de §3.3 en las dos manos.
#[test]
fn community_rolls_are_two_keys_of_one_hand_and_one_of_the_other() {
    use Metric::*;
    assert_eq!(three("sdk"), [TwoThenSwitch, CommunityRollIn]);
    assert_eq!(three("dsk"), [TwoThenSwitch, CommunityRollOut]);
    assert_eq!(three("ksd"), [SwitchThenTwo, CommunityRollIn]);
    assert_eq!(three("klf"), [TwoThenSwitch, CommunityRollOut]);
    assert_eq!(three("lkf"), [TwoThenSwitch, CommunityRollIn]);
    // Con el mismo dedo no hay roll.
    assert_eq!(three("dek"), [TwoThenSwitch]);
    assert_eq!(
        three("fjf"),
        [SfsSame(1), FullAlternation, CommunityAlternate]
    );
}

#[test]
fn a_redirect_with_index_or_thumb_is_not_weak_and_thumbs_are_apart() {
    let built = board(&[
        ("C01", Lp, text("a")),
        ("C02", Lr, text("s")),
        ("A03", Lt, text(" ")),
        ("C08", Rm, text("k")),
    ]);
    let found = evaluate(&built, "a s", &Options::default());
    assert_eq!(metric(&found, Metric::Redirect), (1, 1));
    assert_eq!(metric(&found, Metric::RedirectThumb), (1, 1));
    assert_eq!(metric(&found, Metric::WeakRedirect), (0, 1));
    assert_eq!(metric(&found, Metric::InwardThumb3), (0, 1));
    let found = evaluate(&built, "as ", &Options::default());
    assert_eq!(metric(&found, Metric::Inward3), (1, 1));
    assert_eq!(metric(&found, Metric::InwardThumb3), (1, 1));
    let found = evaluate(&built, " sa", &Options::default());
    assert_eq!(metric(&found, Metric::OutwardThumb3), (1, 1));
}
