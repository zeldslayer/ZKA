//! Mide el análisis de archivos:
//! `cargo run --release --example medir -- [--completo | --lineas] ARCHIVO...`
//!
//! `--completo` usa la referencia de U1, con todo el texto en memoria, para comparar.
//! `--lineas` construye un perfil en el que cada línea es un documento.

use std::fs::File;
use std::num::NonZeroUsize;
use std::time::Instant;

use zka_core::corpus::{process, Document, Profile};
use zka_core::import::{analyze, extract, EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::{count, Family};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `args_os`: una ruta no tiene por qué ser Unicode.
    let (flags, paths): (Vec<_>, Vec<_>) = std::env::args_os()
        .skip(1)
        .partition(|a| a == "--completo" || a == "--lineas");
    let options = Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Reject,
        max_text_bytes: usize::MAX,
    };
    let limits = Limits {
        max_grapheme_bytes: 1 << 16,
        max_entries: 10_000_000,
    };
    let skip = |d| Family::Skipgrams(NonZeroUsize::new(d).expect("positivo"));
    let families = [
        Family::Unigrams,
        Family::Bigrams,
        Family::Trigrams,
        skip(1),
        skip(2),
        skip(3),
    ];
    let start = Instant::now();
    let counts = if flags.iter().any(|flag| flag == "--lineas") {
        let configuration = Configuration {
            processing: Profile::default(),
            families: families.to_vec(),
        };
        let mut builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
        for path in &paths {
            builder = builder
                .add_lines(File::open(path)?, options)
                .map_err(|error| format!("{path:?}: {error}"))?;
        }
        let profile = builder.finish();
        println!(
            "documentos {}  líneas vacías {}",
            profile.documents(),
            profile.origins().empty_lines
        );
        profile.counts().clone()
    } else if flags.is_empty() {
        let sources = paths
            .iter()
            .map(|path| Ok((File::open(path)?, options)))
            .collect::<std::io::Result<Vec<_>>>()?;
        analyze(sources, &Profile::default(), &families, &limits)
            .map_err(|error| format!("{:?}: {}", paths[error.document], error.cause))?
            .counts
    } else {
        let documents = paths
            .iter()
            .map(|path| {
                Ok(Document::from_segments(
                    extract(File::open(path)?, &options)?.segments,
                ))
            })
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
        count(&process(&documents, &Profile::default()), &families)?
    };
    let seconds = start.elapsed().as_secs_f64();
    let patterns: usize = families
        .iter()
        .filter_map(|family| counts.family(*family))
        .map(|family| family.patterns().len())
        .sum();
    println!(
        "grafemas {}  patrones {patterns}  segundos {seconds:.2}  grafemas/s {:.0}",
        counts.graphemes(),
        counts.graphemes() as f64 / seconds
    );
    // Solo Linux: memoria máxima residente del proceso.
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        status
            .lines()
            .filter(|line| line.starts_with("VmHWM"))
            .for_each(|line| println!("{line}"));
    }
    Ok(())
}
