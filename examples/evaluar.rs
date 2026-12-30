//! Analiza un texto con un teclado y escribe los sucesos y sus denominadores en
//! JSON, para comparar con un oráculo:
//! `cargo run --example evaluar -- TECLADO.json TEXTO.txt [scope=alphabetic]
//! [thumbs=exclude] [shift=left|right] [caps]`
//!
//! El archivo de texto es un documento. Se cuentan n1, n2, n3 y s1 a s3. Lo que
//! no está disponible va como `null`. En `by_thumb`, si se pulsan teclas que
//! comparten los pulgares, `split` (`halves`, `left` o `right`) y los dos
//! escenarios, con los medios como decimales. No es parte del producto.

use std::fs::File;
use std::num::NonZeroUsize;

use serde_json::{json, Map, Value};
use zka_core::corpus::{process, Document, Profile};
use zka_core::evaluation::{
    analyze, Amount, Analysis, Fraction, Frequencies, Metric, Options, Scope, ShiftHand, Split,
    Thumbs,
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

    let mut all = figures(&keyboard, &found);
    let by_thumb = found.by_thumb().map(|by_thumb| {
        let split = match by_thumb.split() {
            Split::Halves => "halves",
            Split::Left => "left",
            Split::Right => "right",
        };
        json!({
            "split": split,
            "left": figures(&keyboard, by_thumb.left()),
            "right": figures(&keyboard, by_thumb.right()),
        })
    });
    all.insert("by_thumb".into(), json!(by_thumb));
    println!("{}", Value::Object(all));
    Ok(())
}

fn number(amount: Amount) -> Value {
    match amount.count() {
        Some(count) => json!(u64::try_from(count).ok()),
        None => json!(amount.value()),
    }
}

fn optional(amount: Option<Amount>) -> Value {
    amount.map_or(Value::Null, number)
}

fn pair(fraction: Option<Fraction>) -> Value {
    fraction.map_or(Value::Null, |f| json!([number(f.part), number(f.whole)]))
}

fn figures(keyboard: &Keyboard, found: &Analysis) -> Map<String, Value> {
    use Metric::*;
    let mut all = Map::new();
    let metrics = [
        ("sfb", Sfb),
        ("skb", Skb),
        ("sfs1_same", SfsSame(1)),
        ("sfs1_other", SfsOther(1)),
        ("alt", Alternation),
        ("same_hand", SameHand),
        ("in2", Inward2),
        ("out2", Outward2),
        ("in2_thumb", InwardThumb2),
        ("out2_thumb", OutwardThumb2),
        ("in3", Inward3),
        ("out3", Outward3),
        ("in3_thumb", InwardThumb3),
        ("out3_thumb", OutwardThumb3),
        ("redirect", Redirect),
        ("redirect_thumb", RedirectThumb),
        ("weak_redirect", WeakRedirect),
        ("alternate3", FullAlternation),
        ("two_one", TwoThenSwitch),
        ("one_two", SwitchThenTwo),
        ("one_hand", OneHand),
        ("community_in", CommunityRollIn),
        ("community_out", CommunityRollOut),
    ];
    for (name, metric) in metrics {
        all.insert(name.into(), pair(found.metric(metric)));
    }
    for distance in [2, 3] {
        let same = found.metric(SfsSame(distance));
        let other = found.metric(SfsOther(distance));
        let triple = same.zip(other).map_or(Value::Null, |(same, other)| {
            json!([number(same.part), number(other.part), number(same.whole)])
        });
        all.insert(format!("sfs{distance}"), triple);
    }
    let activations = found.activations();
    let object = |entries: Option<Map<String, Value>>| entries.map_or(Value::Null, Value::Object);
    let fingers = activations.map(|_| {
        let finger = |f: Finger| Some((f.code().to_owned(), number(found.finger(f)?.part)));
        Finger::ALL.into_iter().filter_map(finger).collect()
    });
    all.insert("fingers".into(), object(fingers));
    let keys = activations.map(|_| {
        let ids = keyboard.keys().iter().map(|key| key.id.clone());
        ids.filter_map(|id| {
            let presses = found.key(&id).filter(|p| !p.is_zero())?;
            Some((id, number(presses)))
        })
        .collect()
    });
    all.insert("keys".into(), object(keys));
    let missing = found.missing().map(|missing| {
        let entries = missing.iter().map(|(g, n)| (g.clone(), number(*n)));
        entries.collect()
    });
    all.insert("missing".into(), object(missing));
    all.insert("activations".into(), optional(activations));
    all.insert("graphemes".into(), optional(found.graphemes()));
    all.insert("required".into(), optional(found.required()));
    all.insert("fallbacks".into(), optional(found.fallbacks()));
    let unique = found.unique().map_or(Value::Null, |(a, b)| json!([a, b]));
    all.insert("unique".into(), unique);
    let capitals = found.capitals();
    let capitals = [capitals.total, capitals.in_runs, capitals.runs].map(optional);
    all.insert("capitals".into(), json!(capitals));
    all
}
