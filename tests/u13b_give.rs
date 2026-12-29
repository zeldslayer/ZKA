//! U13-B: dar una tecla a un dedo, como `zka keyboard finger`.

use zka_core::keyboard::{Finger, Fingering, Letters, Preset};

#[test]
fn giving_a_resting_key_away_withdraws_that_rest_and_says_it() {
    let (mut keyboard, _) = Preset::Iso
        .build(Letters::None, Fingering::Traditional)
        .unwrap();
    assert_eq!(keyboard.rest(Finger::Lp), Some("C01"));
    let withdrawn = keyboard.give("C01", Some(Finger::Lr), false, false);
    assert_eq!(withdrawn.unwrap(), [Finger::Lp]);
    assert_eq!(keyboard.finger("C01"), Some(Finger::Lr));
    assert_eq!(keyboard.rest(Finger::Lp), None);
    let withdrawn = keyboard.give("C01", Some(Finger::Lp), true, false);
    assert!(withdrawn.unwrap().is_empty());
    assert_eq!(keyboard.rest(Finger::Lp), Some("C01"));
}
