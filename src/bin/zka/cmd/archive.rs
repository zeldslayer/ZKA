//! `project export`: el respaldo del proyecto entero en un ZIP (Q21).

use std::fs::File;
use std::io;
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::args::Args;
use crate::fail::{Failure, SYSTEM};
use crate::output::Draft;
use crate::project::Project;
use crate::text::Lang;
use crate::{confirm, note};

/// La única entrada que se restaura.
const PROJECT: &str = "project.zka";

const README: &str = "\
Zeldslayer Keyboard Analyzer (ZKA): respaldo estadístico de un proyecto.

Contiene project.zka, una copia comprobada del proyecto: nombres de corpus y de
compuestos, reglas, grafemas, conteos de n-gramas y de documentos y, salvo en los
corpus a los que se les retiraron, las huellas de los documentos.
Los textos originales no están porque ZKA no los guarda, pero los n-gramas y las
huellas pueden revelar partes de ellos o qué documentos se usaron.

Para restaurarlo, en un archivo de proyecto que no exista:
    zka --project proyecto.zka project import RESPALDO.zip


Zeldslayer Keyboard Analyzer (ZKA): statistical backup of a project.

It holds project.zka, a verified copy of the project: corpus and composite names,
rules, graphemes, n-gram and document counts and, except for the corpora they were
removed from, the fingerprints of the documents.
The original texts are not here because ZKA does not keep them, but n-grams and
fingerprints can reveal parts of them or which documents were used.

To restore it, into a project file that does not exist:
    zka --project project.zka project import BACKUP.zip
";

pub fn export(
    project: &Project,
    destination: &Path,
    args: &Args,
    lang: Lang,
) -> Result<(), Failure> {
    let store = project.open()?;
    let draft = Draft::beside(destination, args.flag("--overwrite"), lang)?;
    let copy = draft.path(PROJECT);
    store.back_up(&copy)?;
    let archive = draft.path("respaldo.zip");
    pack(&copy, &archive).map_err(|error| {
        let what = lang.pick("no se pudo escribir", "could not write");
        let path = destination.display();
        Failure::new(SYSTEM, format!("{what} {path}: {error}"))
    })?;
    draft.publish("respaldo.zip")?;
    let what = lang.pick("respaldo creado", "backup created");
    confirm(&format!("{what}: {}", destination.display()), lang);
    let warning = lang.pick("aviso", "warning");
    let holds = lang.pick(
        "contiene el proyecto entero, con las huellas de documentos que conserve; \
         los n-gramas pueden revelar partes de los textos",
        "holds the whole project, with whatever document fingerprints it keeps; \
         n-grams can reveal parts of the texts",
    );
    note(&format!("{warning}: {} {holds}", destination.display()));
    Ok(())
}

/// El ZIP con la copia y su explicación; queda cerrado.
fn pack(copy: &Path, archive: &Path) -> io::Result<()> {
    let mut source = File::open(copy)?;
    // ZIP64 solo si hace falta.
    let large = source.metadata()?.len() >= u64::from(u32::MAX);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut zip = ZipWriter::new(File::create(archive)?);
    zip.start_file(PROJECT, options.large_file(large))?;
    io::copy(&mut source, &mut zip)?;
    zip.start_file("README.txt", options)?;
    io::Write::write_all(&mut zip, README.as_bytes())?;
    zip.finish()?.sync_all()
}
