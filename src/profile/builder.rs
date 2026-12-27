//! Construcción de un perfil documento a documento.

use std::collections::BTreeMap;
use std::io::{self, Read};
use std::num::NonZeroU64;

use super::PartitionCount;
use super::{add, increment, Configuration, CorpusProfile, Observations, Origins, Part, Source};
use crate::identity::{Fingerprint, Hasher};
use crate::import::{
    analyze_document, measure, AnalysisError, DocumentReport, ImportError, Limits,
};
use crate::import::{count_text, manual, read_lines, Encoding, Options};
use crate::statistics::{materialize, Accumulator, Dictionary};

/// Perfil en construcción. Un fallo lo consume: no queda nada parcial (Q17).
/// La posición de un error cuenta los documentos que añadió este constructor.
pub struct ProfileBuilder {
    configuration: Configuration,
    partition_count: PartitionCount,
    limits: Limits,
    accumulator: Accumulator,
    parts: BTreeMap<u32, Part>,
    documents: u64,
    manifest: Option<BTreeMap<Fingerprint, u64>>,
    observations: Observations,
    origins: Origins,
    /// Grafemas y ventanas de todo el perfil: si caben, cualquier suma cabe.
    totals: Totals,
    /// Documentos añadidos por este constructor.
    added: usize,
}

#[derive(Default)]
struct Totals {
    graphemes: u64,
    windows: Vec<u64>,
}

impl ProfileBuilder {
    /// Un perfil vacío.
    pub fn new(
        mut configuration: Configuration,
        partition_count: PartitionCount,
        limits: Limits,
    ) -> Self {
        configuration.families.sort_unstable();
        configuration.families.dedup();
        Self {
            accumulator: Accumulator::new(&configuration.families),
            totals: Totals {
                graphemes: 0,
                windows: vec![0; configuration.families.len()],
            },
            configuration,
            partition_count,
            limits,
            parts: BTreeMap::new(),
            documents: 0,
            manifest: Some(BTreeMap::new()),
            observations: Observations::default(),
            origins: Origins::default(),
            added: 0,
        }
    }

    /// Parte de un perfil, que no cambia, y conserva sus particiones.
    pub fn extending(profile: &CorpusProfile, limits: Limits) -> Self {
        let families = &profile.configuration.families;
        let mut accumulator = Accumulator::resume(families, profile.dictionary.clone());
        accumulator.stored = profile
            .parts
            .values()
            .map(|part| part.tally.entries())
            .sum();
        let windows = families
            .iter()
            .map(|f| profile.counts.family(*f).map_or(0, |c| c.windows()));
        Self {
            totals: Totals {
                graphemes: profile.counts.graphemes(),
                windows: windows.collect(),
            },
            accumulator,
            configuration: profile.configuration.clone(),
            partition_count: profile.partition_count,
            limits,
            parts: profile.parts.clone(),
            documents: profile.documents,
            manifest: profile.manifest.clone(),
            observations: profile.observations.clone(),
            origins: profile.origins,
            added: 0,
        }
    }

    /// Añade un archivo como un documento. La fuente se abre dos veces.
    pub fn add_file<F, R>(mut self, source: Source<F>) -> Result<Self, AnalysisError>
    where
        F: FnMut() -> io::Result<R>,
        R: Read,
    {
        self.accepts_documents()?;
        self.add(source).map_err(|cause| self.error(cause))?;
        Ok(self)
    }

    /// Sin las huellas anteriores no se sabría qué documentos están repetidos.
    fn accepts_documents(&self) -> Result<(), AnalysisError> {
        match self.manifest {
            Some(_) => Ok(()),
            None => Err(self.error(ImportError::NoFingerprints)),
        }
    }

    fn error(&self, cause: ImportError) -> AnalysisError {
        AnalysisError {
            document: self.added,
            cause,
        }
    }

    /// La serialización de la huella exige la longitud antes del contenido: la
    /// primera lectura mide y la segunda cuenta y calcula la huella a la vez. Si
    /// hay varios motivos de fallo, mandan los que ya ve la primera.
    fn add<F, R>(&mut self, mut source: Source<F>) -> Result<(), ImportError>
    where
        F: FnMut() -> io::Result<R>,
        R: Read,
    {
        let mut open = || (source.open)().map_err(ImportError::Read);
        let length = measure(open()?, &source.options, &self.limits)?;
        let mut hasher = Hasher::new(1);
        hasher.start_segment(length);
        let mut found = 0;
        increment(&mut self.origins.files)?;
        let report = analyze_document(
            open()?,
            &source.options,
            &self.configuration.processing,
            &self.limits,
            &mut self.accumulator,
            |c| {
                found += c.len_utf8() as u64;
                hasher.update(c.encode_utf8(&mut [0; 4]));
            },
        )?;
        if found != length {
            return Err(ImportError::SourceChanged);
        }
        self.keep(hasher.finish(), report)
    }

    /// Guarda en su partición el documento que se acaba de contar.
    fn keep(
        &mut self,
        fingerprint: Fingerprint,
        report: DocumentReport,
    ) -> Result<(), ImportError> {
        let overflow = |_| ImportError::CountOverflow;
        // Un documento que no añade nada no llega a comprobar el total heredado.
        if self.accumulator.exceeds(self.limits.max_entries) {
            return Err(ImportError::TooManyEntries {
                max_entries: self.limits.max_entries,
            });
        }
        self.observations.add(report)?;
        increment(&mut self.documents)?;
        let manifest = self.manifest.as_mut();
        let manifest = manifest.ok_or(ImportError::NoFingerprints)?;
        let copies = manifest.entry(fingerprint).or_default();
        let unique = u64::from(*copies == 0);
        increment(copies)?;
        let tally = self.accumulator.take();
        add(&mut self.totals.graphemes, tally.graphemes())?;
        for (total, windows) in self.totals.windows.iter_mut().zip(tally.windows()) {
            add(total, windows)?;
        }
        let partitions = NonZeroU64::new(self.partition_count.get().into()).expect("positivo");
        let index = fingerprint.partition(partitions) as u32;
        let part = self.parts.entry(index).or_default();
        increment(&mut part.documents)?;
        add(&mut part.unique_documents, unique)?;
        self.accumulator.stored += part.tally.add(tally).map_err(overflow)?;
        self.added += 1;
        Ok(())
    }

    /// Añade cada línea de la fuente como un documento, leyéndola una sola vez.
    /// Terminan en LF, CRLF o CR; las de cero caracteres no son documentos.
    ///
    /// Los límites se aplican a cada línea, y solo se retiene una a la vez.
    pub fn add_lines(mut self, source: impl Read, options: Options) -> Result<Self, AnalysisError> {
        self.accepts_documents()?;
        let limits = self.limits;
        read_lines(source, &options, &limits, |line| match line {
            None => increment(&mut self.origins.empty_lines),
            Some((text, report)) => {
                increment(&mut self.origins.lines)?;
                let fingerprint = Fingerprint::of_segments(&[&text]);
                count_text(
                    &text,
                    &self.configuration.processing,
                    &limits,
                    &mut self.accumulator,
                )?;
                self.keep(fingerprint, report)
            }
        })
        .map_err(|cause| self.error(cause))?;
        Ok(self)
    }

    /// Añade texto escrito a mano como un documento de uno o varios segmentos,
    /// con las reglas de [`manual`]. Ninguna ventana cruza de uno a otro.
    pub fn add_text(mut self, segments: &[&str]) -> Result<Self, AnalysisError> {
        self.accepts_documents()?;
        self.add_manual(segments)
            .map_err(|cause| self.error(cause))?;
        Ok(self)
    }

    fn add_manual(&mut self, segments: &[&str]) -> Result<(), ImportError> {
        let text = manual(segments)?;
        increment(&mut self.origins.texts)?;
        for segment in &text.segments {
            count_text(
                segment,
                &self.configuration.processing,
                &self.limits,
                &mut self.accumulator,
            )?;
        }
        let report = DocumentReport {
            encoding: Encoding::Utf8,
            had_byte_order_mark: text.had_byte_order_mark,
            line_endings_changed: text.line_endings_changed,
            composition_changed: text.composition_changed,
            replaced: None,
            invisible: text.invisible,
        };
        self.keep(Fingerprint::of_segments(&text.segments), report)
    }

    /// El perfil con todo lo añadido.
    pub fn finish(self) -> CorpusProfile {
        let mut parts = self.parts;
        let mut dictionary: Dictionary = self.accumulator.into_dictionary();
        let renamed = dictionary.canonicalize();
        let families = &self.configuration.families;
        for part in parts.values_mut() {
            part.tally.rename(families, &renamed);
        }
        let counts = materialize(&dictionary, families, parts.values().map(|p| &p.tally))
            .expect("los totales ya se comprobaron al añadir");
        CorpusProfile {
            partition_count: self.partition_count,
            counts,
            dictionary,
            parts,
            documents: self.documents,
            manifest: self.manifest,
            observations: self.observations,
            origins: self.origins,
            configuration: self.configuration,
        }
    }
}
