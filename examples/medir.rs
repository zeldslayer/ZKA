//! Mide el análisis de archivos:
//! `cargo run --release --example medir -- [--completo | --lineas] [--particiones K]
//! [--guardar ALMACÉN] ARCHIVO...`
//!
//! `--completo` usa la referencia de U1, con todo el texto en memoria, para comparar.
//! `--lineas` construye un perfil en el que cada línea es un documento.
//! `--guardar` publica el perfil en ese almacén, que crea si hace falta, y lo
//! vuelve a cargar. `--particiones` fija K. Cualquiera de los dos construye un
//! perfil, de archivos si no se pide `--lineas`.

use std::ffi::OsString;
use std::fs::File;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::Instant;

use zka_core::corpus::{process, Document, Profile};
use zka_core::import::{analyze, extract, EncodingChoice, InvalidPolicy, Limits, Options};
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder, Source};
use zka_core::statistics::{count, Family};
use zka_core::store::Store;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `args_os`: una ruta no tiene por qué ser Unicode.
    let mut arguments = std::env::args_os().skip(1);
    let (mut flags, mut paths) = (Vec::<OsString>::new(), Vec::new());
    let (mut store, mut partitions) = (None, None);
    while let Some(argument) = arguments.next() {
        let mut value = || arguments.next().ok_or("falta el valor de una opción");
        if argument == "--guardar" {
            store = Some(PathBuf::from(value()?));
        } else if argument == "--particiones" {
            let count = value()?.to_str().and_then(|k| k.parse().ok());
            let count = count.and_then(PartitionCount::new);
            partitions = Some(count.ok_or("K va de 1 a 65536")?);
        } else if argument == "--completo" || argument == "--lineas" {
            flags.push(argument);
        } else {
            paths.push(argument);
        }
    }
    let lines = flags.iter().any(|flag| flag == "--lineas");
    let as_profile = lines || store.is_some() || partitions.is_some();
    let mut built = None;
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
    let counts = if as_profile {
        let configuration = Configuration {
            processing: Profile::default(),
            families: families.to_vec(),
        };
        let partitions = partitions.unwrap_or_default();
        let mut builder = ProfileBuilder::new(configuration, partitions, limits);
        for path in &paths {
            let added = if lines {
                builder.add_lines(File::open(path)?, options)
            } else {
                let open = || File::open(path);
                builder.add_file(Source { open, options })
            };
            builder = added.map_err(|error| format!("{path:?}: {error}"))?;
        }
        let profile = builder.finish();
        println!(
            "documentos {}  líneas vacías {}",
            profile.documents(),
            profile.origins().empty_lines
        );
        let counts = profile.counts().clone();
        built = Some(profile);
        counts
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
    print_peak("contar");
    drop(counts);
    // Al final: calcular los pliegues ocupa memoria que ensuciaría las medidas.
    if let Some(profile) = built {
        let profile = match store {
            Some(path) => save_and_load(&path, profile)?,
            None => profile,
        };
        print_partitions(&profile);
    }
    Ok(())
}

/// Ocupación, concentración y grafemas por partición ocupada y por pliegue.
fn print_partitions(profile: &CorpusProfile) {
    let partitions = profile.partition_count().get();
    let mut sizes: Vec<u64> = (0..partitions)
        .filter_map(|index| profile.partition(index))
        .map(|summary| summary.graphemes)
        .filter(|graphemes| *graphemes > 0)
        .collect();
    sizes.sort_unstable();
    println!(
        "ocupadas {} de {partitions}  concentración {:?}",
        profile.occupied_partitions(),
        profile.concentration()
    );
    print_sizes("partición", &sizes);
    // Diez pliegues, o uno por partición si hay menos.
    let folds = profile.folds(partitions.min(10)).unwrap_or_default();
    let mut sizes: Vec<u64> = folds.iter().map(|fold| fold.summary.graphemes).collect();
    sizes.sort_unstable();
    print_sizes("pliegue", &sizes);
}

/// Mínimo, mediana y máximo de unos tamaños ya ordenados.
fn print_sizes(name: &str, sizes: &[u64]) {
    if let (Some(min), Some(max)) = (sizes.first(), sizes.last()) {
        let median = sizes[sizes.len() / 2];
        println!("grafemas por {name}  mín {min}  mediana {median}  máx {max}");
    }
}

/// Publica, suelta el perfil y lo vuelve a cargar, con tiempos y memoria.
fn save_and_load(
    path: &Path,
    profile: CorpusProfile,
) -> Result<CorpusProfile, Box<dyn std::error::Error>> {
    let mut store = if path.exists() {
        Store::open(path)?
    } else {
        Store::create(path)?
    };
    reset_peak();
    let start = Instant::now();
    let version = store.publish("medida", &profile)?;
    println!("publicar  segundos {:.2}", start.elapsed().as_secs_f64());
    print_peak("publicar");
    println!("disco {} bytes", std::fs::metadata(path)?.len());
    drop(profile);
    reset_peak();
    let start = Instant::now();
    let loaded = store.load("medida", version)?;
    println!("cargar  segundos {:.2}", start.elapsed().as_secs_f64());
    print_peak("cargar");
    println!("documentos cargados {}", loaded.documents());
    Ok(loaded)
}

/// Solo Linux: memoria máxima residente del proceso desde el último reinicio.
fn print_peak(phase: &str) {
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        status
            .lines()
            .filter(|line| line.starts_with("VmHWM"))
            .for_each(|line| println!("{phase}  {line}"));
    }
}

/// Pide al núcleo que el máximo vuelva a ser la memoria actual.
fn reset_peak() {
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}
