//! Perfil estadístico de un corpus: conteos e identidad de sus documentos.

use std::collections::BTreeMap;
use std::io::{self, Read};

mod builder;
mod partition;

pub use builder::ProfileBuilder;
pub(crate) use partition::Part;
pub use partition::{
    supports_cross_validation, Fold, PartitionCount, PartitionSummary, Uncertainty,
};

use crate::corpus;
use crate::identity::Fingerprint;
use crate::import::{
    AnalysisError, DocumentReport, Encoding, ImportError, Invisible, Limits, Options,
};
use crate::statistics::{materialize, Counts, Dictionary, Family};

/// Con qué se calcula un perfil.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Configuration {
    /// Reglas de procesamiento. No influyen en las huellas.
    pub processing: corpus::Profile,
    /// Familias que se cuentan. El perfil las guarda ordenadas y sin repetir.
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

/// Resultado de comparar los documentos de dos perfiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentComparison {
    /// Los mismos documentos con las mismas multiplicidades.
    Same,
    /// Ocurrencias que faltan o sobran respecto a la referencia.
    Different {
        /// Están en la referencia y no en el perfil.
        missing: u64,
        /// Están en el perfil y no en la referencia.
        added: u64,
    },
}

/// Sumas de lo observado al leer cada documento.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Observations {
    /// Documentos por codificación.
    pub encodings: BTreeMap<Encoding, u64>,
    /// Documentos con marca de orden de bytes inicial.
    pub byte_order_marks: u64,
    /// Documentos con algún CR.
    pub line_endings_changed: u64,
    /// Documentos que NFC cambió.
    pub composition_changed: u64,
    /// Documentos con alguna sustitución autorizada.
    pub repaired_documents: u64,
    /// Fragmentos sustituidos en total.
    pub replacements: u64,
    /// Apariciones de cada carácter invisible.
    pub invisible: Invisible,
}

impl Observations {
    fn add(&mut self, report: DocumentReport) -> Result<(), ImportError> {
        increment(self.encodings.entry(report.encoding).or_default())?;
        add(
            &mut self.byte_order_marks,
            report.had_byte_order_mark.into(),
        )?;
        add(
            &mut self.line_endings_changed,
            report.line_endings_changed.into(),
        )?;
        add(
            &mut self.composition_changed,
            report.composition_changed.into(),
        )?;
        if let Some(replaced) = report.replaced {
            increment(&mut self.repaired_documents)?;
            add(&mut self.replacements, replaced.count)?;
        }
        for (character, count) in report.invisible {
            add(self.invisible.entry(character).or_default(), count)?;
        }
        Ok(())
    }
}

/// De dónde vienen los documentos de un perfil.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Origins {
    /// Documentos que eran un archivo entero.
    pub files: u64,
    /// Documentos que eran una línea.
    pub lines: u64,
    /// Documentos de texto manual.
    pub texts: u64,
    /// Líneas sin caracteres, que no son documentos.
    pub empty_lines: u64,
}

/// Perfil inmutable de un corpus. No conserva texto, rutas ni nombres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusProfile {
    configuration: Configuration,
    partition_count: PartitionCount,
    counts: Counts,
    dictionary: Dictionary,
    /// Solo las particiones con algún documento.
    parts: BTreeMap<u32, Part>,
    documents: u64,
    manifest: BTreeMap<Fingerprint, u64>,
    observations: Observations,
    origins: Origins,
}

/// Lo que hay que guardar de un perfil: todo menos lo que se calcula de ello.
pub(crate) struct Stored {
    pub(crate) configuration: Configuration,
    pub(crate) partition_count: PartitionCount,
    pub(crate) dictionary: Dictionary,
    pub(crate) parts: BTreeMap<u32, Part>,
    pub(crate) documents: u64,
    pub(crate) manifest: BTreeMap<Fingerprint, u64>,
    pub(crate) observations: Observations,
    pub(crate) origins: Origins,
}

impl CorpusProfile {
    /// El perfil con lo guardado.
    pub(crate) fn restore(stored: Stored) -> Result<Self, &'static str> {
        let tallies = stored.parts.values().map(|part| &part.tally);
        let counts = materialize(&stored.dictionary, &stored.configuration.families, tallies)
            .map_err(|_| "los totales no caben en 64 bits")?;
        Ok(Self {
            configuration: stored.configuration,
            partition_count: stored.partition_count,
            counts,
            dictionary: stored.dictionary,
            parts: stored.parts,
            documents: stored.documents,
            manifest: stored.manifest,
            observations: stored.observations,
            origins: stored.origins,
        })
    }

    pub(crate) fn dictionary(&self) -> &Dictionary {
        &self.dictionary
    }

    /// Solo las particiones con algún documento.
    pub(crate) fn parts(&self) -> &BTreeMap<u32, Part> {
        &self.parts
    }

    /// Analiza las fuentes en orden. Un corpus sin documentos es válido.
    pub fn build<F, R>(
        configuration: Configuration,
        sources: impl IntoIterator<Item = Source<F>>,
        limits: &Limits,
    ) -> Result<Self, AnalysisError>
    where
        F: FnMut() -> io::Result<R>,
        R: Read,
    {
        let builder = ProfileBuilder::new(configuration, PartitionCount::default(), *limits);
        let builder = sources
            .into_iter()
            .try_fold(builder, ProfileBuilder::add_file)?;
        Ok(builder.finish())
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
        let builder = ProfileBuilder::extending(self, *limits);
        let builder = sources
            .into_iter()
            .try_fold(builder, ProfileBuilder::add_file)?;
        Ok(builder.finish())
    }

    /// Configuración con la que se calculó.
    pub fn configuration(&self) -> &Configuration {
        &self.configuration
    }

    /// Particiones en que se reparten los documentos (K).
    pub fn partition_count(&self) -> PartitionCount {
        self.partition_count
    }

    /// Lo que hay en una partición; `None` si `index` no es menor que K.
    pub fn partition(&self, index: u32) -> Option<PartitionSummary> {
        (index < self.partition_count.get()).then(|| {
            let families = &self.configuration.families;
            match self.parts.get(&index) {
                Some(part) => part.summary(families),
                None => Part::default().summary(families),
            }
        })
    }

    /// Conteos de una partición; `None` si `index` no es menor que K.
    pub fn partition_counts(&self, index: u32) -> Option<Counts> {
        (index < self.partition_count.get()).then(|| self.sum(self.parts.get(&index).into_iter()))
    }

    /// F pliegues: la partición k va al pliegue k mod F. `None` si F no está
    /// entre 1 y K.
    pub fn folds(&self, folds: u32) -> Option<Vec<Fold>> {
        let partitions = self.partition_count.get();
        if !(1..=partitions).contains(&folds) {
            return None;
        }
        let mut members = vec![Vec::new(); folds as usize];
        for (index, part) in &self.parts {
            members[(index % folds) as usize].push(part);
        }
        let fold = |(f, parts): (u32, Vec<&Part>)| Fold {
            partitions: partitions / folds + u32::from(f < partitions % folds),
            summary: Part::merge(parts.iter().copied()).summary(&self.configuration.families),
            counts: self.sum(parts.into_iter()),
        };
        Some((0..).zip(members).map(fold).collect())
    }

    /// Particiones con algún grafema procesado (M).
    pub fn occupied_partitions(&self) -> u32 {
        self.occupied_sizes().map(|_| 1).sum()
    }

    /// Qué incertidumbre permiten las particiones ocupadas.
    pub fn uncertainty(&self) -> Uncertainty {
        match self.occupied_partitions() {
            0 | 1 => Uncertainty::Unavailable,
            2..=5 => Uncertainty::Exploratory,
            _ => Uncertainty::Available,
        }
    }

    /// Concentración de los grafemas entre particiones (K_balance): tantas como
    /// M si son iguales y cerca de 1 si una domina. `None` sin grafemas.
    pub fn concentration(&self) -> Option<f64> {
        partition::concentration(self.occupied_sizes())
    }

    /// Grafemas de cada partición ocupada.
    fn occupied_sizes(&self) -> impl Iterator<Item = u64> + '_ {
        let sizes = self.parts.values().map(|part| part.tally.graphemes());
        sizes.filter(|size| *size > 0)
    }

    /// Conteos sumados de esas particiones.
    fn sum<'a>(&'a self, parts: impl Iterator<Item = &'a Part>) -> Counts {
        let tallies = parts.map(|part| &part.tally);
        materialize(&self.dictionary, &self.configuration.families, tallies)
            .expect("los totales ya se comprobaron al añadir")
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

    /// Lo observado al leer los documentos.
    pub fn observations(&self) -> &Observations {
        &self.observations
    }

    /// De dónde vienen los documentos.
    pub fn origins(&self) -> &Origins {
        &self.origins
    }

    /// Compara qué documentos tiene cada perfil, no cómo se procesaron.
    pub fn compare_documents(&self, reference: &Self) -> DocumentComparison {
        match (excess(reference, self), excess(self, reference)) {
            (0, 0) => DocumentComparison::Same,
            (missing, added) => DocumentComparison::Different { missing, added },
        }
    }
}

/// Ocurrencias de `one` que `other` no tiene. No desborda: la suma no supera
/// los documentos de `one`.
fn excess(one: &CorpusProfile, other: &CorpusProfile) -> u64 {
    let in_other = |fingerprint| other.manifest.get(fingerprint).copied().unwrap_or(0);
    one.manifest
        .iter()
        .map(|(fingerprint, count)| count.saturating_sub(in_other(fingerprint)))
        .sum()
}

fn increment(counter: &mut u64) -> Result<(), ImportError> {
    add(counter, 1)
}

fn add(counter: &mut u64, amount: u64) -> Result<(), ImportError> {
    *counter = counter
        .checked_add(amount)
        .ok_or(ImportError::CountOverflow)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Extremos aritméticos que ningún corpus real puede alcanzar.
    use super::*;

    #[test]
    fn profile_counters_fail_without_wrapping() {
        let mut counter = u64::MAX - 1;
        assert!(increment(&mut counter).is_ok());
        let overflow = |result| matches!(result, Err(ImportError::CountOverflow));
        assert!(overflow(increment(&mut counter)));
        assert!(overflow(add(&mut counter, 1)));
        assert_eq!(counter, u64::MAX);
    }
}
