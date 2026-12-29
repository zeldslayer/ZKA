//! Exportar desde el explorador: los mismos archivos que `zka stats export`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zka_core::explore::{Query, Source};
use zka_core::presentation::number::Format;
use zka_core::presentation::table::{self, ExportError, Layout};
use zka_core::presentation::{notes, report};
use zka_core::statistics::Family;

use crate::explorer::{query_of, Column, Job};
use crate::files::publish_with;
use crate::separators::{csv_layout, system_separators, Separators};
use crate::words::{LANG, WRITER};
use crate::{project, Notice, Problem};

/// Qué se exporta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Lo que se ve: su familia, su búsqueda, su orden y sus decimales.
    View,
    /// Todas las familias, sin búsqueda ni otro orden que el de partida.
    All,
}

/// En qué formato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableFormat {
    /// Con los separadores de Windows.
    Csv,
    /// Con tabuladores y punto decimal.
    Tsv,
    /// El informe para leer.
    Html,
}

/// Lo que se pide exportar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableExport {
    /// Qué.
    pub what: Scope,
    /// En qué formato.
    pub format: TableFormat,
    /// Reemplazar el archivo si existe.
    #[serde(default)]
    pub overwrite: bool,
    /// Los separadores; sin ellos, los del sistema.
    #[serde(default)]
    pub separators: Option<Separators>,
}

const REPLACED: &str = "los separadores de Windows no se pueden combinar en un CSV";

/// Escribe en `path` lo pedido de `job` y dice lo que hay que saber. No se
/// escribe sobre ninguno de `open`, los archivos del teclado abierto.
pub(crate) fn export(
    job: &Job,
    asked: &TableExport,
    path: &Path,
    open: &[PathBuf],
) -> Result<Vec<Notice>, Problem> {
    if job.request.compare.is_some() {
        return Err(Problem::refused(
            "una comparación no se puede exportar: la consola tampoco lo hace",
        ));
    }
    if open.iter().any(|it| crate::files::same_file(it, path)) {
        return Err(Problem::refused(format!(
            "el destino es el archivo del teclado abierto: {}",
            crate::files::shown(path)
        )));
    }
    let source = project::source(&job.project, &job.target)?;
    // La petición ya salió bien: su familia y su búsqueda valen.
    let (families, query) = match asked.what {
        Scope::View => {
            let (family, mut query) = query_of(&job.request).map_err(Problem::refused)?;
            query.by_pattern = job.request.column == Column::Pattern;
            query.ascending = job.request.ascending;
            (vec![family], query)
        }
        Scope::All => {
            let families = source.families();
            let first = families.first().copied().unwrap_or(Family::Unigrams);
            (families, Query::new(first))
        }
    };
    let mut notices = Vec::new();
    let mut format = Format {
        decimals: usize::from(job.request.decimals),
        ..WRITER.format
    };
    let layout = match asked.format {
        TableFormat::Csv => {
            let system = asked.separators.clone().unwrap_or_else(system_separators);
            let found = csv_layout(&system);
            if found.replaced {
                notices.push(format!(
                    "{REPLACED}: se ha escrito con «{}» entre campos y «{}» decimal",
                    found.delimiter, found.decimal
                ));
            }
            format.separator = found.decimal;
            Some(Layout::Csv(found.delimiter))
        }
        TableFormat::Tsv => {
            format.separator = '.';
            Some(Layout::Tsv)
        }
        TableFormat::Html => None,
    };
    let rows = write(&source, &families, &query, format, layout, asked, path, job)?;
    let shown = path.display().to_string();
    let shown = zka_core::presentation::foreign::visible(&shown);
    notices.push(notes::exported(&source, &families, &shown, LANG));
    if layout.is_some() {
        for family in &families {
            if let Some(found) = notes::external_note(&source, *family, format, LANG) {
                let family = notes::family_code(*family);
                notices.push(format!("{} {family}: {found}", source.label));
            }
        }
    }
    notices.extend(notes::large_report(rows, LANG));
    Ok(notices)
}

/// El archivo, entero o nada; devuelve las filas de un informe.
#[allow(clippy::too_many_arguments)]
fn write(
    source: &Source,
    families: &[Family],
    query: &Query,
    format: Format,
    layout: Option<Layout>,
    asked: &TableExport,
    path: &Path,
    job: &Job,
) -> Result<usize, Problem> {
    let mut rows = 0;
    let written = publish_with(path, asked.overwrite, Some(&job.project), |mut out| {
        let written = match layout {
            Some(layout) => table::write(&mut out, source, families, query, format, layout, false),
            None => report::write(&mut out, source, families, query, format, LANG)
                .map(|found| rows = found),
        };
        match written {
            Err(ExportError::Io(error)) => Err(error),
            Err(ExportError::NotCounted(missing)) => Ok(Err(missing)),
            Ok(()) => Ok(Ok(())),
        }
    })?;
    written.map_err(|missing| Problem::refused(notes::not_counted(&missing, LANG)))?;
    Ok(rows)
}
