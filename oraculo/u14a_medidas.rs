//! Analiza un texto con un teclado y escribe los sucesos y sus denominadores en
//! JSON, para comparar con un oráculo:
//! `cargo run --example evaluar -- TECLADO.json TEXTO.txt [scope=alphabetic]
//! [thumbs=exclude] [shift=left|right] [caps]`
//!
//! El archivo de texto es un documento. Se cuentan n1, n2, n3 y s1 a s3. Lo que
//! no está disponible va como `null`. No es parte del producto.

use std::fs::File;
use std::num::NonZeroUsize;

use serde_json::{json, Map, Value};
use zka_core::corpus::{process, Document, Profile};
use zka_core::evaluation::{
    analyze, Amount, Fraction, Frequencies, LsbThreshold, Metric, Options, Scope, ShiftHand, Thumbs,
};
use zka_core::import::{extract, EncodingChoice, InvalidPolicy};
use zka_core::keyboard::{Finger, Keyboard};
use zka_core::statistics::{count, Family};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let (Some(keyboard), Some(text)) = (arguments.next(), arguments.next()) else {
        return Err(
            "uso: evaluar TECLADO.json TEXTO.txt [scope=] [thumbs=] [shift=] [caps]".into(),
        );
    };
    let mut options = Options::default();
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
            _ if argument.starts_with("lsb=") => {
                let u: f64 = argument[4..].parse()?;
                options.lsb = LsbThreshold::from_hundredths((u * 100.0).round() as u32).ok_or("lsb")?;
            }
            _ => return Err(format!("opción desconocida: {argument}").into()),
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
    let counts = count(&process(&[document], &Profile::default()), &families)?;
    let found = analyze(&keyboard, &Frequencies::from_counts(&counts), &options)?;

    let finger = |own: &Finger| own.code().to_owned();
    let mean = |l: Option<zka_core::evaluation::Length>| json!(l.and_then(|l| l.mean()));
    let travel = found.travel();
    let by: Map<String, Value> = Finger::ALL
        .iter()
        .enumerate()
        .map(|(at, own)| (finger(own), mean(travel.map(|t| t.fingers[at]))))
        .collect();
    let rows = found.rows().map(|r| {
        [r.two_up, r.one_up, r.home, r.one_down, r.two_down, r.thumbs].map(|f| number(f.part))
    });
    let heavy = |metric| {
        found.heaviest(metric).map(|all| {
            all.iter()
                .map(|p| json!([p.keys[0], p.keys[1], number(p.share.part)]))
                .collect::<Vec<_>>()
        })
    };
    let missing: Vec<String> = found.unrested().iter().map(finger).collect();
    println!(
        "{}",
        json!({
            "faltan": missing, "total": mean(travel.map(|t| t.total)),
            "sin": mean(travel.map(|t| t.without_thumbs)), "dedo": by,
            "alcance": mean(found.reach()), "filas": rows,
            "lsb": pair(found.metric(Metric::Lsb)), "una": pair(found.metric(Metric::ScissorsOne)),
            "dos": pair(found.metric(Metric::ScissorsTwo)),
            "una_larga": pair(found.metric(Metric::ScissorsOneMiddleDown)),
            "dos_larga": pair(found.metric(Metric::ScissorsTwoMiddleDown)),
            "pares": {"lsb": heavy(Metric::Lsb), "dos": heavy(Metric::ScissorsTwo)},
        })
    );
    Ok(())
}

fn number(amount: Amount) -> Value {
    match amount.count() {
        Some(count) => json!(u64::try_from(count).ok()),
        None => json!(amount.value()),
    }
}

fn pair(fraction: Option<Fraction>) -> Value {
    fraction.map_or(Value::Null, |f| json!([number(f.part), number(f.whole)]))
}

