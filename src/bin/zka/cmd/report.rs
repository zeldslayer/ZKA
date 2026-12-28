//! El informe HTML: un archivo que se lee solo, sin código ni nada de fuera.
//! Todo dato va escapado.

use std::io::Write;

use zka_core::composite::{Composite, Member};
use zka_core::profile::Uncertainty;
use zka_core::representativeness::Thresholds;
use zka_core::statistics::Family;

use crate::cmd::profile;
use crate::cmd::stats::{figures, matching};
use crate::fail::Failure;
use crate::number::{Format, Value};
use crate::query::Query;
use crate::rules;
use crate::source::{Data, Source};
use crate::table;
use crate::text::{self, Lang};

/// Lo que no depende de los datos. La política impide cargar o ejecutar nada.
pub(super) const HEAD: &str = "<meta charset=\"utf-8\">
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
";

pub(super) const STYLE: &str = "<style>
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
summary { font-weight: 600; font-size: 1.1rem; margin: 2rem 0 .5rem; cursor: pointer; }
.scroll { overflow-x: auto; }
table { width: 100%; border-collapse: collapse; font-variant-numeric: tabular-nums; }
th, td { padding: .35rem .25rem; border-bottom: 1px solid var(--line);
  text-align: right; vertical-align: top; }
th:first-child { text-align: left; overflow-wrap: anywhere; }
thead th { font-size: .8rem; color: var(--muted); vertical-align: bottom; }
tbody th { font-family: ui-monospace, Consolas, monospace; white-space: pre-wrap; }
td { white-space: nowrap; }
.space { font-family: system-ui, sans-serif; font-size: .75em; font-style: italic;
  color: var(--muted); border: 1px solid var(--line); border-radius: .25rem;
  padding: 0 .2rem; margin: 0 .1rem; }
.bar { display: block; height: .4rem; margin-top: .15rem; background: var(--track); }
.bar span { display: block; height: 100%; background: var(--bar); }
@media (max-width: 30rem) { body { font-size: 14px; } main { padding: .6rem; } }
@media print {
  :root { color-scheme: light; --bg: #fff; --fg: #000; --muted: #333; --line: #bbb;
    --bar: #35669c; --track: #e6ebf1; }
  main { max-width: none; padding: 0; }
  h2 { break-after: avoid; }
  details::details-content { content-visibility: visible; height: auto; }
  tr { break-inside: avoid; }
  .bar, .bar span { -webkit-print-color-adjust: exact; print-color-adjust: exact; }
}
</style>
";

/// Un dato en HTML, sin nada que se lea como marcado. Lo oculto ya llega
/// escrito a la vista: nombres y patrones pasan antes por [`table`].
pub(super) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Un texto con patrones: el espacio, que como símbolo no se lee en un móvil,
/// va escrito con su palabra y en otro estilo. Un `␠` es siempre un espacio,
/// porque el de verdad se ve `[U+2420]`.
fn with_spaces(text: &str, lang: Lang) -> String {
    let word = lang.pick(
        "<span class=\"space\">espacio</span>",
        "<span class=\"space\">space</span>",
    );
    escape(text).replace('␠', word)
}

pub fn write(
    out: &mut impl Write,
    source: &Source,
    families: &[Family],
    query: &mut Query,
    lang: Lang,
) -> Result<usize, Failure> {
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
    measured(out, source, query.format, lang)?;
    reliability(out, source, lang)?;
    legend(out, source, lang)?;
    writeln!(out, "<p class=\"note\">{}</p>", query.order_sentence(lang))?;
    if let Some(selection) = query.selection_sentence(lang) {
        writeln!(
            out,
            "<p class=\"note\">{}</p>",
            with_spaces(&selection, lang)
        )?;
    }
    let mut rows = 0;
    for family in families {
        rows += table_of(out, source, *family, query, lang)?;
    }
    let version = env!("CARGO_PKG_VERSION");
    let made = lang.pick("Hecho con", "Made with");
    write!(
        out,
        "<p class=\"note\">{made} zka {version}</p>\n</main>\n</body>\n</html>\n"
    )?;
    Ok(rows)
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
    format: Format,
    lang: Lang,
) -> Result<(), Failure> {
    heading(out, "Qué se ha medido", "What was measured", lang)?;
    writeln!(out, "<dl>")?;
    let distinct = lang.pick("distintos", "distinct");
    let (documents, graphemes, rules) = match &source.data {
        Data::External(external) => {
            let kind = lang.pick("estadística externa", "external statistics");
            term(out, "Tipo", "Kind", kind, lang)?;
            let unknown = || lang.pick("no disponible", "not available").to_owned();
            let given = external
                .source()
                .map_or_else(unknown, |source| escape(&table::visible(source)));
            term(out, "Procedencia", "Source", &given, lang)?;
            (unknown(), unknown(), unknown())
        }
        Data::Corpus(profile) => (
            format!(
                "{} ({distinct}: {})",
                profile.documents(),
                profile.unique_documents()
            ),
            profile.counts().graphemes().to_string(),
            rules::describe(&profile.configuration().processing, lang),
        ),
        Data::Composite(composite) => {
            let mode = match composite.counts() {
                Some(_) => lang.pick("suma", "sum"),
                None => lang.pick("mezcla", "mix"),
            };
            term(out, "Tipo", "Kind", mode, lang)?;
            let unknown = || lang.pick("desconocido", "unknown").to_owned();
            let number = |n: Option<u64>| n.map_or_else(unknown, |n| n.to_string());
            let (all, unique) = (composite.documents(), composite.unique_documents());
            let graphemes = match composite.counts() {
                Some(counts) => counts.graphemes().to_string(),
                None => lang
                    .pick(
                        "no aplica: una mezcla promedia proporciones, no junta textos",
                        "not applicable: a mix averages proportions, it does not pool texts",
                    )
                    .to_owned(),
            };
            (
                format!("{} ({distinct}: {})", number(all), number(unique)),
                graphemes,
                component_rules(composite, lang),
            )
        }
    };
    term(out, "Documentos", "Documents", &documents, lang)?;
    term(out, "Grafemas", "Graphemes", &graphemes, lang)?;
    term(out, "Reglas", "Rules", &escape(&rules), lang)?;
    // Una mezcla no tiene ventanas, y pedir sus familias es calcularlas.
    let mixed = matches!(&source.data, Data::Composite(c) if c.counts().is_none());
    let mut counted = Vec::new();
    for family in source.families() {
        let name = text::family(family);
        let windows = match mixed {
            true => None,
            false => source.distribution(family, lang)?.windows,
        };
        counted.push(match windows {
            Some(windows) => format!("{name} ({windows} {})", lang.pick("ventanas", "windows")),
            None => name,
        });
    }
    term(out, "Familias", "Families", &counted.join(", "), lang)?;
    writeln!(out, "</dl>")?;
    if let Data::Composite(composite) = &source.data {
        components(out, composite, format, lang)?;
    }
    Ok(())
}

/// Las reglas de todos si son las mismas; si no, las de cada componente.
pub(super) fn component_rules(composite: &Composite, lang: Lang) -> String {
    let members = composite.members();
    let processing = |member: &Member| {
        member
            .component()
            .profile
            .configuration()
            .processing
            .clone()
    };
    let first = members.first().map(processing);
    if members
        .iter()
        .all(|member| Some(processing(member)) == first)
    {
        return first.map_or_else(String::new, |rules| rules::describe(&rules, lang));
    }
    let each = members.iter().map(|member| {
        let reference = text::reference(&member.component().reference);
        format!(
            "{reference}: {}",
            rules::describe(&processing(member), lang)
        )
    });
    let what = lang.pick("distintas", "different");
    format!("{what}: {}", each.collect::<Vec<_>>().join("; "))
}

/// Los corpus que forman el compuesto y cuánto pesa cada uno.
fn components(
    out: &mut impl Write,
    composite: &Composite,
    format: Format,
    lang: Lang,
) -> std::io::Result<()> {
    heading(out, "Componentes y pesos", "Components and weights", lang)?;
    let columns = lang.pick(
        ["Corpus", "Peso dado", "Peso normalizado"],
        ["Corpus", "Given weight", "Normalised weight"],
    );
    let sentences = lang.pick(
        [
            "Cada colección de textos que forma el conjunto, con su versión.",
            "El número que se escribió al crear la mezcla; una suma no lleva.",
            "Cuánto cuenta ese corpus en el resultado, en porcentaje del total.",
        ],
        [
            "Each collection of texts in the composite, with its version.",
            "The number typed when the mix was created; a sum has none.",
            "How much that corpus counts in the result, as a percentage of the total.",
        ],
    );
    writeln!(out, "<dl>")?;
    for (name, sentence) in columns.iter().zip(sentences) {
        writeln!(out, "<dt>{name}</dt><dd>{sentence}</dd>")?;
    }
    writeln!(out, "</dl>")?;
    write!(out, "<div class=\"scroll\"><table>\n<thead><tr>")?;
    for column in columns {
        write!(out, "<th scope=\"col\">{column}</th>")?;
    }
    writeln!(out, "</tr></thead>\n<tbody>")?;
    for member in composite.members() {
        let reference = escape(&text::reference(&member.component().reference));
        let (given, _) = profile::weights(member, lang);
        let percent = lang.pick(" %", "%");
        let normalized = member.weight().map_or_else(
            || "—".to_owned(),
            |weight| escape(&format.percent(Value::Float(weight))) + percent,
        );
        writeln!(
            out,
            "<tr><th scope=\"row\">{reference}</th><td>{given}</td><td>{normalized}</td></tr>"
        )?;
    }
    writeln!(out, "</tbody>\n</table></div>")
}

/// Incertidumbre y advertencias.
fn reliability(out: &mut impl Write, source: &Source, lang: Lang) -> std::io::Result<()> {
    heading(out, "Cuánto fiarse", "How far to trust it", lang)?;
    let what = lang.pick(
        "La incertidumbre dice si se puede calcular cuánto cambiarían las cifras con \
         otros textos del mismo tipo. Para calcularlo hacen falta varias particiones (grupos \
         en que se reparten los textos) con texto.",
        "Uncertainty says whether one can work out how much the figures would change \
         with other texts of the same kind. Working it out takes several partitions (groups \
         the texts are split into) with text.",
    );
    writeln!(out, "<p>{what}</p>")?;
    let (uncertainty, warnings) = match &source.data {
        Data::External(external) => {
            let uncertainty = lang.pick(
                "no disponible: una tabla externa no tiene documentos",
                "unavailable: an external table has no documents",
            );
            let missing = lang.pick(
                "sin procedencia (autor, dirección, licencia)",
                "no source given (author, address, licence)",
            );
            let warnings = external.source().is_none().then(|| missing.to_owned());
            (uncertainty.to_owned(), warnings.into_iter().collect())
        }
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
        Data::Composite(composite) => {
            let warnings = composite.warnings(&Thresholds::default());
            let warnings = warnings.iter();
            (
                composite_uncertainty(composite.uncertainty(), lang).to_owned(),
                warnings.map(|w| text::composite_warning(w, lang)).collect(),
            )
        }
    };
    let title = lang.pick("Incertidumbre", "Uncertainty");
    writeln!(out, "<p><strong>{title}:</strong> {uncertainty}</p>")?;
    let title = lang.pick("Advertencias", "Warnings");
    if warnings.is_empty() {
        let none = lang.pick(
            "ninguna. Eso no significa que los textos representen cómo se escribe: aquí solo \
             se miran el tamaño, los repetidos y el reparto.",
            "none. That does not mean the texts represent how people write: only size, \
             repeats and spread are checked here.",
        );
        return writeln!(out, "<p><strong>{title}:</strong> {none}</p>");
    }
    writeln!(out, "<p><strong>{title}:</strong></p>\n<ul>")?;
    for warning in warnings {
        writeln!(out, "<li>{}</li>", escape(&warning))?;
    }
    writeln!(out, "</ul>")
}

fn composite_uncertainty(found: Uncertainty, lang: Lang) -> &'static str {
    match found {
        Uncertainty::Unavailable => lang.pick(
            "no disponible: a algún componente le faltan textos para estimarla, o varios \
             comparten documentos",
            "unavailable: some component has too few texts to estimate it, or several \
             share documents",
        ),
        Uncertainty::Exploratory => lang.pick(
            "exploratoria: algún componente tiene pocos textos, o no se sabe si comparten \
             documentos",
            "exploratory: some component has few texts, or it is unknown whether they \
             share documents",
        ),
        Uncertainty::Available => lang.pick("disponible", "available"),
    }
}

/// Una frase por columna.
fn legend(out: &mut impl Write, source: &Source, lang: Lang) -> std::io::Result<()> {
    let mixed = matches!(&source.data, Data::Composite(c) if c.counts().is_none());
    let external = matches!(&source.data, Data::External(_));
    let title = lang.pick("Cómo leer las tablas", "How to read the tables");
    writeln!(out, "<details>\n<summary>{title}</summary>\n<dl>")?;
    let [pattern, count, share, per] = columns(lang);
    let sentences = lang.pick(
        [
            "Lo que se ha contado: un grafema (una letra o un signo) o varios en su orden; \
             el espacio se escribe <span class=\"space\">espacio</span>, en otro estilo que el \
             texto, y [U+…] es un carácter que no se ve. Dos signos que parecen iguales \
             pueden ser de alfabetos distintos.",
            "Cuántas veces aparece en los textos.",
            "Qué parte es de todas las ventanas de su tabla (los sitios donde cabe un \
             patrón así); la barra dibuja este mismo número.",
            "Cuántas veces aparece por cada 100 grafemas de texto; en los grafemas sueltos \
             coincide con %.",
        ],
        [
            "What was counted: one grapheme (a letter or a sign) or several in order; \
             a space is written <span class=\"space\">space</span>, in a style other than the \
             text, and [U+…] is a character that cannot be seen. Two signs that look alike \
             may belong to different alphabets.",
            "How many times it appears in the texts.",
            "Its part of all the windows of its table (the places where such a pattern \
             fits); the bar draws this same number.",
            "How many times it appears per 100 graphemes of text; for single graphemes it \
             equals %.",
        ],
    );
    for (name, sentence) in [pattern, count, share, per].iter().zip(sentences) {
        let note = if mixed && *name == count {
            lang.pick(
                " Aquí una mezcla no tiene conteos (promedia proporciones): se muestra —.",
                " Here a mix has no counts (it averages proportions): — is shown.",
            )
        } else if external && *name != pattern {
            lang.pick(
                " En una tabla externa, — es que no está disponible; el % es parte del \
                 total de la tabla.",
                " In an external table, — means not available; % is a part of the total of \
                 the table.",
            )
        } else {
            ""
        };
        writeln!(out, "<dt>{name}</dt><dd>{sentence}{note}</dd>")?;
    }
    writeln!(out, "</dl>\n</details>")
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
) -> Result<usize, Failure> {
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
    if let Some(found) = source.external_note(family, query.format, lang) {
        writeln!(out, "<p class=\"note\">{}</p>", escape(&found))?;
    }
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
        let pattern = with_spaces(&table::readable(pattern, family), lang);
        // La barra repite el número de al lado: no se lee en voz alta. Lo que no
        // está disponible no tiene barra.
        let bar = distribution
            .stat(raw)
            .share
            .map_or_else(String::new, |share| {
                let width = share.approximate() * 100.0;
                format!(
                    "<span class=\"bar\" aria-hidden=\"true\">\
                 <span style=\"width:{width:.4}%\"></span></span>"
                )
            });
        writeln!(
            out,
            "<tr><th scope=\"row\"><bdi>{pattern}</bdi></th><td>{count}</td>\
             <td>{share}{bar}</td><td>{per}</td></tr>"
        )?;
    }
    writeln!(out, "</tbody>\n</table></div>\n</section>")?;
    Ok(shown.len())
}
