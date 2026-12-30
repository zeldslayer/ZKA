//! El esfuerzo de un texto con un teclado y un perfil, en JSON, para comparar
//! con un oráculo:
//! `cargo run --example esfuerzo -- TECLADO.json TEXTO.txt PERFIL
//! [scope=alphabetic] [thumbs=exclude] [shift=left|right] [caps] [lsb=1.25]`
//!
//! El perfil es el id de uno de fábrica o la ruta de su archivo. Las cifras van
//! por grafema escrito; lo que no está disponible, como `null`. No es parte del
//! producto.

use std::fs::File;
use std::num::NonZeroUsize;

use serde_json::{json, Map, Value};
use zka_core::corpus::{process, Document, Profile as Processing};
use zka_core::effort::{Factory, Profile};
use zka_core::evaluation::{
    analyze, key_effort, Cost, Frequencies, LsbThreshold, Options, PairKind, Scope, ShiftHand,
    Thumbs,
};
use zka_core::import::{extract, EncodingChoice, InvalidPolicy};
use zka_core::keyboard::{Finger, Keyboard};
use zka_core::statistics::{count, Family};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let (Some(keyboard), Some(text), Some(profile)) =
        (arguments.next(), arguments.next(), arguments.next())
    else {
        return Err(
            "uso: esfuerzo TECLADO.json TEXTO.txt PERFIL [scope=] [thumbs=] [shift=] [caps] [lsb=]"
                .into(),
        );
    };
    let profile = match Factory::from_id(&profile) {
        Some(factory) => Profile::factory(factory),
        None => Profile::from_json(&std::fs::read(&profile)?)
            .map_err(|error| format!("perfil: {error:?}"))?,
    };
    let mut options = Options {
        effort: profile.clone(),
        ..Options::default()
    };
    for argument in arguments {
        match argument.as_str() {
            "scope=text" => options.scope = Scope::Text,
            "scope=alphabetic" => options.scope = Scope::Alphabetic,
            "thumbs=include" => options.thumbs = Thumbs::Include,
            "thumbs=exclude" => options.thumbs = Thumbs::Exclude,
            "shift=opposite" => options.shift = ShiftHand::Opposite,
            "shift=left" => options.shift = ShiftHand::Left,
            "shift=right" => options.shift = ShiftHand::Right,
            "caps" => options.caps_lock = true,
            other => {
                // En `u`, con dos decimales como mucho.
                let threshold = other
                    .strip_prefix("lsb=")
                    .and_then(|value| value.parse::<f64>().ok())
                    .and_then(
                        |value| LsbThreshold::from_hundredths((value * 100.0).round() as u32),
                    );
                options.lsb = threshold.ok_or_else(|| format!("opción desconocida: {other}"))?;
            }
        }
    }
    let keyboard = Keyboard::from_json(&std::fs::read(keyboard)?)
        .map_err(|error| format!("teclado: {error:?}"))?;
    let import = zka_core::import::Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Reject,
        max_text_bytes: usize::MAX,
    };
    let document = Document::from_segments(extract(File::open(text)?, &import)?.segments);
    let skip = |d| Family::Skipgrams(NonZeroUsize::new(d).expect("positivo"));
    let families = [
        Family::Unigrams,
        Family::Bigrams,
        Family::Trigrams,
        skip(1),
        skip(2),
        skip(3),
    ];
    let counts = count(&process(&[document], &Processing::default()), &families)?;
    let found = analyze(&keyboard, &Frequencies::from_counts(&counts), &options)?;

    let mean = |cost: Option<Cost>| cost.and_then(Cost::mean);
    let effort = found.effort();
    let fingers = effort.map(|effort| {
        let fingers = Finger::ALL.map(|finger| {
            let cost = effort.fingers[finger as usize];
            (finger.code().to_owned(), json!(cost.mean()))
        });
        fingers.into_iter().collect::<Map<_, _>>()
    });
    let kinds = effort.and_then(|effort| effort.kinds).map(|kinds| {
        let named = PairKind::ALL.into_iter().zip(kinds).map(|(kind, cost)| {
            let name = match kind {
                PairKind::SameFinger => "same_finger",
                PairKind::PinkyRing => "pinky_ring",
                PairKind::RingMiddle => "ring_middle",
                PairKind::MiddleIndex => "middle_index",
                PairKind::Lsb => "lsb",
            };
            (name.to_owned(), json!(cost.mean()))
        });
        named.collect::<Map<_, _>>()
    });
    let heaviest = found.effort_heaviest().map(|pairs| {
        let pairs = pairs.into_iter();
        let written = pairs.map(|pair| json!([pair.keys[0], pair.keys[1], pair.cost.mean()]));
        written.collect::<Vec<Value>>()
    });
    let key: Map<String, Value> = keyboard
        .keys()
        .iter()
        .map(|key| {
            let found = key_effort(&keyboard, &profile, &key.id);
            (key.id.clone(), json!(found))
        })
        .collect();
    let unrested: Vec<&str> = found
        .unrested()
        .iter()
        .map(|finger| finger.code())
        .collect();
    println!(
        "{}",
        json!({
            "unrested": unrested,
            "total": mean(effort.and_then(|effort| effort.total)),
            "keys": mean(effort.map(|effort| effort.keys)),
            "pairs": mean(effort.and_then(|effort| effort.pairs)),
            "fingers": fingers,
            "kinds": kinds,
            "heaviest": heaviest,
            "key": key,
        })
    );
    Ok(())
}
