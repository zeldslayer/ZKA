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
    analyze, Amount, Analysis, Frequencies, Options, Scope, ShiftHand, Thumbs,
};
use zka_core::import::{extract, EncodingChoice, InvalidPolicy};
use zka_core::keyboard::{Keyboard, Level, Slot};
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

    let sites = |found: &Analysis| {
        let mut all = Map::new();
        let layers = keyboard.layers();
        let layers = std::iter::once(None).chain(layers.into_iter().map(Some));
        for layer in layers {
            for level in Level::ALL {
                let mut own = Map::new();
                for key in keyboard.keys() {
                    match found.key_in(&key.id, Slot { layer, level }) {
                        Some(n) => own.insert(key.id.clone(), number(n)),
                        None => return Value::Null,
                    };
                }
                all.insert(format!("{}/{}", layer.unwrap_or(""), level.name()), Value::Object(own));
            }
        }
        Value::Object(all)
    };
    println!("{}", json!({"own": sites(&found), "other": found.other_thumb().map_or(Value::Null, sites)}));
    Ok(())
}

fn number(amount: Amount) -> Value {
    match amount.count() {
        Some(count) => json!(u64::try_from(count).ok()),
        None => json!(amount.value()),
    }
}

