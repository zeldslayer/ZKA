//! `profile`: con qué se hizo un corpus o un compuesto.

use std::io::{self, Write};

use zka_core::composite::{Composite, Member};
use zka_core::external::{ExternalProfile, Values};
use zka_core::profile::{CorpusProfile, DocumentComparison, Uncertainty};
use zka_core::representativeness::Thresholds;

use crate::fail::Failure;
use crate::number::Format;
use crate::project::Project;
use crate::rules;
use crate::source::{self, Data, Source};
use crate::table;
use crate::text::{self, Lang};

pub fn show(project: &Project, target: &str, lang: Lang) -> Result<(), Failure> {
    let source = Source::load(project, target)?;
    let mut out = io::stdout().lock();
    match &source.data {
        Data::Corpus(profile) => corpus(&mut out, &source.label, profile, lang)?,
        Data::Composite(composite) => composed(&mut out, &source.label, composite, lang)?,
        Data::External(profile) => external(&mut out, &source.label, profile, lang)?,
    }
    Ok(())
}

fn corpus(
    out: &mut impl Write,
    label: &str,
    profile: &CorpusProfile,
    lang: Lang,
) -> io::Result<()> {
    let mut line =
        |es: &str, en: &str, value: String| writeln!(out, "{}: {value}", lang.pick(es, en));
    let (documents, unique) = (profile.documents(), profile.unique_documents());
    let distinct = lang.pick("distintos", "distinct");
    let origins = profile.origins();
    let observed = profile.observations();
    line("corpus", "corpus", label.to_owned())?;
    line(
        "documentos",
        "documents",
        format!("{documents} ({distinct}: {unique})"),
    )?;
    line(
        "grafemas",
        "graphemes",
        profile.counts().graphemes().to_string(),
    )?;
    let families: Vec<String> = profile
        .configuration()
        .families
        .iter()
        .filter_map(|family| {
            let windows = profile.counts().family(*family)?.windows();
            Some(format!("{} ({windows})", text::family(*family)))
        })
        .collect();
    line(
        "familias (ventanas)",
        "families (windows)",
        families.join(", "),
    )?;
    let rules = rules::describe(&profile.configuration().processing, lang);
    line("reglas", "rules", rules)?;
    let encodings: Vec<String> = observed
        .encodings
        .iter()
        .map(|(encoding, documents)| format!("{encoding} ({documents})"))
        .collect();
    line(
        "codificaciones (documentos)",
        "encodings (documents)",
        encodings.join(", "),
    )?;
    let (files, lines, texts) = (origins.files, origins.lines, origins.texts);
    line(
        "orígenes (documentos)",
        "origins (documents)",
        lang.pick(
            format!("archivos {files}, líneas {lines}, texto manual {texts}"),
            format!("files {files}, lines {lines}, typed text {texts}"),
        ),
    )?;
    line(
        "líneas vacías",
        "empty lines",
        origins.empty_lines.to_string(),
    )?;
    line(
        "fragmentos sustituidos",
        "replaced fragments",
        observed.replacements.to_string(),
    )?;
    let invisible: Vec<String> = observed
        .invisible
        .iter()
        .map(|(c, count)| format!("U+{:04X} ×{count}", u32::from(*c)))
        .collect();
    let none = lang.pick("ninguno", "none").to_owned();
    let invisible = Some(invisible.join(", ")).filter(|list| !list.is_empty());
    line(
        "caracteres invisibles",
        "invisible characters",
        invisible.unwrap_or(none),
    )?;
    let (occupied, partitions) = (profile.occupied_partitions(), profile.partition_count());
    let of = lang.pick("de", "of");
    line(
        "particiones (ocupadas de K)",
        "partitions (occupied of K)",
        format!("{occupied} {of} {}", partitions.get()),
    )?;
    line(
        "incertidumbre",
        "uncertainty",
        uncertainty(profile.uncertainty(), occupied, lang),
    )?;
    let kept = match profile.manifest() {
        Some(_) => lang.pick("conservadas", "kept"),
        None => lang.pick("retiradas", "removed"),
    };
    line(
        "huellas de documentos",
        "document fingerprints",
        kept.to_owned(),
    )?;
    let warning = lang.pick("aviso", "warning");
    for found in profile.warnings(&Thresholds::default()) {
        writeln!(out, "{warning}: {}", text::warning(&found, lang))?;
    }
    Ok(())
}

/// Lo que se sabe de una tabla ajena, y lo que no puede saberse.
fn external(
    out: &mut impl Write,
    label: &str,
    profile: &ExternalProfile,
    lang: Lang,
) -> io::Result<()> {
    let what = lang.pick("estadística externa", "external statistics");
    writeln!(out, "{what}: {label}")?;
    let not_given = || lang.pick("no se dio", "not given").to_owned();
    let source = profile.source().map_or_else(not_given, table::visible);
    writeln!(out, "{}: {source}", lang.pick("procedencia", "source"))?;
    let unknown = lang.pick("no disponible", "not available");
    for name in [
        lang.pick("documentos", "documents"),
        lang.pick("grafemas", "graphemes"),
        lang.pick("incertidumbre", "uncertainty"),
    ] {
        writeln!(out, "{name}: {unknown}")?;
    }
    let format = Format {
        decimals: 8,
        separator: lang.pick(',', '.'),
    };
    for table in profile.tables() {
        let (values, total) = match table.values() {
            Values::Counts { total } => (lang.pick("conteos", "counts"), total),
            Values::Percentages => (lang.pick("porcentajes", "percentages"), None),
        };
        let total = total.map_or_else(|| "—".to_owned(), |total| total.to_string());
        let complete = match table.complete() {
            true => lang.pick("sí", "yes"),
            false => "no",
        };
        let (family, rows) = (text::family(table.family()), table.len());
        let coverage = source::coverage(table, format, lang);
        let line = lang.pick(
            format!(
                "{family}: {values} · patrones {rows} · completa: {complete} · \
                 total: {total} · {coverage}"
            ),
            format!(
                "{family}: {values} · patterns {rows} · complete: {complete} · \
                 total: {total} · {coverage}"
            ),
        );
        writeln!(out, "{line}")?;
    }
    Ok(())
}

/// Qué se puede decir de la variación entre documentos.
pub fn uncertainty(found: Uncertainty, occupied: u32, lang: Lang) -> String {
    match found {
        Uncertainty::Unavailable => lang.pick(
            "no disponible: hacen falta dos particiones con texto, y un solo documento ocupa una",
            "unavailable: it takes two partitions with text, and a single document fills one",
        )
        .to_owned(),
        Uncertainty::Exploratory => lang.pick(
            format!("exploratoria: solo hay {occupied} particiones con texto, menos de 6"),
            format!("exploratory: only {occupied} partitions have text, fewer than 6"),
        ),
        Uncertainty::Available => lang.pick(
            format!("disponible: hay {occupied} particiones con texto"),
            format!("available: {occupied} partitions have text"),
        ),
    }
}

fn composed(
    out: &mut impl Write,
    label: &str,
    composite: &Composite,
    lang: Lang,
) -> io::Result<()> {
    let mode = match composite.counts() {
        Some(_) => lang.pick("suma", "sum"),
        None => lang.pick("mezcla", "mix"),
    };
    writeln!(
        out,
        "{}: {label} ({mode})",
        lang.pick("compuesto", "composite")
    )?;
    for member in composite.members() {
        let reference = text::reference(&member.component().reference);
        let (given, normalized) = weights(member, lang);
        let [weight, scaled] = lang.pick(["peso", "normalizado"], ["weight", "normalized"]);
        writeln!(out, "{reference}: {weight} {given}, {scaled} {normalized}")?;
    }
    let warning = lang.pick("aviso", "warning");
    for found in composite.warnings(&Thresholds::default()) {
        writeln!(out, "{warning}: {}", text::composite_warning(&found, lang))?;
    }
    Ok(())
}

/// El peso dado y el normalizado de un componente; `—` si no los hay.
pub fn weights(member: &Member, lang: Lang) -> (String, String) {
    let given = member.given().map(|w| text::weight(w, lang));
    let normalized = member.weight().map(|w| {
        let rounded = format!("{w:.8}");
        if w > 0.0 && rounded.bytes().all(|b| matches!(b, b'0' | b'.')) {
            "<0.00000001".to_owned()
        } else {
            rounded
        }
    });
    let normalized = normalized.map(|w| w.replace('.', lang.pick(",", ".")));
    let unknown = || "—".to_owned();
    (
        given.unwrap_or_else(unknown),
        normalized.unwrap_or_else(unknown),
    )
}

pub fn compare(project: &Project, names: (&str, &str), lang: Lang) -> Result<(), Failure> {
    let load = |written: &str| -> Result<CorpusProfile, Failure> {
        let (store, entry) = project.corpus(written)?;
        Ok(store.load(&entry.corpus, entry.version)?)
    };
    let (a, b) = (load(names.0)?, load(names.1)?);
    let documents = match b.compare_documents(&a) {
        DocumentComparison::Same => lang.pick("los mismos", "the same").to_owned(),
        DocumentComparison::Different { missing, added } => lang.pick(
            format!("distintos: solo en A {missing}, solo en B {added}"),
            format!("different: only in A {missing}, only in B {added}"),
        ),
        DocumentComparison::Unverifiable => lang
            .pick(
                "no verificable: alguno no conserva huellas",
                "unverifiable: one of them keeps no fingerprints",
            )
            .to_owned(),
    };
    let (first, second) = (a.configuration(), b.configuration());
    let differs = |same: bool, first: String, second: String| {
        if same {
            lang.pick("iguales", "the same").to_owned()
        } else {
            let what = lang.pick("distintas", "different");
            format!("{what}: A {first} · B {second}")
        }
    };
    let families = |families: &[_]| {
        let names: Vec<String> = families.iter().map(|f| text::family(*f)).collect();
        names.join(", ")
    };
    let rules = differs(
        first.processing == second.processing,
        rules::describe(&first.processing, lang),
        rules::describe(&second.processing, lang),
    );
    let counted = differs(
        first.families == second.families,
        families(&first.families),
        families(&second.families),
    );
    let (k_a, k_b) = (a.partition_count().get(), b.partition_count().get());
    let partitions = differs(k_a == k_b, k_a.to_string(), k_b.to_string());
    let mut out = io::stdout().lock();
    writeln!(out, "{}: {documents}", lang.pick("documentos", "documents"))?;
    writeln!(out, "{}: {rules}", lang.pick("reglas", "rules"))?;
    writeln!(out, "{}: {counted}", lang.pick("familias", "families"))?;
    let label = lang.pick("particiones (K)", "partitions (K)");
    Ok(writeln!(out, "{label}: {partitions}")?)
}
