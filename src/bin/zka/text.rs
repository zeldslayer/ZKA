//! Textos en los dos idiomas.

use std::ffi::OsString;

use zka_core::composite::{CompositeError, Reference};
use zka_core::corpus::ProfileError;
use zka_core::exchange::{ExchangeError, Reason};
use zka_core::external::{Problem, TableError};
use zka_core::import::ImportError;
use zka_core::keyboard::{KeyboardError, ReadError, ReadProblem};
use zka_core::profile::Observations;
use zka_core::representativeness::{CompositeWarning, Warning};
use zka_core::statistics::Family;
use zka_core::store::StoreError;

use crate::args;
use crate::fail::Failure;
use crate::table;

/// Idioma de la ayuda, los encabezados, los avisos y los errores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

impl Lang {
    /// El de `--lang`; si no, el de `ZKA_LANG`; si no, español. Se busca antes
    /// de leer las órdenes para que sus errores salgan ya en ese idioma.
    pub fn detect(arguments: &[OsString]) -> Result<Self, Failure> {
        let chosen = args::language(arguments)
            .or_else(|| std::env::var_os("ZKA_LANG").filter(|value| !value.is_empty()));
        match chosen.as_ref().map(|chosen| chosen.to_str()) {
            None | Some(Some("es")) => Ok(Self::Es),
            Some(Some("en")) => Ok(Self::En),
            Some(_) => Err(Failure::usage(
                "idioma no admitido / unsupported language: es, en",
            )),
        }
    }

    pub fn pick<T>(self, es: T, en: T) -> T {
        match self {
            Self::Es => es,
            Self::En => en,
        }
    }
}

/// `nombre@versión`, como se escribe en las órdenes.
pub fn reference(reference: &Reference) -> String {
    format!("{}@{}", table::cited(&reference.corpus), reference.version)
}

pub fn store_error(error: &StoreError, lang: Lang) -> String {
    let fixed = |es: &str, en: &str| lang.pick(es, en).to_owned();
    match error {
        StoreError::AlreadyExists => fixed("el archivo ya existe", "the file already exists"),
        StoreError::NotFound => fixed("el proyecto no existe", "the project does not exist"),
        StoreError::NotAStore => fixed(
            "el archivo no es un proyecto de ZKA",
            "the file is not a ZKA project",
        ),
        StoreError::Incompatible { what, found } => {
            let what = match *what {
                "esquema" => lang.pick("esquema", "schema"),
                "huella" => lang.pick("huella", "fingerprint"),
                "códec" => lang.pick("códec", "codec"),
                other => other,
            };
            let text = lang.pick(
                "este programa no admite esa versión de",
                "this program does not support that version of",
            );
            format!("{text} {what}: \"{}\"", table::cited(found))
        }
        StoreError::Outdated => fixed(
            "el proyecto es de una versión anterior y hay que migrarlo",
            "the project is from an earlier version and has to be migrated",
        ),
        StoreError::ReadOnly => fixed(
            "el proyecto es de solo lectura y no se puede escribir en él (ni migrarlo)",
            "the project is read-only and cannot be written to (or migrated)",
        ),
        StoreError::UnknownProfile => fixed(
            "no existe ese nombre o esa versión",
            "no such name or version",
        ),
        StoreError::ComponentMismatch(component) => {
            let text = lang.pick(
                "el corpus guardado ya no es el que se compuso",
                "the stored corpus is no longer the one that was composed",
            );
            format!("{text}: {}", reference(component))
        }
        StoreError::FamilyPresent(found) => {
            let what = lang.pick(
                "ya tiene una tabla de la familia",
                "it already has a table for the family",
            );
            format!("{what} {}", family(*found))
        }
        StoreError::InUse => fixed(
            "algún compuesto usa esa versión",
            "a composite uses that version",
        ),
        StoreError::NameTaken => fixed("ese nombre ya está en uso", "that name is already in use"),
        StoreError::ImportConflict {
            composite: true,
            name,
        } => name_taken(lang.pick("el compuesto", "the composite"), name, lang),
        StoreError::ImportConflict { name, .. } => {
            name_taken(lang.pick("el corpus", "the corpus"), name, lang)
        }
        StoreError::ImportExternalConflict { name } => name_taken(
            lang.pick("la estadística externa", "the external statistics"),
            name,
            lang,
        ),
        StoreError::InvalidName => fixed(
            "nombre no válido: de 1 a 200 caracteres, sin controles ni espacios en los extremos",
            "invalid name: 1 to 200 characters, without controls or surrounding spaces",
        ),
        StoreError::Corrupt { reason } => {
            let text = lang.pick("el proyecto está dañado", "the project is damaged");
            format!("{text}: {reason}")
        }
        StoreError::Busy => fixed("el proyecto está ocupado", "the project is busy"),
        StoreError::Storage(error) => {
            let text = lang.pick("no se pudo leer o escribir", "could not read or write");
            format!("{text}: {error}")
        }
        _ => fixed("falló el proyecto", "the project failed"),
    }
}

/// El motivo de un intercambio inválido. El del lector de JSON se cita.
fn exchange_reason(reason: &Reason, lang: Lang) -> String {
    match reason {
        Reason::Fixed { es, en } => lang.pick(es, en).to_string(),
        Reason::Rules(error) => rules_error(error, lang),
        Reason::Composite(error) => composite_error(error, lang),
        Reason::Table(error) => table_error(error, lang),
        Reason::Json(text) => {
            // Lo que cita va delante de lo que esperaba, que es del programa.
            let end = text.rfind(", expected").unwrap_or(text.len());
            let (found, expected) = text.split_at(end);
            let text = format!("{}{expected}", table::cited(found));
            lang.pick(
                format!("el lector de JSON dice «{text}»"),
                format!("the JSON reader says \"{text}\""),
            )
        }
        _ => lang.pick("no se sostiene", "it does not hold").to_owned(),
    }
}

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
    format!("{what}: \"{}\"", table::cited(key))
}

pub fn exchange_error(error: &ExchangeError, lang: Lang) -> String {
    let invalid = lang.pick(
        "no es un intercambio válido",
        "it is not a valid exchange file",
    );
    match error {
        ExchangeError::Syntax {
            line,
            column,
            reason,
        } => {
            let [at_line, at_column] = lang.pick(["línea", "columna"], ["line", "column"]);
            let reason = exchange_reason(reason, lang);
            format!("{invalid}: {at_line} {line}, {at_column} {column}: {reason}")
        }
        ExchangeError::Invalid { place, reason } => {
            format!("{invalid}: {place}: {}", exchange_reason(reason, lang))
        }
        ExchangeError::Unsupported { field, found } => {
            let what = lang.pick(
                "este programa no admite ese valor de",
                "this program does not support that value of",
            );
            format!("{what} {field}: \"{}\"", table::cited(found))
        }
        ExchangeError::TooLarge { max_bytes } => lang.pick(
            format!("el intercambio ocupa más de {max_bytes} bytes"),
            format!("the exchange file exceeds {max_bytes} bytes"),
        ),
        ExchangeError::TooManyPatterns { max_patterns } => lang.pick(
            format!(
                "el intercambio tiene más de {max_patterns} patrones y elementos de lista \
                 (--max-patterns)"
            ),
            format!(
                "the exchange file has more than {max_patterns} patterns and list items \
                 (--max-patterns)"
            ),
        ),
        ExchangeError::Io(error) => {
            let what = lang.pick("no se pudo leer", "could not read");
            format!("{what}: {error}")
        }
        _ => invalid.to_owned(),
    }
}

/// Por qué no se importó una tabla externa; la línea la pone quien llama.
pub fn table_problem(problem: &Problem, lang: Lang) -> String {
    let fixed = |es: &str, en: &str| lang.pick(es, en).to_owned();
    match problem {
        Problem::Table(error) => table_error(error, lang),
        Problem::TooLarge { max_bytes } => lang.pick(
            format!("la tabla ocupa más de {max_bytes} bytes"),
            format!("the table exceeds {max_bytes} bytes"),
        ),
        Problem::TooManyRows => fixed("demasiadas filas", "too many rows"),
        // El detalle de la codificación lo da la importación de textos.
        Problem::Decode(_) => fixed(
            "secuencia no válida en la codificación (--encoding)",
            "invalid sequence for the encoding (--encoding)",
        ),
        Problem::Quotes => fixed(
            "comillas sin cerrar o con texto detrás",
            "quotes left open or followed by text",
        ),
        Problem::MissingColumn => fixed(
            "faltan columnas: hacen falta la del patrón y la del valor",
            "columns are missing: a pattern and a value are needed",
        ),
        Problem::Columns { expected, found } => lang.pick(
            format!("columnas: {found}, y la primera fila tiene {expected}"),
            format!("columns: {found}, and the first row has {expected}"),
        ),
        Problem::DecimalComma => fixed(
            "sin encabezado, la tercera columna es un número: puede ser una coma decimal; \
             se elige la columna con --value-column o el separador con --delimiter",
            "with no header the third column is a number: it may be a decimal comma; \
             choose the column with --value-column or the separator with --delimiter",
        ),
        Problem::NoColumn(name) => {
            let what = lang.pick(
                "el encabezado no tiene la columna",
                "the header lacks column",
            );
            format!("{what} {}", table::cited(name))
        }
        Problem::ValuesUnknown => fixed(
            "hay que indicar --values counts|percent: el encabezado no lo dice",
            "give --values counts|percent: the header does not say it",
        ),
        Problem::ValuesContradict => fixed(
            "--values no es lo que dice el encabezado de la columna",
            "--values is not what the column header says",
        ),
        Problem::EmptyPattern => fixed("patrón vacío", "empty pattern"),
        Problem::BadPattern => fixed(
            "patrón «…» o U+… que no se entiende",
            "a «…» or U+… pattern that cannot be read",
        )
        .replace('«', lang.pick("«", "\""))
        .replace('»', lang.pick("»", "\"")),
        Problem::NotANumber(text) => {
            let what = lang.pick("valor que no es un número", "value that is not a number");
            format!("{what}: \"{}\"", table::cited(text))
        }
        Problem::BelowPrecision => fixed(
            "un valor con < no dice cuánto es: exporte en JSON (profile export), que es exacto",
            "a value with < does not say how much it is: export as JSON (profile export), \
             which is exact",
        ),
        Problem::LiteralExport => fixed(
            "es una exportación con --literal, que no se vuelve a importar: exporte sin \
             --literal (protegida) o en JSON (profile export)",
            "it is a --literal export, which cannot be imported back: export without \
             --literal (protected) or as JSON (profile export)",
        ),
        Problem::TotalWithFamilies => fixed(
            "--total vale para una sola familia (--family)",
            "--total is for a single family (--family)",
        ),
        Problem::PercentRange => fixed("porcentaje mayor que 100", "percentage above 100"),
        Problem::TooManyDecimals => fixed(
            "porcentaje con más de 18 decimales",
            "percentage with more than 18 decimals",
        ),
        Problem::FamilyNeeded => fixed(
            "hay que indicar --family: la longitud de los patrones no la dice",
            "give --family: the length of the patterns does not tell it",
        ),
        Problem::UnknownFamily(name) => {
            let what = lang.pick("familia desconocida", "unknown family");
            format!("{what}: {}", table::cited(name))
        }
        Problem::TotalWithPercentages => fixed(
            "--total solo vale para conteos",
            "--total is only for counts",
        ),
        Problem::TotalDiffers => fixed(
            "el total no es el de la columna windows",
            "the total is not that of the windows column",
        ),
        _ => fixed("la tabla no vale", "the table is not valid"),
    }
}

fn table_error(error: &TableError, lang: Lang) -> String {
    let fixed = |es: &str, en: &str| lang.pick(es, en).to_owned();
    match error {
        TableError::WrongLength { expected, found } => lang.pick(
            format!("el patrón tiene {found} grafemas y su familia, {expected}"),
            format!("the pattern has {found} graphemes and its family, {expected}"),
        ),
        TableError::NotAGrapheme => fixed(
            "un elemento del patrón no es un grafema",
            "a part of the pattern is not one grapheme",
        ),
        TableError::Repeated => fixed("patrón repetido", "repeated pattern"),
        TableError::TotalBelowSum { total } => lang.pick(
            format!("el total {total} es menor que la suma de los conteos"),
            format!("the total {total} is below the sum of the counts"),
        ),
        TableError::TotalNotSum { total, sum } => lang.pick(
            format!("con --complete el total tiene que ser la suma, {sum}, y no {total}"),
            format!("with --complete the total has to be the sum, {sum}, not {total}"),
        ),
        TableError::Overflow => fixed(
            "la suma de los conteos no cabe en 64 bits",
            "the sum of the counts does not fit in 64 bits",
        ),
        TableError::SumOver100 => fixed(
            "los porcentajes suman más de 100",
            "the percentages add up to more than 100",
        ),
        TableError::NoRows => fixed("no hay ninguna fila", "there are no rows"),
        _ => fixed("la tabla no vale", "the table is not valid"),
    }
}

/// Al importar, un nombre que ya se usa con otro contenido.
fn name_taken(what: &str, name: &str, lang: Lang) -> String {
    let taken = lang.pick(
        "ya existe con otro contenido; para otra versión, --new-version",
        "already exists with other content; for another version, --new-version",
    );
    format!("{what} {} {taken}", table::cited(name))
}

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
            "la marca inicial puede ser UTF-32 o UTF-16 LE; indica --encoding",
            "the initial mark may be UTF-32 or UTF-16 LE; use --encoding",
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
            format!("hay más de {max_entries} patrones distintos (--max-patterns)"),
            format!("there are more than {max_entries} distinct patterns (--max-patterns)"),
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

pub fn invalid(option: &str, lang: Lang) -> Failure {
    let what = lang.pick("valor no válido de", "invalid value of");
    Failure::usage(format!("{what} {option}"))
}

pub fn family(family: Family) -> String {
    match family {
        Family::Skipgrams(between) => format!("s{between}"),
        _ => format!("n{}", family.pattern_length()),
    }
}

pub fn needs_version(written: &str, lang: Lang) -> Failure {
    let what = lang.pick(
        "hay que indicar la versión, como NOMBRE@1",
        "the version is required, as in NAME@1",
    );
    Failure::usage(format!("{what}: {written}"))
}

/// Un borrado sin `--yes`: dice qué se borraría.
pub fn unconfirmed(reference: &str, content: &str, lang: Lang) -> Failure {
    Failure::usage(lang.pick(
        format!("se borraría {reference} ({content}); para borrarlo, añade --yes"),
        format!("this would delete {reference} ({content}); to delete it, add --yes"),
    ))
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

pub fn composite_error(error: &CompositeError, lang: Lang) -> String {
    let fixed = |es: &str, en: &str| lang.pick(es, en).to_owned();
    match error {
        CompositeError::NoComponents => fixed(
            "no hay ningún corpus que componer",
            "there is no corpus to compose",
        ),
        CompositeError::Repeated(corpus) => {
            let what = lang.pick("corpus repetido", "repeated corpus");
            format!("{what}: {}", reference(corpus))
        }
        CompositeError::DifferentProcessing => fixed(
            "los corpus se procesaron con reglas distintas (mix: --allow-different-rules)",
            "the corpora were processed with different rules (mix: --allow-different-rules)",
        ),
        CompositeError::InvalidWeight(corpus) => {
            let what = lang.pick("peso no válido", "invalid weight");
            format!("{what}: {}", reference(corpus))
        }
        CompositeError::NoPositiveWeight => {
            fixed("ningún peso es positivo", "no weight is positive")
        }
        CompositeError::EmptyWithWeight(corpus) => {
            let what = lang.pick(
                "corpus sin grafemas con peso positivo",
                "corpus without graphemes and with positive weight",
            );
            format!("{what}: {}", reference(corpus))
        }
        CompositeError::CountOverflow => fixed(
            "un conteo supera el máximo de 64 bits",
            "a count exceeds the 64-bit maximum",
        ),
        _ => fixed("no se puede componer", "it cannot be composed"),
    }
}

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

/// Qué invariante de un teclado no se cumple.
pub fn keyboard_error(error: &KeyboardError, lang: Lang) -> String {
    let fixed = |es: &str, en: &str| lang.pick(es, en).to_owned();
    let named =
        |es: &str, en: &str, what: &str| format!("{}: {}", lang.pick(es, en), table::cited(what));
    match error {
        KeyboardError::Name => fixed(
            "nombre no válido: de 1 a 200 caracteres sin controles",
            "invalid name: 1 to 200 characters without controls",
        ),
        KeyboardError::KeyCount(found) => lang.pick(
            format!("teclas: {found}, y tienen que ser de 1 a 1000"),
            format!("keys: {found}, and there must be 1 to 1000"),
        ),
        KeyboardError::Id(id) => named(
            "id de tecla no válido (mayúscula y de 1 a 7 mayúsculas o cifras)",
            "invalid key id (a capital and 1 to 7 capitals or digits)",
            id,
        ),
        KeyboardError::RepeatedId(id) => named("id de tecla repetido", "repeated key id", id),
        KeyboardError::Number { id, field } => lang.pick(
            format!("tecla {}: {field} fuera de sus límites", table::cited(id)),
            format!("key {}: {field} out of range", table::cited(id)),
        ),
        KeyboardError::HandAngle => fixed(
            "el ángulo de una mano pasa de 360 grados",
            "the angle of a hand is beyond 360 degrees",
        ),
        KeyboardError::Text(id) => named(
            "una tecla escribe un solo carácter, sin controles",
            "a key writes a single character, without controls",
            id,
        ),
        KeyboardError::Label(id) => named(
            "un rótulo tiene de 1 a 40 caracteres sin controles",
            "a label has 1 to 40 characters without controls",
            id,
        ),
        KeyboardError::UnknownKey(id) => named("no hay ninguna tecla", "there is no key", id),
        KeyboardError::Rest { finger, id } => lang.pick(
            format!("el dedo {} no puede reposar en {id}", finger.code()),
            format!("finger {} cannot rest on {id}", finger.code()),
        ),
        KeyboardError::Silence(id) => named(
            "solo se anulan los niveles shift y shift-altgr",
            "only the shift and shift-altgr levels can be silenced",
            id,
        ),
        KeyboardError::Dead(id) => named(
            "tecla muerta desconocida (una de ´ ` ¨ ^ ~ ¸ ˇ ° ˘ ˛ ˙ ˝ ¯)",
            "unknown dead key (one of ´ ` ¨ ^ ~ ¸ ˇ ° ˘ ˛ ˙ ˝ ¯)",
            id,
        ),
        KeyboardError::HoldSlot(id) => named(
            "Shift, AltGr, Caps y las capas solo van en base/plain",
            "Shift, AltGr, Caps and layers only go on base/plain",
            id,
        ),
        KeyboardError::HoldKey(id) => named(
            "la tecla de Shift, AltGr, Caps o una capa no lleva nada más: vacíalo antes",
            "the Shift, AltGr, Caps or layer key holds nothing else: clear it first",
            id,
        ),
        KeyboardError::LayerName(name) => named(
            "nombre de capa no válido (de 1 a 20 entre a-z, 0-9, _ y -; no base)",
            "invalid layer name (1 to 20 of a-z, 0-9, _ and -; not base)",
            name,
        ),
        KeyboardError::Layers => fixed("hay 8 capas como mucho", "there can be 8 layers at most"),
        KeyboardError::NoSymmetric => fixed(
            "la digitación symmetric es solo de ansi, iso y jis",
            "symmetric fingering is only for ansi, iso and jis",
        ),
    }
}

fn read_problem(problem: &ReadProblem, lang: Lang) -> String {
    let fixed = |es: &str, en: &str| lang.pick(es, en).to_owned();
    match problem {
        ReadProblem::Json => fixed("no es JSON", "it is not JSON"),
        ReadProblem::Depth => fixed("demasiado anidado", "nested too deeply"),
        ReadProblem::Range => fixed("número demasiado grande", "number too large"),
        ReadProblem::Repeated(name) => {
            let what = lang.pick("campo repetido", "repeated field");
            format!("{what}: {}", table::cited(name))
        }
        ReadProblem::Missing => fixed("falta", "missing"),
        ReadProblem::Unknown => fixed("campo desconocido", "unknown field"),
        ReadProblem::Type => fixed("valor de otro tipo", "value of another type"),
        ReadProblem::Value => fixed("valor no admitido", "value not allowed"),
        ReadProblem::Rotation => fixed(
            "r, rx y ry solo valen al principio de una fila",
            "r, rx and ry are only allowed at the start of a row",
        ),
        ReadProblem::Model(error) => keyboard_error(error, lang),
    }
}

/// Por qué no se leyó un teclado, propio o de KLE.
pub fn read_error(error: &ReadError, lang: Lang) -> String {
    let fixed = |es: &str, en: &str| lang.pick(es, en).to_owned();
    match error {
        ReadError::TooLarge { max_bytes } => lang.pick(
            format!("el archivo ocupa más de {max_bytes} bytes"),
            format!("the file exceeds {max_bytes} bytes"),
        ),
        ReadError::Utf8 => fixed("no es UTF-8", "it is not UTF-8"),
        ReadError::Kle => fixed(
            "parece un archivo de KLE: se trae con keyboard import",
            "it looks like a KLE file: bring it in with keyboard import",
        ),
        ReadError::Zka => fixed("ya es un teclado de ZKA", "it is already a ZKA keyboard"),
        ReadError::Syntax {
            line,
            column,
            problem,
        } => {
            let [at_line, at_column] = lang.pick(["línea", "columna"], ["line", "column"]);
            let problem = read_problem(problem, lang);
            format!("{at_line} {line}, {at_column} {column}: {problem}")
        }
        ReadError::Format(found) => {
            let what = lang.pick("no es un teclado, sino", "it is not a keyboard but");
            format!("{what} \"{}\"", table::cited(found))
        }
        ReadError::Version(found) => {
            let what = lang.pick(
                "este programa no admite esta versión de teclado",
                "this program does not support this keyboard version",
            );
            format!("{what}: {}", table::cited(found))
        }
        ReadError::Invalid { place, problem } => {
            let problem = read_problem(problem, lang);
            match place.as_str() {
                "" => problem,
                place => format!("{}: {problem}", table::cited(place)),
            }
        }
    }
}
