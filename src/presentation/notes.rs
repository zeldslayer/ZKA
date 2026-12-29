//! Las frases de la estadística y de la importación que no citan opciones de la
//! consola.

use super::foreign::{cited, readable, reference};
use super::number::{Format, Value};
use super::Lang;
use crate::composite::Member;
use crate::corpus::ProfileError;
use crate::explore::{Data, NotCounted, Query, Source};
use crate::external::Table;
use crate::import::ImportError;
use crate::profile::{Observations, Uncertainty};
use crate::representativeness::{CompositeWarning, Warning};
use crate::statistics::{Family, Pattern};

/// Unas reglas de procesamiento que no valen.
pub fn rules_error(error: &ProfileError, lang: Lang) -> String {
    let (what, key) = match error {
        ProfileError::NotASingleGrapheme(key) => (
            lang.pick("la regla no es un solo grafema", "not a single grapheme"),
            key,
        ),
        ProfileError::ConflictingRules(key) => (
            lang.pick("reglas contradictorias para", "conflicting rules for"),
            key,
        ),
    };
    format!("{what}: \"{}\"", cited(key))
}

/// Lo que se dice de una versión recién guardada.
pub fn published(
    name: &str,
    version: u32,
    documents: Option<u64>,
    graphemes: Option<u64>,
    lang: Lang,
) -> String {
    let number = |n: Option<u64>| n.map_or("—".to_owned(), |n| n.to_string());
    let documents = number(documents);
    let graphemes = number(graphemes);
    let what = lang.pick(["documentos", "grafemas"], ["documents", "graphemes"]);
    let [first, second] = what;
    format!("{name}@{version} · {first}: {documents} · {second}: {graphemes}")
}

/// Se ha creado un proyecto; detrás va su ruta.
pub fn created(lang: Lang) -> &'static str {
    lang.pick("proyecto creado", "project created")
}

/// Se ha migrado un proyecto; detrás va su ruta.
pub fn migrated(lang: Lang) -> &'static str {
    lang.pick(
        "proyecto migrado al formato 3: se han añadido las tablas de \
         estadística externa, sin cambiar lo que había; las versiones \
         anteriores de zka ya no lo abren",
        "project migrated to format 3: the tables for external statistics \
         were added, without changing what was there; earlier versions of \
         zka no longer open it",
    )
}

/// Más filas en un informe quizá no se abran en un móvil.
pub const LARGEST_FOR_A_PHONE: usize = 10_000;

/// El aviso de un informe con esas filas, si son demasiadas.
pub fn large_report(rows: usize, lang: Lang) -> Option<String> {
    (rows > LARGEST_FOR_A_PHONE).then(|| {
        lang.pick(
            format!("aviso: el informe tiene {rows} filas y quizá no se abra en un móvil"),
            format!("warning: the report has {rows} rows and a phone may not open it"),
        )
    })
}

/// Qué se ha escrito y el riesgo de repartirlo. `label` y `file` se dicen como
/// lleguen.
pub fn exported(source: &Source, families: &[Family], file: &str, lang: Lang) -> String {
    let names: Vec<String> = families.iter().map(|f| family_code(*f)).collect();
    let (names, label) = (names.join(", "), &source.label);
    lang.pick(
        format!(
            "escrito {file}: frecuencias de patrones de {label} ({names}). Los n-gramas \
             pueden revelar partes de los textos."
        ),
        format!(
            "wrote {file}: pattern frequencies of {label} ({names}). N-grams can reveal \
             parts of the texts."
        ),
    )
}

/// El aviso al comparar textos procesados de forma distinta.
pub fn different_rules(lang: Lang) -> &'static str {
    lang.pick(
        "aviso: las reglas de procesamiento no son las mismas",
        "warning: the processing rules are not the same",
    )
}

/// El aviso de una diferencia que no es exacta.
pub fn approximate_difference(lang: Lang) -> &'static str {
    lang.pick(
        "aviso: la diferencia es aproximada (coma flotante): la exacta no cabe en 128 bits",
        "warning: the difference is approximate (floating point): the exact one does not \
         fit in 128 bits",
    )
}

/// A quién le falta la familia pedida.
pub fn not_counted(missing: &NotCounted, lang: Lang) -> String {
    let what = lang.pick("familia no contada", "family not counted");
    let family = family_code(missing.family);
    format!("{what}: {family} ({})", missing.lacking.join(", "))
}

/// Cómo quedan ordenadas las filas, para decirlo.
pub fn order_sentence(query: &Query, lang: Lang) -> &'static str {
    match (query.by_pattern, query.ascending) {
        (true, _) => lang.pick("Orden: por patrón.", "Order: by pattern."),
        (false, false) => lang.pick(
            "Orden: de mayor a menor porcentaje.",
            "Order: from the highest share to the lowest.",
        ),
        (false, true) => lang.pick(
            "Orden: de menor a mayor porcentaje.",
            "Order: from the lowest share to the highest.",
        ),
    }
}

/// Qué dejan fuera los filtros y `--offset`; `None` si nada.
pub fn selection_sentence(query: &Query, lang: Lang) -> Option<String> {
    let show = |pattern: &Pattern| readable(pattern, Family::Unigrams);
    let mut left = Vec::new();
    if let Some(pattern) = &query.pattern {
        let what = lang.pick("solo el patrón", "only the pattern");
        left.push(format!("{what} {}", show(pattern)));
    }
    if let Some(grapheme) = &query.contains {
        let what = lang.pick("solo patrones que contienen", "only patterns containing");
        left.push(format!("{what} {}", show(&vec![grapheme.clone()])));
    }
    if let Some(within) = &query.within {
        let what = lang.pick("solo patrones con", "only patterns with");
        let after = lang.pick("seguidos", "in a row");
        left.push(format!("{what} {} {after}", show(within)));
    }
    if query.invisible {
        left.push(
            lang.pick(
                "solo patrones con algún carácter invisible",
                "only patterns with an invisible character",
            )
            .to_owned(),
        );
    }
    if query.offset > 0 {
        let offset = query.offset;
        left.push(lang.pick(
            format!("se omiten las primeras {offset} filas"),
            format!("the first {offset} rows are skipped"),
        ));
    }
    let what = lang.pick("Selección", "Selection");
    (!left.is_empty()).then(|| format!("{what}: {}.", left.join("; ")))
}

/// Qué parte del total lista una tabla externa; se dice siempre que se muestran
/// sus porcentajes.
pub fn coverage(table: &Table, format: Format, lang: Lang) -> String {
    coverage_of(table.coverage(), table.of_listed(), format, lang)
}

/// La de una tabla de la que solo se guarda lo que lista y si sus porcentajes
/// son de lo listado.
pub fn coverage_of(
    listed: Option<(u128, u128)>,
    of_listed: bool,
    format: Format,
    lang: Lang,
) -> String {
    let what = lang.pick("cobertura", "coverage");
    let found = match listed {
        Some((listed, whole)) => {
            let percent = format.percent(Value::Exact(listed, whole));
            lang.pick(format!("{percent} %"), format!("{percent}%"))
        }
        None if of_listed => lang
            .pick(
                "desconocida (los porcentajes son de lo listado)",
                "unknown (percentages are of what is listed)",
            )
            .to_owned(),
        None => lang.pick("no disponible", "not available").to_owned(),
    };
    format!("{what}: {found}")
}

/// Lo que hay que decir junto a las cifras de esa familia de una tabla
/// externa; nada de un corpus o un compuesto.
pub fn external_note(
    source: &Source,
    family: Family,
    format: Format,
    lang: Lang,
) -> Option<String> {
    let Data::External(profile) = &source.data else {
        return None;
    };
    let coverage = coverage(profile.table(family)?, format, lang);
    Some(external_line(&coverage, lang))
}

/// Que es una tabla ajena, con su cobertura.
pub fn external_line(coverage: &str, lang: Lang) -> String {
    let what = lang.pick("estadística externa", "external statistics");
    format!("{what} · {coverage}")
}

/// `n1`, `n2`, `n3` o `sD`.
pub fn family_code(family: Family) -> String {
    match family {
        Family::Skipgrams(between) => format!("s{between}"),
        _ => format!("n{}", family.pattern_length()),
    }
}

/// Una advertencia de la muestra.
pub fn warning(warning: &Warning, lang: Lang) -> String {
    match *warning {
        Warning::SmallSample { graphemes } => lang.pick(
            format!("muestra pequeña: {graphemes} grafemas"),
            format!("small sample: {graphemes} graphemes"),
        ),
        Warning::HighConcentration { largest, graphemes } => lang.pick(
            format!("una partición reúne {largest} de {graphemes} grafemas"),
            format!("one partition holds {largest} of {graphemes} graphemes"),
        ),
        Warning::RepeatedDocuments { documents, unique } => lang.pick(
            format!("documentos repetidos: {documents}, distintos {unique}"),
            format!("repeated documents: {documents}, distinct {unique}"),
        ),
    }
}

/// Lo que se cambió o conviene saber de lo leído.
pub fn observations(observed: &Observations, lang: Lang) -> Vec<String> {
    let mut found = Vec::new();
    if observed.replacements > 0 {
        let (count, documents) = (observed.replacements, observed.repaired_documents);
        found.push(lang.pick(
            format!("fragmentos no válidos sustituidos: {count}; documentos: {documents}"),
            format!("invalid fragments replaced: {count}; documents: {documents}"),
        ));
    }
    if !observed.invisible.is_empty() {
        let characters: Vec<String> = observed
            .invisible
            .iter()
            .map(|(c, count)| format!("U+{:04X} ×{count}", u32::from(*c)))
            .collect();
        let what = lang.pick(
            "caracteres invisibles, que se conservan",
            "invisible characters, which are kept",
        );
        found.push(format!("{what}: {}", characters.join(", ")));
    }
    found
}

/// Un peso tal como se escribiría.
pub fn weight(weight: f64, lang: Lang) -> String {
    weight.to_string().replace('.', lang.pick(",", "."))
}

/// Una advertencia de un compuesto.
pub fn composite_warning(found: &CompositeWarning, lang: Lang) -> String {
    match found {
        CompositeWarning::Component {
            reference: corpus,
            warning: found,
        } => format!("{}: {}", reference(corpus), warning(found, lang)),
        CompositeWarning::SmallSampleHighWeight {
            reference: corpus,
            graphemes,
            weight,
        } => {
            let corpus = reference(corpus);
            let percent = weight * 100.0;
            lang.pick(
                format!("{corpus}: muestra pequeña ({graphemes} grafemas) con mucho peso ({percent:.0} %)"),
                format!("{corpus}: small sample ({graphemes} graphemes) with high weight ({percent:.0}%)"),
            )
        }
        CompositeWarning::DifferentProcessing => lang
            .pick(
                "se mezclan corpus procesados con reglas distintas",
                "corpora processed with different rules are mixed",
            )
            .to_owned(),
        CompositeWarning::Overlap {
            one,
            other,
            documents,
        } => {
            let (one, other) = (reference(one), reference(other));
            lang.pick(
                format!("{one} y {other} tienen documentos en común: {documents}"),
                format!("{one} and {other} have documents in common: {documents}"),
            )
        }
        CompositeWarning::UnverifiableOverlap { reference: corpus } => {
            let corpus = reference(corpus);
            lang.pick(
                format!("{corpus}: sin huellas, no se sabe si comparte documentos"),
                format!("{corpus}: without fingerprints, shared documents are unknown"),
            )
        }
    }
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

/// El peso dado y el normalizado de un componente; `—` si no los hay.
pub fn weights(member: &Member, lang: Lang) -> (String, String) {
    let given = member.given().map(|w| weight(w, lang));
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

/// Por qué no se importó, sin citar opciones de la consola: la consola añade la
/// que lo arregla.
pub fn import_error(error: &ImportError, lang: Lang) -> String {
    let fixed = |es: &str, en: &str| lang.pick(es, en).to_owned();
    match error {
        ImportError::Read(error) => {
            let text = lang.pick("no se pudo leer", "could not read");
            format!("{text}: {error}")
        }
        ImportError::SourceChanged => fixed(
            "el archivo cambió mientras se leía",
            "the file changed while it was being read",
        ),
        ImportError::Invalid { encoding, offset } => {
            let text = lang.pick("secuencia no válida en", "invalid sequence in");
            format!("{text} {encoding} (byte {offset})")
        }
        ImportError::Truncated { encoding, offset } => {
            let text = lang.pick(
                "carácter incompleto al final en",
                "incomplete character at the end in",
            );
            format!("{text} {encoding} (byte {offset})")
        }
        ImportError::NoSegments => fixed("falta el texto", "there is no text"),
        ImportError::UnsupportedUtf32 => fixed("UTF-32 no se admite", "UTF-32 is not supported"),
        ImportError::AmbiguousMark => fixed(
            "la marca inicial puede ser UTF-32 o UTF-16 LE",
            "the initial mark may be UTF-32 or UTF-16 LE",
        ),
        ImportError::ContradictoryMark { chosen, marked } => lang.pick(
            format!("se eligió {chosen}, pero la marca inicial indica {marked}"),
            format!("{chosen} was chosen, but the initial mark says {marked}"),
        ),
        ImportError::TooLarge { max_text_bytes } => lang.pick(
            format!("el texto supera el límite de {max_text_bytes} bytes"),
            format!("the text exceeds the limit of {max_text_bytes} bytes"),
        ),
        ImportError::TooManyEntries { max_entries } => lang.pick(
            format!("hay más de {max_entries} patrones distintos"),
            format!("there are more than {max_entries} distinct patterns"),
        ),
        ImportError::CountOverflow => fixed(
            "un conteo supera el máximo de 64 bits",
            "a count exceeds the 64-bit maximum",
        ),
        ImportError::NoFingerprints => fixed(
            "el corpus no conserva las huellas de sus documentos y no admite más",
            "the corpus keeps no document fingerprints and accepts no more documents",
        ),
        ImportError::GraphemeTooLong { max_grapheme_bytes } => lang.pick(
            format!("un grafema supera el límite de {max_grapheme_bytes} bytes"),
            format!("a grapheme exceeds the limit of {max_grapheme_bytes} bytes"),
        ),
    }
}
