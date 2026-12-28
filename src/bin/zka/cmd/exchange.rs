//! `profile export`: un corpus o un compuesto a un archivo de intercambio.

use std::path::Path;

use zka_core::exchange::Document;
use zka_core::store::Selection;

use crate::args::Args;
use crate::fail::Failure;
use crate::output;
use crate::project::Project;
use crate::text::Lang;
use crate::{confirm, note};

pub fn export(
    project: &Project,
    target: &str,
    destination: &Path,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let fingerprints = args.flag("--with-fingerprints");
    let document = if target.starts_with("compose:") {
        let (store, entry) = project.composite(target)?;
        store.export(
            Selection::Composite(&entry.name, entry.version),
            fingerprints,
        )?
    } else {
        let (store, entry) = project.corpus(target)?;
        store.export(
            Selection::Corpus(&entry.corpus, entry.version),
            fingerprints,
        )?
    };
    output::write(destination, args.flag("--overwrite"), lang, |file| {
        Ok(document.write(file)?)
    })?;
    let what = lang.pick("exportado", "exported");
    confirm(&format!("{what}: {}", destination.display()), lang);
    contents(destination, &document, lang);
    Ok(())
}

/// Qué hay en el archivo y qué puede revelar (Q35.7).
fn contents(destination: &Path, document: &Document, lang: Lang) {
    let kept = document.corpora().any(|component| {
        component.profile.documents() > 0 && component.profile.manifest().is_some()
    });
    let fingerprints = if kept {
        lang.pick(
            "con huellas de documentos, que permiten saber si un documento está",
            "with fingerprints of the documents, which tell whether a document is in it",
        )
    } else {
        lang.pick("sin huellas de documentos", "without document fingerprints")
    };
    let holds = lang.pick(
        "contiene nombres, reglas, grafemas, conteos de n-gramas y de documentos",
        "holds names, rules, graphemes, n-gram and document counts",
    );
    let privacy = lang.pick(
        "los n-gramas pueden revelar partes de los textos",
        "n-grams can reveal parts of the texts",
    );
    let path = destination.display();
    let warning = lang.pick("aviso", "warning");
    note(&format!(
        "{warning}: {path} {holds}, {fingerprints}; {privacy}"
    ));
}
