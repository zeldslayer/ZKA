//! `stats`: patrones de un objetivo.

use std::io::Write;
use std::path::Path;

use zka_core::statistics::Family;
use zka_core::store::Store;

use crate::args::Args;
use crate::fail::Failure;

pub fn show(project: &Path, target: &str, args: &Args) -> Result<(), Failure> {
    let name = args
        .value("--family")
        .and_then(|f| f.to_str())
        .unwrap_or("n1");
    let family = match name {
        "n2" => Family::Bigrams,
        "s1" => Family::Skipgrams(std::num::NonZeroUsize::MIN),
        _ => Family::Unigrams,
    };
    let profile = Store::open(project)?.load(target, 1)?;
    let counts = profile.counts();
    let counted = counts.family(family).expect("se contó");
    let mut rows: Vec<_> = counted.patterns().iter().collect();
    rows.sort_by(|one, other| other.1.cmp(one.1).then(one.0.cmp(other.0)));
    let mut out = std::io::stdout().lock();
    writeln!(
        out,
        "family\tpattern\tcount\twindows\tshare_percent\tper_100_graphemes"
    )?;
    let percent = |count: u64, total: u64| format!("{:.8}", count as f64 * 100.0 / total as f64);
    for (pattern, &count) in rows {
        let windows = counted.windows();
        writeln!(
            out,
            "{name}\t{}\t{count}\t{windows}\t{}\t{}",
            pattern.join(" "),
            percent(count, windows),
            percent(count, counts.graphemes()),
        )?;
    }
    Ok(())
}
