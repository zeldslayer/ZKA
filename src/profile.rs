//! Perfil estadístico de un corpus: conteos e identidad de sus documentos.

use std::collections::BTreeMap;
use std::io::{self, Read};

use crate::corpus;
use crate::identity::{Fingerprint, Hasher};
use crate::import::{analyze_document, measure, AnalysisError, ImportError, Limits, Options};
use crate::statistics::{Accumulator, Counts, Family};

/// Con qué se calcula un perfil.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Configuration {
    /// Reglas de procesamiento. No influyen en las huellas.
    pub processing: corpus::Profile,
    /// Familias que se cuentan.
    pub families: Vec<Family>,
}

/// Un documento que se puede leer más de una vez.
#[derive(Debug, Clone)]
pub struct Source<F> {
    /// Abre la fuente desde el principio.
    pub open: F,
    /// Opciones de extracción.
    pub options: Options,
}

/// Perfil inmutable de un corpus. No conserva texto, rutas ni nombres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusProfile {
    configuration: Configuration,
    counts: Counts,
    documents: u64,
    manifest: BTreeMap<Fingerprint, u64>,
}

impl CorpusProfile {
    /// Analiza las fuentes en orden.
    pub fn build<F, R>(
        configuration: Configuration,
        sources: impl IntoIterator<Item = Source<F>>,
        limits: &Limits,
    ) -> Result<Self, AnalysisError>
    where
        F: FnMut() -> io::Result<R>,
        R: Read,
    {
        let empty = Self {
            counts: Accumulator::new(&configuration.families).finish(),
            configuration,
            documents: 0,
            manifest: BTreeMap::new(),
        };
        empty.extended(sources, limits)
    }

    /// Un perfil nuevo con estos documentos además de los actuales; `self` no
    /// cambia. La posición de un error se cuenta dentro de lo añadido.
    pub fn extended<F, R>(
        &self,
        sources: impl IntoIterator<Item = Source<F>>,
        limits: &Limits,
    ) -> Result<Self, AnalysisError>
    where
        F: FnMut() -> io::Result<R>,
        R: Read,
    {
        let mut profile = self.clone();
        let mut accumulator = Accumulator::resume(std::mem::take(&mut profile.counts));
        for (document, source) in sources.into_iter().enumerate() {
            profile
                .add(source, limits, &mut accumulator)
                .map_err(|cause| AnalysisError { document, cause })?;
        }
        profile.counts = accumulator.finish();
        Ok(profile)
    }

    /// La serialización de la huella exige la longitud antes del contenido: la
    /// primera lectura mide y la segunda cuenta y calcula la huella a la vez.
    fn add<F, R>(
        &mut self,
        mut source: Source<F>,
        limits: &Limits,
        accumulator: &mut Accumulator,
    ) -> Result<(), ImportError>
    where
        F: FnMut() -> io::Result<R>,
        R: Read,
    {
        let mut open = || (source.open)().map_err(ImportError::Read);
        let length = measure(open()?, &source.options, limits)?;
        let mut hasher = Hasher::new(1);
        hasher.start_segment(length);
        let processing = &self.configuration.processing;
        analyze_document(
            open()?,
            &source.options,
            processing,
            limits,
            accumulator,
            |c| hasher.update(c.encode_utf8(&mut [0; 4])),
        )?;
        increment(&mut self.documents)?;
        increment(self.manifest.entry(hasher.finish()).or_default())
    }

    /// Configuración con la que se calculó.
    pub fn configuration(&self) -> &Configuration {
        &self.configuration
    }

    /// Conteos sumados de todos los documentos.
    pub fn counts(&self) -> &Counts {
        &self.counts
    }

    /// Documentos, con multiplicidad.
    pub fn documents(&self) -> u64 {
        self.documents
    }

    /// Documentos distintos.
    pub fn unique_documents(&self) -> u64 {
        self.manifest.len() as u64
    }

    /// Huella de cada documento y veces que aparece.
    pub fn manifest(&self) -> &BTreeMap<Fingerprint, u64> {
        &self.manifest
    }
}

fn increment(counter: &mut u64) -> Result<(), ImportError> {
    *counter = counter.checked_add(1).ok_or(ImportError::CountOverflow)?;
    Ok(())
}
