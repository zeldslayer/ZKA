//! `stats`: patrones de un objetivo.

use std::io::Write;

use zka_core::statistics::Family;

use zka_core::store::StoreError;

use crate::args::Args;
use crate::fail::Failure;
use crate::number::{Format, Value};
use crate::project::Project;
use crate::table;
use crate::target::Target;
use crate::text::Lang;

fn format(args: &Args, lang: Lang) -> Result<Format, Failure> {
    let invalid = |name| {
        let what = lang.pick("valor no válido de", "invalid value of");
        Failure::usage(format!("{what} {name}"))
    };
    let decimals = match args.value("--decimals") {
        None => 8,
        Some(value) => value
            .to_str()
            .and_then(|value| value.parse().ok())
            .filter(|decimals| *decimals <= 8)
            .ok_or_else(|| invalid("--decimals"))?,
    };
    let separator = match args.value("--decimal-separator").map(|v| v.to_str()) {
        None => lang.pick(',', '.'),
        Some(Some("comma")) => ',',
        Some(Some("point")) => '.',
        Some(_) => return Err(invalid("--decimal-separator")),
    };
    Ok(Format {
        decimals,
        separator,
    })
}

pub fn show(project: &Project, target: &str, args: &Args, lang: Lang) -> Result<(), Failure> {
    let mut format = format(args, lang)?;
    let name = args
        .value("--family")
        .and_then(|f| f.to_str())
        .unwrap_or("n1");
    let family = match name {
        "n2" => Family::Bigrams,
        "s1" => Family::Skipgrams(std::num::NonZeroUsize::MIN),
        _ => Family::Unigrams,
    };
    let store = project.open()?;
    let wanted = Target::parse(target.strip_prefix("corpus:").unwrap_or(target));
    let entries = store.list()?;
    let found = wanted.pick(&entries, |e| (&e.corpus, e.version));
    let entry = found.ok_or(StoreError::UnknownProfile)?;
    let profile = store.load(&entry.corpus, entry.version)?;
    let target = format!("{}@{}", entry.corpus, entry.version);
    let counts = profile.counts();
    let counted = counts.family(family).expect("se contó");
    let mut patterns: Vec<_> = counted.patterns().iter().collect();
    patterns.sort_by(|one, other| other.1.cmp(one.1).then(one.0.cmp(other.0)));
    let plain = args.flag("--plain");
    if plain {
        format.separator = '.';
    }
    let windows = counted.windows();
    let percent = |count: u64, total: u64| format.percent(Value::Exact(count.into(), total.into()));
    let header: Vec<&str> = if plain {
        vec![
            "family",
            "pattern",
            "count",
            "windows",
            "share_percent",
            "per_100_graphemes",
        ]
    } else {
        lang.pick(
            vec!["patrón", "conteo", "%", "por 100 grafemas"],
            vec!["pattern", "count", "%", "per 100 graphemes"],
        )
    };
    let mut rows = vec![header.into_iter().map(str::to_owned).collect::<Vec<_>>()];
    for &(pattern, &count) in &patterns {
        let share = percent(count, windows);
        let per_100 = percent(count, counts.graphemes());
        rows.push(if plain {
            vec![
                name.to_owned(),
                pattern.join(" "),
                count.to_string(),
                windows.to_string(),
                share,
                per_100,
            ]
        } else {
            vec![pattern.concat(), count.to_string(), share, per_100]
        });
    }
    let mut out = std::io::stdout().lock();
    if plain {
        table::tabbed(&mut out, &rows)?;
    } else {
        let distinct = patterns.len();
        let title = lang.pick(
            format!("{target} · {name} · ventanas {windows} · patrones distintos {distinct}"),
            format!("{target} · {name} · windows {windows} · distinct patterns {distinct}"),
        );
        writeln!(out, "{title}")?;
        table::aligned(&mut out, &rows)?;
    }
    Ok(())
}
