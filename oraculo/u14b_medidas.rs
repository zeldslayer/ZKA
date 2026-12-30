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
    key_effort,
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
    let profile = arguments.next().ok_or("perfil")?;
    let mut options = Options::default();
    options.effort = zka_core::effort::Profile::from_json(&std::fs::read(profile)?).map_err(|e| format!("perfil: {e:?}"))?;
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

    let e = found.effort();
    let mean = |c: Option<zka_core::evaluation::Cost>| json!(c.and_then(|c| c.mean()));
    let by: Map<String, Value> = Finger::ALL.iter().enumerate()
        .map(|(at, own)| (own.code().to_owned(), mean(e.map(|e| e.fingers[at])))).collect();
    let names = ["same_finger", "pinky_ring", "ring_middle", "middle_index", "lsb"];
    let kinds: Map<String, Value> = names.iter().enumerate()
        .map(|(at, n)| ((*n).to_owned(), mean(e.and_then(|e| e.kinds).map(|k| k[at])))).collect();
    let heavy = found.effort_heaviest().map(|all| all.iter().map(|p| json!([p.keys[0], p.keys[1], p.cost.mean()])).collect::<Vec<_>>());
    let missing: Vec<&str> = found.unrested().iter().map(|f| f.code()).collect();
    let key: Map<String, Value> = keyboard.keys().iter().map(|k| (k.id.clone(), json!(key_effort(&keyboard, &options.effort, &k.id)))).collect();
    println!("{}", json!({"unrested": missing, "total": mean(e.and_then(|e| e.total)), "keys": mean(e.map(|e| e.keys)),
        "pairs": mean(e.and_then(|e| e.pairs)), "fingers": by, "kinds": kinds, "heaviest": heavy, "key": key}));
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

