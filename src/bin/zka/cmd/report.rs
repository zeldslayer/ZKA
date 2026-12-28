//! El informe HTML: un archivo que se lee solo, sin código ni nada de fuera.
//! Todo dato va escapado.

use std::io::Write;

use zka_core::representativeness::Thresholds;
use zka_core::statistics::Family;

use crate::cmd::profile;
use crate::cmd::stats::{figures, matching};
use crate::fail::Failure;
use crate::query::Query;
use crate::rules;
use crate::source::{Data, Source};
use crate::table;
use crate::text::{self, Lang};

/// Lo que no depende de los datos. La política impide cargar o ejecutar nada.
const HEAD: &str = "<meta charset=\"utf-8\">
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
";

const STYLE: &str = "<style>
:root { color-scheme: light dark; --bg: #fff; --fg: #1a1a1a; --muted: #555;
  --line: #d9d9d9; --bar: #35669c; --track: #e6ebf1; }
@media (prefers-color-scheme: dark) {
  :root { --bg: #121212; --fg: #ececec; --muted: #b4b4b4; --line: #383838;
    --bar: #86b4e8; --track: #2a333d; }
}
body { margin: 0; background: var(--bg); color: var(--fg);
  font: 16px/1.5 system-ui, -apple-system, \"Segoe UI\", sans-serif; }
main { max-width: 46rem; margin: 0 auto; padding: 1rem; }
h1 { font-size: 1.4rem; margin: .5rem 0 0; overflow-wrap: anywhere; }
h2 { font-size: 1.1rem; margin: 2rem 0 .5rem; }
dt { font-weight: 600; margin-top: .5rem; }
dd { margin: 0; overflow-wrap: anywhere; }
.note { color: var(--muted); font-size: .9rem; }
.scroll { overflow-x: auto; }
table { width: 100%; border-collapse: collapse; font-variant-numeric: tabular-nums; }
th, td { padding: .35rem .25rem; border-bottom: 1px solid var(--line);
  text-align: right; vertical-align: top; }
th:first-child { text-align: left; overflow-wrap: anywhere; }
thead th { font-size: .8rem; color: var(--muted); vertical-align: bottom; }
tbody th { font-family: ui-monospace, Consolas, monospace; white-space: pre-wrap; }
td { white-space: nowrap; }
.bar { display: block; height: .4rem; margin-top: .15rem; background: var(--track); }
.bar span { display: block; height: 100%; background: var(--bar); }
@media (max-width: 30rem) { body { font-size: 14px; } main { padding: .6rem; } }
@media print {
  :root { color-scheme: light; --bg: #fff; --fg: #000; --muted: #333; --line: #bbb;
    --bar: #35669c; --track: #e6ebf1; }
  main { max-width: none; padding: 0; }
  h2 { break-after: avoid; }
  tr { break-inside: avoid; }
  .bar, .bar span { -webkit-print-color-adjust: exact; print-color-adjust: exact; }
}
</style>
";

/// Un dato en HTML, sin nada que se lea como marcado. Lo oculto ya llega
/// escrito a la vista: nombres y patrones pasan antes por [`table`].
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn write(
    out: &mut impl Write,
    source: &Source,
    families: &[Family],
    query: &mut Query,
    lang: Lang,
) -> Result<(), Failure> {
    let title = lang.pick("Informe de frecuencias", "Frequency report");
    let label = escape(&source.label);
    let language = lang.pick("es", "en");
    write!(
        out,
        "<!DOCTYPE html>\n<html lang=\"{language}\">\n<head>\n{HEAD}<title>{title}: {label}</title>\n\
         {STYLE}</head>\n<body>\n<main>\n<h1>{title}: {label}</h1>\n"
    )?;
    let privacy = lang.pick(
        "Privacidad: este informe no contiene los textos, pero las secuencias de letras \
         (los n-gramas) pueden revelar partes de los textos. Piénsalo antes de compartirlo.",
        "Privacy: this report does not contain the texts, but sequences of letters \
         (n-grams) can reveal parts of the texts. Think before sharing it.",
    );
    writeln!(out, "<p class=\"note\">{privacy}</p>")?;
    measured(out, source, families, lang)?;
    reliability(out, source, lang)?;
    legend(out, lang)?;
    for family in families {
        table_of(out, source, *family, query, lang)?;
    }
    let version = env!("CARGO_PKG_VERSION");
    let made = lang.pick("Hecho con", "Made with");
    write!(
        out,
        "<p class=\"note\">{made} zka {version}</p>\n</main>\n</body>\n</html>\n"
    )?;
    Ok(())
}

fn heading(out: &mut impl Write, es: &str, en: &str, lang: Lang) -> std::io::Result<()> {
    writeln!(out, "<h2>{}</h2>", lang.pick(es, en))
}

fn term(out: &mut impl Write, es: &str, en: &str, value: &str, lang: Lang) -> std::io::Result<()> {
    writeln!(out, "<dt>{}</dt><dd>{value}</dd>", lang.pick(es, en))
}

/// Con qué se hizo: documentos, grafemas, reglas y familias.
fn measured(
    out: &mut impl Write,
    source: &Source,
    families: &[Family],
    lang: Lang,
) -> Result<(), Failure> {
    heading(out, "Qué se ha medido", "What was measured", lang)?;
    writeln!(out, "<dl>")?;
    let distinct = lang.pick("distintos", "distinct");
    let (documents, graphemes, rules) = match &source.data {
        Data::Corpus(profile) => (
            format!(
                "{} ({distinct}: {})",
                profile.documents(),
                profile.unique_documents()
            ),
            profile.counts().graphemes().to_string(),
            rules::describe(&profile.configuration().processing, lang),
        ),
        Data::Composite(_) => ("—".to_owned(), "—".to_owned(), "—".to_owned()),
    };
    term(out, "Documentos", "Documents", &documents, lang)?;
    term(out, "Grafemas", "Graphemes", &graphemes, lang)?;
    term(out, "Reglas", "Rules", &escape(&rules), lang)?;
    let mut counted = Vec::new();
    for family in families {
        let name = text::family(*family);
        counted.push(match source.distribution(*family, lang)?.windows {
            Some(windows) => format!("{name} ({windows} {})", lang.pick("ventanas", "windows")),
            None => name,
        });
    }
    term(out, "Familias", "Families", &counted.join(", "), lang)?;
    writeln!(out, "</dl>")?;
    Ok(())
}

/// Incertidumbre y advertencias.
fn reliability(out: &mut impl Write, source: &Source, lang: Lang) -> std::io::Result<()> {
    heading(out, "Cuánto fiarse", "How far to trust it", lang)?;
    let what = lang.pick(
        "La incertidumbre dice si se puede calcular cuánto cambiarían las cifras con \
         otros textos del mismo tipo.",
        "Uncertainty says whether one can work out how much the figures would change \
         with other texts of the same kind.",
    );
    writeln!(out, "<p>{what}</p>")?;
    let (uncertainty, warnings) = match &source.data {
        Data::Corpus(found) => {
            let thresholds = Thresholds::default();
            let warnings = found.warnings(&thresholds);
            let warnings = warnings.iter().map(|w| text::warning(w, lang));
            let observed = text::observations(found.observations(), lang);
            (
                profile::uncertainty(found.uncertainty(), found.occupied_partitions(), lang),
                warnings.chain(observed).collect::<Vec<_>>(),
            )
        }
        Data::Composite(_) => ("—".to_owned(), Vec::new()),
    };
    let title = lang.pick("Incertidumbre", "Uncertainty");
    writeln!(out, "<p><strong>{title}:</strong> {uncertainty}</p>")?;
    let title = lang.pick("Advertencias", "Warnings");
    if warnings.is_empty() {
        let none = lang.pick("ninguna", "none");
        return writeln!(out, "<p><strong>{title}:</strong> {none}</p>");
    }
    writeln!(out, "<p><strong>{title}:</strong></p>\n<ul>")?;
    for warning in warnings {
        writeln!(out, "<li>{}</li>", escape(&warning))?;
    }
    writeln!(out, "</ul>")
}

/// Una frase por columna.
fn legend(out: &mut impl Write, lang: Lang) -> std::io::Result<()> {
    heading(out, "Cómo leer las tablas", "How to read the tables", lang)?;
    writeln!(out, "<dl>")?;
    let [pattern, count, share, per] = columns(lang);
    let sentences = lang.pick(
        [
            "Lo que se ha contado: un grafema (una letra o un signo) o varios en su orden; \
             ␠ es un espacio y [U+…] un carácter que no se ve.",
            "Cuántas veces aparece en los textos.",
            "Qué parte es de todas las ventanas de su tabla (los sitios donde cabe un \
             patrón así); la barra dibuja este mismo número.",
            "Cuántas veces aparece por cada 100 grafemas de texto.",
        ],
        [
            "What was counted: one grapheme (a letter or a sign) or several in order; \
             ␠ is a space and [U+…] a character that cannot be seen.",
            "How many times it appears in the texts.",
            "Its part of all the windows of its table (the places where such a pattern \
             fits); the bar draws this same number.",
            "How many times it appears per 100 graphemes of text.",
        ],
    );
    for (name, sentence) in [pattern, count, share, per].iter().zip(sentences) {
        writeln!(out, "<dt>{name}</dt><dd>{sentence}</dd>")?;
    }
    writeln!(out, "</dl>")
}

fn columns(lang: Lang) -> [&'static str; 4] {
    lang.pick(
        ["Patrón", "Conteo", "%", "Por 100 grafemas"],
        ["Pattern", "Count", "%", "Per 100 graphemes"],
    )
}

/// El nombre de una familia para quien no sabe qué es `n2`.
fn family_name(family: Family, lang: Lang) -> String {
    let code = text::family(family);
    let name = match family {
        Family::Unigrams => lang.pick("Grafemas sueltos", "Single graphemes").to_owned(),
        Family::Bigrams => lang.pick("Pares seguidos", "Adjacent pairs").to_owned(),
        Family::Trigrams => lang.pick("Tríos seguidos", "Adjacent triples").to_owned(),
        Family::Skipgrams(between) => lang.pick(
            format!("Pares con {between} en medio"),
            format!("Pairs with {between} in between"),
        ),
    };
    format!("{name} ({code})")
}

/// La tabla de una familia, fila a fila.
fn table_of(
    out: &mut impl Write,
    source: &Source,
    family: Family,
    query: &mut Query,
    lang: Lang,
) -> Result<(), Failure> {
    query.family = family;
    let distribution = source.distribution(family, lang)?;
    let rows = matching(query, &distribution);
    let shown = query.page(&rows);
    writeln!(out, "<section>\n<h2>{}</h2>", family_name(family, lang))?;
    let (distinct, shown_rows, matched) = (distribution.len(), shown.len(), rows.len());
    let line = lang.pick(
        format!("Patrones distintos: {distinct}; mostrados {shown_rows} de {matched}."),
        format!("Distinct patterns: {distinct}; shown {shown_rows} of {matched}."),
    );
    writeln!(out, "<p class=\"note\">{line}</p>")?;
    write!(out, "<div class=\"scroll\"><table>\n<thead><tr>")?;
    for column in columns(lang) {
        write!(out, "<th scope=\"col\">{column}</th>")?;
    }
    writeln!(out, "</tr></thead>\n<tbody>")?;
    for &(pattern, raw) in shown {
        let unknown = |cell: String| match cell.as_str() {
            "" => "—".to_owned(),
            _ => escape(&cell),
        };
        let [count, _, share, per] = figures(&distribution, raw, query.format).map(unknown);
        let pattern = escape(&table::readable(pattern, family));
        // La barra repite el número de al lado: no se lee en voz alta.
        let width = distribution.stat(raw).share.approximate() * 100.0;
        writeln!(
            out,
            "<tr><th scope=\"row\"><bdi>{pattern}</bdi></th><td>{count}</td>\
             <td>{share}<span class=\"bar\" aria-hidden=\"true\">\
             <span style=\"width:{width:.4}%\"></span></span></td><td>{per}</td></tr>"
        )?;
    }
    writeln!(out, "</tbody>\n</table></div>\n</section>")?;
    Ok(())
}
