//! Nombres en claro: métricas, dedos, causas y Shift.

use super::Writer;
use crate::evaluation::{Metric, ShiftHand, Unreachable};
use crate::keyboard::Finger;

/// El nombre de un dedo, con su código.
pub fn finger_name(writer: Writer, finger: Finger) -> String {
    let name = match finger {
        Finger::Lp => writer.pick("Meñique izquierdo", "Left pinky"),
        Finger::Lr => writer.pick("Anular izquierdo", "Left ring"),
        Finger::Lm => writer.pick("Medio izquierdo", "Left middle"),
        Finger::Li => writer.pick("Índice izquierdo", "Left index"),
        Finger::Lt => writer.pick("Pulgar izquierdo", "Left thumb"),
        Finger::Rt => writer.pick("Pulgar derecho", "Right thumb"),
        Finger::Ri => writer.pick("Índice derecho", "Right index"),
        Finger::Rm => writer.pick("Medio derecho", "Right middle"),
        Finger::Rr => writer.pick("Anular derecho", "Right ring"),
        Finger::Rp => writer.pick("Meñique derecho", "Right pinky"),
    };
    format!("{name} ({})", finger.code())
}

/// El nombre en claro de una métrica y qué cuenta, en una frase.
pub fn named(writer: Writer, metric: Metric) -> (String, String) {
    use Metric::*;
    let (name, [es, en]): (String, [&str; 2]) = match metric {
        Sfb => (
            writer
                .pick(
                    "SFB: mismo dedo, otra tecla, seguidas",
                    "SFB: same finger, other key, in a row",
                )
                .to_owned(),
            [
                "Parejas de pulsaciones seguidas con un mismo dedo en dos teclas distintas.",
                "Pairs of consecutive key presses by one finger on two different keys.",
            ],
        ),
        Skb => (
            writer
                .pick(
                    "SKB: la misma tecla dos veces seguidas",
                    "SKB: the same key twice in a row",
                )
                .to_owned(),
            [
                "Parejas de pulsaciones seguidas en la misma tecla.",
                "Pairs of consecutive key presses on the same key.",
            ],
        ),
        Lsb => (
            writer
                .pick("LSB: estiramiento lateral", "LSB: lateral stretch")
                .to_owned(),
            [
                "Parejas seguidas en que dos dedos contiguos de una mano se separan a lo ancho \
                 más que en reposo.",
                "Consecutive pairs where two neighbouring fingers of one hand spread wider \
                 than at rest.",
            ],
        ),
        ScissorsOne => (
            writer.pick("Tijera de una fila", "Scissor, one row").to_owned(),
            [
                "Parejas seguidas de dos dedos contiguos de una mano que quedan a una fila de distancia.",
                "Consecutive pairs of two neighbouring fingers of one hand that end up one row apart.",
            ],
        ),
        ScissorsOneMiddleDown => (
            writer.pick("Tijera de 1 fila, medio o anular abajo", "Scissor, one row, middle or ring lower").to_owned(),
            [
                "Parejas seguidas de dos dedos contiguos de una mano que quedan a una fila de distancia con el medio o el anular abajo; ya cuentan como tijeras de una fila.",
                "Consecutive pairs of two neighbouring fingers of one hand that end up one row apart with the middle or ring finger lower; they already count as one-row scissors.",
            ],
        ),
        ScissorsTwo => (
            writer.pick("Tijera de dos filas o más", "Scissor, two rows or more").to_owned(),
            [
                "Parejas seguidas de dos dedos contiguos de una mano que quedan a dos filas o más de distancia.",
                "Consecutive pairs of two neighbouring fingers of one hand that end up two rows apart or more.",
            ],
        ),
        ScissorsTwoMiddleDown => (
            writer.pick("Tijera de 2 filas, medio o anular abajo", "Scissor, two rows, middle or ring lower").to_owned(),
            [
                "Parejas seguidas de dos dedos contiguos de una mano que quedan a dos filas o más de distancia con el medio o el anular abajo; ya cuentan como tijeras de dos filas o más.",
                "Consecutive pairs of two neighbouring fingers of one hand that end up two rows apart or more with the middle or ring finger lower; they already count as scissors of two rows or more.",
            ],
        ),
        SfsSame(between) => (
            writer.pick(
                format!("SFS a {between}: mismo dedo y tecla, con {between} en medio"),
                format!("SFS at {between}: same finger and key, {between} in between"),
            ),
            [
                "Dos pulsaciones de una misma tecla separadas por otras.",
                "Two presses of one key with others in between.",
            ],
        ),
        SfsOther(between) => (
            writer.pick(
                format!("SFS a {between}: mismo dedo, otra tecla, con {between} en medio"),
                format!("SFS at {between}: same finger, other key, {between} in between"),
            ),
            [
                "Dos teclas distintas de un mismo dedo, con otras pulsaciones en medio.",
                "Two different keys of one finger with other presses in between.",
            ],
        ),
        Alternation => (
            writer
                .pick("ALT: cambio de mano", "ALT: hands alternate")
                .to_owned(),
            [
                "Parejas seguidas en que la segunda pulsación es de la otra mano.",
                "Consecutive pairs where the second press is by the other hand.",
            ],
        ),
        SameHand => (
            writer
                .pick("Misma mano dos veces", "Same hand twice")
                .to_owned(),
            [
                "Parejas seguidas pulsadas con una misma mano.",
                "Consecutive pairs pressed by one hand.",
            ],
        ),
        Inward2 => (
            writer
                .pick("Roll de dos hacia dentro", "Two-key inward roll")
                .to_owned(),
            [
                "Pulsaciones seguidas de una mano que van del meñique hacia el pulgar.",
                "Consecutive presses of one hand moving from the pinky towards the thumb.",
            ],
        ),
        Outward2 => (
            writer
                .pick("Roll de dos hacia fuera", "Two-key outward roll")
                .to_owned(),
            [
                "Pulsaciones seguidas de una mano que van del pulgar hacia el meñique.",
                "Consecutive presses of one hand moving from the thumb towards the pinky.",
            ],
        ),
        InwardThumb2 => (
            writer
                .pick(
                    "Roll de dos hacia dentro, con pulgar",
                    "Two-key inward roll, with a thumb",
                )
                .to_owned(),
            [
                "Los rolls anteriores en que interviene un pulgar; ya están contados en ellos.",
                "The rolls above that involve a thumb; they are already counted there.",
            ],
        ),
        OutwardThumb2 => (
            writer
                .pick(
                    "Roll de dos hacia fuera, con pulgar",
                    "Two-key outward roll, with a thumb",
                )
                .to_owned(),
            [
                "Los rolls anteriores en que interviene un pulgar; ya están contados en ellos.",
                "The rolls above that involve a thumb; they are already counted there.",
            ],
        ),
        Inward3 => (
            writer
                .pick("Roll de tres hacia dentro", "Three-key inward roll")
                .to_owned(),
            [
                "Pulsaciones seguidas de una mano que van del meñique hacia el pulgar.",
                "Consecutive presses of one hand moving from the pinky towards the thumb.",
            ],
        ),
        Outward3 => (
            writer
                .pick("Roll de tres hacia fuera", "Three-key outward roll")
                .to_owned(),
            [
                "Pulsaciones seguidas de una mano que van del pulgar hacia el meñique.",
                "Consecutive presses of one hand moving from the thumb towards the pinky.",
            ],
        ),
        InwardThumb3 => (
            writer
                .pick(
                    "Roll de tres hacia dentro, con pulgar",
                    "Three-key inward roll, with a thumb",
                )
                .to_owned(),
            [
                "Los rolls anteriores en que interviene un pulgar; ya están contados en ellos.",
                "The rolls above that involve a thumb; they are already counted there.",
            ],
        ),
        OutwardThumb3 => (
            writer
                .pick(
                    "Roll de tres hacia fuera, con pulgar",
                    "Three-key outward roll, with a thumb",
                )
                .to_owned(),
            [
                "Los rolls anteriores en que interviene un pulgar; ya están contados en ellos.",
                "The rolls above that involve a thumb; they are already counted there.",
            ],
        ),
        Redirect => (
            writer
                .pick(
                    "Redirect: una mano cambia de sentido",
                    "Redirect: one hand turns back",
                )
                .to_owned(),
            [
                "Tres pulsaciones de una mano que van en un sentido y vuelven.",
                "Three presses of one hand that go one way and come back.",
            ],
        ),
        RedirectThumb => (
            writer
                .pick("Redirect con pulgar", "Redirect with a thumb")
                .to_owned(),
            [
                "Los redirects en que interviene un pulgar; ya están contados en ellos.",
                "The redirects that involve a thumb; they are already counted there.",
            ],
        ),
        WeakRedirect => (
            writer
                .pick(
                    "Redirect débil: sin índice ni pulgar",
                    "Weak redirect: no index or thumb",
                )
                .to_owned(),
            [
                "Los redirects sin índice ni pulgar.",
                "The redirects without an index finger or a thumb.",
            ],
        ),
        FullAlternation => (
            writer
                .pick("Alternación completa", "Full alternation")
                .to_owned(),
            [
                "Tres pulsaciones que cambian de mano cada vez.",
                "Three presses that switch hands every time.",
            ],
        ),
        TwoThenSwitch => (
            writer.pick("Dos y cambio", "Two, then switch").to_owned(),
            [
                "Dos pulsaciones de una mano y la tercera de la otra.",
                "Two presses of one hand and the third of the other.",
            ],
        ),
        SwitchThenTwo => (
            writer.pick("Cambio y dos", "Switch, then two").to_owned(),
            [
                "Una pulsación de una mano y dos de la otra.",
                "One press of one hand and two of the other.",
            ],
        ),
        OneHand => (
            writer
                .pick("Tres con una mano", "Three with one hand")
                .to_owned(),
            [
                "Tres pulsaciones de una misma mano.",
                "Three presses of one hand.",
            ],
        ),
        CommunityRollIn => (
            writer
                .pick(
                    "Comunidad: roll con cambio de mano, hacia dentro",
                    "Community: roll with a hand switch, inwards",
                )
                .to_owned(),
            [
                "Dos dedos seguidos de una mano hacia dentro y una pulsación de la otra, \
                 antes o después (community.roll_in).",
                "Two fingers of one hand in a row moving inwards, and one press of the \
                 other hand before or after (community.roll_in).",
            ],
        ),
        CommunityRollOut => (
            writer
                .pick(
                    "Comunidad: roll con cambio de mano, hacia fuera",
                    "Community: roll with a hand switch, outwards",
                )
                .to_owned(),
            [
                "Como la anterior, hacia fuera (community.roll_out).",
                "Like the one above, moving outwards (community.roll_out).",
            ],
        ),
        CommunityOnehandIn => (
            writer
                .pick(
                    "Comunidad: tres con una mano, hacia dentro",
                    "Community: three with one hand, inwards",
                )
                .to_owned(),
            [
                "Es el roll de tres hacia dentro, con el nombre de otros analizadores \
                 (community.onehand_in).",
                "The three-key inward roll, under the name other analyzers use \
                 (community.onehand_in).",
            ],
        ),
        CommunityOnehandOut => (
            writer
                .pick(
                    "Comunidad: tres con una mano, hacia fuera",
                    "Community: three with one hand, outwards",
                )
                .to_owned(),
            [
                "Es el roll de tres hacia fuera, con el nombre de otros analizadores \
                 (community.onehand_out).",
                "The three-key outward roll, under the name other analyzers use \
                 (community.onehand_out).",
            ],
        ),
        CommunityAlternate => (
            writer
                .pick(
                    "Comunidad: alternancia de tres",
                    "Community: three-key alternation",
                )
                .to_owned(),
            [
                "Es la alternación completa, con el nombre de otros analizadores \
                 (community.alternate).",
                "Full alternation, under the name other analyzers use (community.alternate).",
            ],
        ),
        CommunityRedirect => (
            writer
                .pick("Comunidad: redirect", "Community: redirect")
                .to_owned(),
            [
                "Es el redirect, con el nombre de otros analizadores (community.redirect).",
                "The redirect, under the name other analyzers use (community.redirect).",
            ],
        ),
        CommunityBadRedirect => (
            writer
                .pick("Comunidad: redirect malo", "Community: bad redirect")
                .to_owned(),
            [
                "Es el redirect débil, con el nombre de otros analizadores \
                 (community.bad_redirect).",
                "The weak redirect, under the name other analyzers use \
                 (community.bad_redirect).",
            ],
        ),
    };
    (name, writer.pick(es, en).to_owned())
}

/// La causa en claro.
pub fn reason(writer: Writer, why: Unreachable) -> String {
    let [es, en] = match why {
        Unreachable::NotOnKeyboard => ["no está en el teclado", "not on the keyboard"],
        Unreachable::NoFinger => ["en una tecla sin dedo", "on a key with no finger"],
        Unreachable::IdleLayer => [
            "en una capa que nada activa",
            "on a layer nothing activates",
        ],
        Unreachable::NoModifier => ["falta Shift o AltGr", "no Shift or AltGr key"],
        Unreachable::FingerClash => ["los dedos chocan", "the fingers clash"],
        Unreachable::ChosenKey => ["por --key", "because of --key"],
    };
    writer.pick(es, en).to_owned()
}

/// El Shift preferido, en palabras.
pub(super) fn shift_name(writer: Writer, shift: ShiftHand) -> &'static str {
    match shift {
        ShiftHand::Opposite => writer.pick("la mano contraria", "the opposite hand"),
        ShiftHand::Left => writer.pick("la izquierda", "the left hand"),
        ShiftHand::Right => writer.pick("la derecha", "the right hand"),
    }
}
