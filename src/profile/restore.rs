//! Reconstrucción de un perfil guardado. Lo leído puede haberse manipulado: se
//! comprueba todo lo que el resto del núcleo da por cierto.

use std::collections::BTreeMap;

use super::{Configuration, CorpusProfile, Observations, Origins, Part, PartitionCount};
use crate::identity::Fingerprint;
use crate::statistics::{materialize, Dictionary, Family};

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

impl Stored {
    /// Documentos sin manifiesto: las huellas se retiraron.
    fn withdrawn(&self) -> bool {
        self.documents > 0 && self.manifest.is_empty()
    }
}

/// Una invariante que no se cumple, dicha en español y en inglés.
pub(crate) type Unmet = [&'static str; 2];

impl CorpusProfile {
    /// El perfil con lo guardado, o la invariante que no cumple.
    pub(crate) fn restore(stored: Stored) -> Result<Self, Unmet> {
        check(&stored)?;
        let tallies = stored.parts.values().map(|part| &part.tally);
        let families = &stored.configuration.families;
        let counts = materialize(&stored.dictionary, families, tallies).map_err(|_| {
            [
                "los totales no caben en 64 bits",
                "the totals do not fit in 64 bits",
            ]
        })?;
        let withdrawn = stored.withdrawn();
        Ok(Self {
            configuration: stored.configuration,
            partition_count: stored.partition_count,
            counts,
            dictionary: stored.dictionary,
            parts: stored.parts,
            documents: stored.documents,
            manifest: (!withdrawn).then_some(stored.manifest),
            observations: stored.observations,
            origins: stored.origins,
        })
    }
}

fn require(holds: bool, otherwise: Unmet) -> Result<(), Unmet> {
    holds.then_some(()).ok_or(otherwise)
}

/// La suma, si cabe en 64 bits.
fn total(values: impl IntoIterator<Item = u64>) -> Option<u64> {
    values.into_iter().try_fold(0, u64::checked_add)
}

fn check(stored: &Stored) -> Result<(), Unmet> {
    let families = &stored.configuration.families;
    require(
        families.windows(2).all(|pair| pair[0] < pair[1]),
        [
            "las familias no están en orden",
            "the families are not in order",
        ],
    )?;
    let partitions = stored.partition_count.get();
    for (index, part) in &stored.parts {
        require(
            *index < partitions,
            ["hay una partición fuera de K", "a partition is outside K"],
        )?;
        for (family, windows) in families.iter().zip(part.tally.windows()) {
            let graphemes = part.tally.graphemes();
            let fits = match family {
                Family::Unigrams => windows == graphemes,
                _ => windows <= graphemes,
            };
            require(
                fits,
                [
                    "las ventanas no cuadran con los grafemas",
                    "the windows do not match the graphemes",
                ],
            )?;
        }
    }
    check_documents(stored)?;
    check_observations(stored)
}

/// Las particiones y los orígenes cuentan los mismos documentos y, si se
/// conservan las huellas, cada una está en la partición que le toca.
fn check_documents(stored: &Stored) -> Result<(), Unmet> {
    if stored.withdrawn() {
        check_partition_documents(stored)?;
    } else {
        check_manifest(stored)?;
    }
    let origins = stored.origins;
    require(
        total([origins.files, origins.lines, origins.texts]) == Some(stored.documents),
        [
            "los orígenes no suman los documentos",
            "the origins do not add up to the documents",
        ],
    )
}

/// Sin huellas solo queda lo que cada partición dice de sí misma.
fn check_partition_documents(stored: &Stored) -> Result<(), Unmet> {
    let mut parts = stored.parts.values();
    require(
        parts.all(|part| (1..=part.documents).contains(&part.unique_documents)),
        [
            "una partición tiene documentos distintos imposibles",
            "a partition has impossible distinct documents",
        ],
    )?;
    require(
        total(stored.parts.values().map(|part| part.documents)) == Some(stored.documents),
        [
            "las particiones no suman los documentos",
            "the partitions do not add up to the documents",
        ],
    )
}

fn check_manifest(stored: &Stored) -> Result<(), Unmet> {
    let overflow = [
        "los documentos no caben en 64 bits",
        "the documents do not fit in 64 bits",
    ];
    let partitions = u64::from(stored.partition_count.get());
    // Documentos y documentos distintos de cada partición, según las huellas.
    let mut expected = BTreeMap::<u32, (u64, u64)>::new();
    for (fingerprint, copies) in &stored.manifest {
        require(
            *copies > 0,
            ["hay una huella sin copias", "a fingerprint has no copies"],
        )?;
        let number = std::num::NonZeroU64::new(partitions).ok_or(["K es cero", "K is zero"])?;
        let index = fingerprint.partition(number) as u32;
        let (documents, unique) = expected.entry(index).or_default();
        *documents = documents.checked_add(*copies).ok_or(overflow)?;
        *unique += 1;
    }
    let found = stored.parts.iter();
    let found = found.map(|(index, part)| (*index, (part.documents, part.unique_documents)));
    require(
        found.eq(expected),
        [
            "las particiones no corresponden al manifiesto",
            "the partitions do not match the fingerprints",
        ],
    )?;
    require(
        total(stored.manifest.values().copied()) == Some(stored.documents),
        [
            "el número de documentos no es el del manifiesto",
            "the document count is not that of the fingerprints",
        ],
    )
}

fn check_observations(stored: &Stored) -> Result<(), Unmet> {
    let seen = &stored.observations;
    let documents = stored.documents;
    let encodings = seen.encodings.values().copied();
    require(
        encodings.clone().all(|count| count > 0) && total(encodings) == Some(documents),
        [
            "las codificaciones no suman los documentos",
            "the encodings do not add up to the documents",
        ],
    )?;
    let marked = [
        seen.byte_order_marks,
        seen.line_endings_changed,
        seen.composition_changed,
        seen.repaired_documents,
    ];
    require(
        marked.iter().all(|count| *count <= documents),
        [
            "se observa en más documentos de los que hay",
            "something is observed in more documents than there are",
        ],
    )?;
    require(
        seen.replacements >= seen.repaired_documents
            && (seen.repaired_documents > 0 || seen.replacements == 0),
        [
            "las sustituciones no cuadran con los documentos reparados",
            "the replacements do not match the repaired documents",
        ],
    )?;
    require(
        seen.invisible.values().all(|count| *count > 0),
        [
            "hay un carácter invisible sin apariciones",
            "an invisible character has no occurrences",
        ],
    )
}
