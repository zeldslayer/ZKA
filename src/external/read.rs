//! La lectura de una tabla en CSV, TSV o con `;`.

use std::collections::BTreeMap;
use std::fmt;
use std::iter::Peekable;
use std::str::Chars;

use super::{Percent, PercentError, Table, TableBuilder, TableError, Values};
use crate::corpus::graphemes;
use crate::import::{extract, EncodingChoice, ImportError, InvalidPolicy, Options};
use crate::statistics::{Family, Pattern};

/// La clase de los valores que se importan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Conteos.
    Counts,
    /// Porcentajes.
    Percentages,
}

/// Cómo se lee una tabla.
#[derive(Debug, Clone)]
pub struct ReadOptions {
    /// La familia de las filas; con columna `family`, la única que se toma.
    pub family: Option<Family>,
    /// La clase de los valores; si falta, la tiene que decir el encabezado.
    pub values: Option<Kind>,
    /// El denominador de unos conteos.
    pub total: Option<u64>,
    /// Un patrón ausente vale 0.
    pub complete: bool,
    /// Columna de los patrones, por nombre o número desde 1.
    pub pattern_column: Option<String>,
    /// Columna de los valores, por nombre o número desde 1.
    pub value_column: Option<String>,
    /// El separador. Sin él, entre tabulador, `;` y `,`, el que da el mismo
    /// número de columnas, dos o más, en las primeras 20 filas; en empate, en
    /// ese orden.
    pub delimiter: Option<char>,
    /// Codificación.
    pub encoding: EncodingChoice,
    /// Filas de datos como mucho.
    pub max_rows: usize,
    /// Bytes como mucho.
    pub max_bytes: u64,
}

impl Default for ReadOptions {
    fn default() -> Self {
        Self {
            family: None,
            values: None,
            total: None,
            complete: false,
            pattern_column: None,
            value_column: None,
            delimiter: None,
            encoding: EncodingChoice::Automatic,
            max_rows: 5_000_000,
            max_bytes: 256 << 20,
        }
    }
}

/// Por qué no se leyó una tabla. No hay resultado parcial.
#[derive(Debug, PartialEq, Eq)]
pub struct ReadError {
    /// La línea, desde 1; ninguna si el fallo no es de una.
    pub line: Option<u64>,
    /// Qué pasa.
    pub problem: Problem,
}

/// Lo que puede fallar al leer una tabla.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// Las filas no forman una tabla.
    Table(TableError),
    /// El archivo ocupa más de lo admitido.
    TooLarge {
        /// Límite aplicado.
        max_bytes: u64,
    },
    /// Hay más filas de las admitidas.
    TooManyRows,
    /// El texto no está en la codificación.
    Decode(String),
    /// Unas comillas sin cerrar o con texto detrás.
    Quotes,
    /// La fila no llega a la columna.
    MissingColumn,
    /// La fila no tiene las columnas de la primera.
    Columns {
        /// Las de la primera.
        expected: usize,
        /// Las de esta.
        found: usize,
    },
    /// Sin encabezado, la tercera columna es un número: la coma puede ser la de
    /// unos decimales y no separar.
    DecimalComma,
    /// El encabezado no tiene una columna de ese nombre.
    NoColumn(String),
    /// Ni se dijo ni el encabezado dice si son conteos o porcentajes.
    ValuesUnknown,
    /// Se pidió una clase de valores y la columna es de la otra.
    ValuesContradict,
    /// El patrón está vacío.
    EmptyPattern,
    /// El patrón, escrito como `«…»` o `U+0020`, no se entiende.
    BadPattern,
    /// El valor no es un número de la clase que toca.
    NotANumber(String),
    /// Un valor como `<0.00000001`, del que no se sabe cuánto es.
    BelowPrecision,
    /// Es lo que escribe `stats export --literal`, que no se vuelve a leer.
    LiteralExport,
    /// Un porcentaje mayor que 100.
    PercentRange,
    /// Un porcentaje con más de 18 decimales.
    TooManyDecimals,
    /// Hay que indicar la familia: las filas no la dicen.
    FamilyNeeded,
    /// La columna `family` dice algo que no es una familia.
    UnknownFamily(String),
    /// Se dio un total con porcentajes.
    TotalWithPercentages,
    /// Se dio un total y hay más de una familia.
    TotalWithFamilies,
    /// El total dado no es el de la columna `windows`, o esta no es la misma en
    /// toda la familia.
    TotalDiffers,
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(line) = self.line {
            write!(f, "línea {line}: ")?;
        }
        write!(f, "{:?}", self.problem)
    }
}

impl std::error::Error for ReadError {}

fn at(line: u64, problem: Problem) -> ReadError {
    ReadError {
        line: Some(line),
        problem,
    }
}

fn whole(problem: Problem) -> ReadError {
    ReadError {
        line: None,
        problem,
    }
}

/// Lee las tablas de un archivo, una por familia, en orden.
pub fn read(bytes: &[u8], options: &ReadOptions) -> Result<Vec<Table>, ReadError> {
    Ok(read_with_header(bytes, options)?.tables)
}

/// Lo que se leyó de un archivo.
#[derive(Debug)]
pub struct Read {
    /// Las tablas, una por familia, en orden.
    pub tables: Vec<Table>,
    /// Los campos de la primera fila, si se tomó por encabezado.
    pub header: Option<Vec<String>>,
}

/// Como [`read`], diciendo además qué se tomó por encabezado.
pub fn read_with_header(bytes: &[u8], options: &ReadOptions) -> Result<Read, ReadError> {
    let text = decode(bytes, options)?;
    let delimiter = options.delimiter.unwrap_or_else(|| sniff(&text));
    let mut records = Records::new(&text, delimiter);
    let Some(first) = records.next().transpose()? else {
        return Err(whole(Problem::Table(TableError::NoRows)));
    };
    let mut records = records.peekable();
    let data = records.peek().and_then(|record| record.as_ref().ok());
    let columns = Columns::read(&first, data, options)?;
    let mut rows = Rows::new(options, &columns, delimiter);
    if !columns.header {
        rows.add(&first)?;
    }
    for record in records {
        let record = record?;
        let (expected, found) = (first.fields.len(), record.fields.len());
        if expected != found {
            return Err(at(record.line, Problem::Columns { expected, found }));
        }
        rows.add(&record)?;
    }
    let tables = rows.finish()?;
    let header = columns.header.then_some(first.fields);
    Ok(Read { tables, header })
}

fn decode(bytes: &[u8], options: &ReadOptions) -> Result<String, ReadError> {
    let max_bytes = options.max_bytes;
    if bytes.len() as u64 > max_bytes {
        return Err(whole(Problem::TooLarge { max_bytes }));
    }
    let reading = Options {
        encoding: options.encoding,
        invalid: InvalidPolicy::Reject,
        // Ninguna codificación admitida crece más al pasarla a UTF-8.
        max_text_bytes: bytes.len().saturating_mul(4),
    };
    match extract(bytes, &reading) {
        Ok(found) => Ok(found.segments.concat()),
        Err(error) => {
            // La línea es la del texto que va delante del fallo.
            let offset = match error {
                ImportError::Invalid { offset, .. } | ImportError::Truncated { offset, .. } => {
                    usize::try_from(offset).ok()
                }
                _ => None,
            };
            let before = offset
                .and_then(|offset| bytes.get(..offset))
                .and_then(|before| extract(before, &reading).ok());
            let line = before.map(|found| {
                let breaks = found.segments.concat().matches('\n').count();
                breaks as u64 + 1
            });
            Err(ReadError {
                line,
                problem: Problem::Decode(error.to_string()),
            })
        }
    }
}

/// Filas en que se mira cuál es el separador.
const SAMPLE: usize = 20;

/// El separador que da el mismo número de columnas, dos o más, en las primeras
/// filas; los candidatos van en orden de preferencia. Si ninguno, para que el
/// error se pueda situar, el primero que parte la primera fila.
fn sniff(text: &str) -> char {
    let candidates = ['\t', ';', ','];
    let widths = |delimiter| -> Result<Vec<usize>, ReadError> {
        let rows = Records::new(text, delimiter).take(SAMPLE);
        rows.map(|row| row.map(|row| row.fields.len())).collect()
    };
    let same = |delimiter: &char| {
        widths(*delimiter).is_ok_and(|widths| {
            let first = widths.first().copied().unwrap_or(0);
            first >= 2 && widths.iter().all(|width| *width == first)
        })
    };
    let splits = |delimiter: &char| {
        let first = Records::new(text, *delimiter).next();
        first.is_some_and(|row| row.is_ok_and(|row| row.fields.len() >= 2))
    };
    let consistent = candidates.into_iter().find(same);
    let found = consistent.or_else(|| candidates.into_iter().find(splits));
    found.unwrap_or(',')
}

/// Una fila y la línea en que empieza.
struct Record {
    line: u64,
    fields: Vec<String>,
}

/// Las filas con algo, con las comillas de RFC 4180; con tabulador, una fila es
/// una línea y un campo mal entrecomillado se toma tal cual. Los saltos ya son
/// todos LF.
struct Records<'a> {
    chars: Peekable<Chars<'a>>,
    delimiter: char,
    line: u64,
}

impl<'a> Records<'a> {
    fn new(text: &'a str, delimiter: char) -> Self {
        Self {
            chars: text.chars().peekable(),
            delimiter,
            line: 1,
        }
    }

    /// Los campos de la línea en que se está; `None` si no queda nada.
    fn record(&mut self) -> Result<Option<Record>, ReadError> {
        if self.chars.peek().is_none() {
            return Ok(None);
        }
        let line = self.line;
        let mut fields = Vec::new();
        let mut quoted_any = false;
        loop {
            let mut field = String::new();
            let quoted = self.delimiter != '\t' && self.chars.next_if_eq(&'"').is_some();
            if quoted {
                quoted_any = true;
                loop {
                    match self.chars.next() {
                        None => return Err(at(line, Problem::Quotes)),
                        Some('"') if self.chars.next_if_eq(&'"').is_none() => break,
                        Some(c) => {
                            self.line += u64::from(c == '\n');
                            field.push(c);
                        }
                    }
                }
            }
            let end = loop {
                match self.chars.next() {
                    None => break None,
                    Some('\n') => {
                        self.line += 1;
                        break None;
                    }
                    Some(c) if c == self.delimiter => break Some(c),
                    Some(_) if quoted => return Err(at(line, Problem::Quotes)),
                    Some(c) => field.push(c),
                }
            };
            // Con tabulador, solo unas comillas bien formadas son comillas.
            if let Some(inner) = unquoted(&field).filter(|_| self.delimiter == '\t') {
                quoted_any = true;
                field = inner;
            }
            fields.push(field);
            if end.is_none() {
                break;
            }
        }
        let blank = !quoted_any && fields.len() == 1 && fields[0].is_empty();
        Ok(Some(Record {
            line,
            fields: if blank { Vec::new() } else { fields },
        }))
    }
}

impl Iterator for Records<'_> {
    type Item = Result<Record, ReadError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.record() {
                Ok(Some(record)) if record.fields.is_empty() => {}
                found => return found.transpose(),
            }
        }
    }
}

/// Lo de dentro de un campo que empieza y acaba en comillas, con las de dentro
/// dobladas.
fn unquoted(field: &str) -> Option<String> {
    let inner = field.strip_prefix('"')?.strip_suffix('"')?;
    let lone = inner.replace("\"\"", "").contains('"');
    (!lone).then(|| inner.replace("\"\"", "\""))
}

/// Qué hay en cada columna.
struct Columns {
    header: bool,
    pattern: usize,
    value: usize,
    family: Option<usize>,
    windows: Option<usize>,
    kind: Kind,
}

impl Columns {
    /// `data` es la segunda fila, la primera de datos si hay encabezado.
    fn read(
        first: &Record,
        data: Option<&Record>,
        options: &ReadOptions,
    ) -> Result<Self, ReadError> {
        let literal = ["grapheme_1", "grapheme_2", "grapheme_3"];
        if literal
            .iter()
            .all(|name| first.fields.iter().any(|f| f == name))
        {
            return Err(at(first.line, Problem::LiteralExport));
        }
        let number = |written: &Option<String>| {
            let number: Option<usize> = written.as_ref()?.parse().ok();
            number.and_then(|number| number.checked_sub(1))
        };
        let named = |written: &Option<String>| written.is_some() && number(written).is_none();
        // Hay encabezado si el valor de la primera fila no tiene ningún dígito;
        // con alguno y sin ser un número, la fila falla al leerla.
        let value = number(&options.value_column).unwrap_or(1);
        let header = named(&options.value_column)
            || named(&options.pattern_column)
            || first.fields.get(value).is_some_and(|v| !has_digits(v));
        let third = first.fields.get(2).is_some_and(|v| is_number(v));
        if !header && options.value_column.is_none() && third {
            return Err(at(first.line, Problem::DecimalComma));
        }
        let names: &[String] = if header { &first.fields } else { &[] };
        let find = |name: &str| names.iter().position(|found| found.trim() == name);
        let chosen = |written: &Option<String>| match written {
            None => Ok(None),
            Some(written) => number(&Some(written.clone()))
                .or_else(|| find(written))
                .map(Some)
                .ok_or_else(|| at(first.line, Problem::NoColumn(written.clone()))),
        };
        let pattern = chosen(&options.pattern_column)?
            .or_else(|| find("pattern"))
            .unwrap_or(0);
        // Sin conteo en la primera fila de datos, lo que hay son porcentajes.
        let count = find("count").filter(|at| {
            let written = data.and_then(|data| data.fields.get(*at));
            written.is_none_or(|count| !count.is_empty())
        });
        let value = chosen(&options.value_column)?
            .or_else(|| match options.values {
                Some(Kind::Counts) => find("count"),
                Some(Kind::Percentages) => find("share_percent"),
                None => count
                    .or_else(|| find("share_percent"))
                    .or_else(|| find("count")),
            })
            .unwrap_or(1);
        let said = match names.get(value).map(|name| name.trim()) {
            Some("count") => Some(Kind::Counts),
            Some("share_percent") => Some(Kind::Percentages),
            _ => None,
        };
        if said.zip(options.values).is_some_and(|(a, b)| a != b) {
            return Err(at(first.line, Problem::ValuesContradict));
        }
        let kind = options.values.or(said);
        let kind = kind.ok_or_else(|| at(first.line, Problem::ValuesUnknown))?;
        if kind == Kind::Percentages && options.total.is_some() {
            return Err(whole(Problem::TotalWithPercentages));
        }
        // Las ventanas de una tabla de ZKA son el total de sus conteos.
        let windows = find("windows").filter(|_| said == Some(Kind::Counts));
        Ok(Self {
            header,
            pattern,
            value,
            family: find("family").filter(|family| *family != pattern),
            windows,
            kind,
        })
    }
}

fn has_digits(text: &str) -> bool {
    text.chars().any(char::is_numeric)
}

/// Un número como los que puede dar una columna de valores.
fn is_number(text: &str) -> bool {
    let text = text.trim();
    let text = text.strip_suffix('%').unwrap_or(text).trim_end();
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let text = text.strip_prefix(['-', '+']).unwrap_or(text);
    match text.split_once(['.', ',']) {
        Some((whole, fraction)) => digits(whole) && digits(fraction),
        None => digits(text),
    }
}

/// Las filas repartidas en una tabla por familia.
struct Rows<'a> {
    options: &'a ReadOptions,
    columns: &'a Columns,
    delimiter: char,
    /// La tabla de cada familia y el total que dice su columna `windows`.
    tables: BTreeMap<Family, (TableBuilder, Option<u64>)>,
    read: usize,
    last: u64,
}

impl<'a> Rows<'a> {
    fn new(options: &'a ReadOptions, columns: &'a Columns, delimiter: char) -> Self {
        Self {
            options,
            columns,
            delimiter,
            tables: BTreeMap::new(),
            read: 0,
            last: 1,
        }
    }

    fn add(&mut self, record: &Record) -> Result<(), ReadError> {
        let line = record.line;
        let fail = |problem| at(line, problem);
        self.read += 1;
        if self.read > self.options.max_rows {
            return Err(fail(Problem::TooManyRows));
        }
        let field = |column: usize| {
            let found = record.fields.get(column);
            found.ok_or_else(|| fail(Problem::MissingColumn))
        };
        let written = match self.columns.family {
            None => None,
            Some(column) => {
                let name = field(column)?;
                let family = family(name);
                Some(family.ok_or_else(|| fail(Problem::UnknownFamily(name.clone())))?)
            }
        };
        let other = written.zip(self.options.family);
        if other.is_some_and(|(found, wanted)| found != wanted) {
            return Ok(());
        }
        let pattern = pattern(field(self.columns.pattern)?).map_err(fail)?;
        let family = match written.or(self.options.family) {
            Some(family) => family,
            // La de su longitud, si todas las filas tienen la misma.
            None => {
                let family = match pattern.len() {
                    1 => Family::Unigrams,
                    2 => Family::Bigrams,
                    3 => Family::Trigrams,
                    _ => return Err(fail(Problem::FamilyNeeded)),
                };
                if self.tables.keys().any(|found| *found != family) {
                    return Err(fail(Problem::FamilyNeeded));
                }
                family
            }
        };
        let another = |found: &Family| *found != family;
        if self.options.total.is_some() && self.tables.keys().any(another) {
            return Err(whole(Problem::TotalWithFamilies));
        }
        let windows = match self.columns.windows {
            Some(column) if !field(column)?.is_empty() => {
                let text = field(column)?;
                let windows = integer(text);
                Some(windows.ok_or_else(|| fail(Problem::NotANumber(text.clone())))?)
            }
            _ => None,
        };
        let total = self.options.total;
        if windows
            .zip(total)
            .is_some_and(|(windows, total)| windows != total)
        {
            return Err(fail(Problem::TotalDiffers));
        }
        let values = match self.columns.kind {
            Kind::Counts => Values::Counts {
                total: total.or(windows),
            },
            Kind::Percentages => Values::Percentages,
        };
        let (table, said) = self
            .tables
            .entry(family)
            .or_insert_with(|| (TableBuilder::new(family, values), windows));
        if *said != windows {
            return Err(fail(Problem::TotalDiffers));
        }
        let text = field(self.columns.value)?.trim();
        if text.starts_with('<') {
            return Err(fail(Problem::BelowPrecision));
        }
        let number = || fail(Problem::NotANumber(text.to_owned()));
        let added = match self.columns.kind {
            Kind::Counts => table.count(pattern, integer(text).ok_or_else(number)?),
            Kind::Percentages => {
                let percent = percent(text, self.delimiter).map_err(|error| {
                    fail(match error {
                        PercentError::NotANumber => Problem::NotANumber(text.to_owned()),
                        PercentError::Above100 => Problem::PercentRange,
                        PercentError::TooManyDecimals => Problem::TooManyDecimals,
                    })
                })?;
                table.percent(pattern, percent)
            }
        };
        added.map_err(|error| fail(Problem::Table(error)))?;
        self.last = line;
        Ok(())
    }

    /// Las tablas, si sus sumas se sostienen; un fallo de suma es de la última
    /// fila.
    fn finish(self) -> Result<Vec<Table>, ReadError> {
        if self.tables.is_empty() {
            return Err(whole(Problem::Table(TableError::NoRows)));
        }
        let (complete, last) = (self.options.complete, self.last);
        let finished = self.tables.into_values().map(|(table, _)| {
            let finished = table.finish(complete);
            finished.map_err(|error| at(last, Problem::Table(error)))
        });
        finished.collect()
    }
}

fn integer(text: &str) -> Option<u64> {
    let digits = text.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| text.parse().ok())?
}

/// Con coma decimal si la coma no separa, y con un `%` final.
fn percent(text: &str, delimiter: char) -> Result<Percent, PercentError> {
    let text = text.strip_suffix('%').unwrap_or(text).trim_end();
    match delimiter {
        ',' => text.parse(),
        _ => text.replacen(',', ".", 1).parse(),
    }
}

/// `n1`, `n2`, `n3` o `sD`, escrito de su única forma.
fn family(name: &str) -> Option<Family> {
    match name {
        "n1" => Some(Family::Unigrams),
        "n2" => Some(Family::Bigrams),
        "n3" => Some(Family::Trigrams),
        _ => {
            let between = name.strip_prefix('s')?;
            let plain = between.bytes().all(|b| b.is_ascii_digit()) && !between.starts_with('0');
            plain.then(|| between.parse().ok().map(Family::Skipgrams))?
        }
    }
}

/// El patrón de una celda: literal, `«…»` como lo escribe ZKA, o puntos de
/// código `U+0020`.
fn pattern(written: &str) -> Result<Pattern, Problem> {
    let protected = written
        .strip_prefix('«')
        .and_then(|rest| rest.strip_suffix('»'))
        .filter(|inner| !inner.is_empty());
    if let Some(inner) = protected {
        // Cada parte es un grafema.
        return inner
            .split(' ')
            .map(|part| {
                let grapheme = unescape(part).ok_or(Problem::BadPattern)?;
                match <[String; 1]>::try_from(graphemes(&grapheme)) {
                    Ok([one]) => Ok(one),
                    Err(_) => Err(Problem::BadPattern),
                }
            })
            .collect();
    }
    let codes: Option<Vec<&str>> = written.split(' ').map(code_digits).collect();
    let literal = match codes {
        None => written.to_owned(),
        Some(codes) => codes
            .into_iter()
            .map(|digits| char::from_u32(u32::from_str_radix(digits, 16).ok()?))
            .collect::<Option<String>>()
            .ok_or(Problem::BadPattern)?,
    };
    let found = graphemes(&literal);
    match found.is_empty() {
        true => Err(Problem::EmptyPattern),
        false => Ok(found),
    }
}

/// Las cifras de `U+0020`.
fn code_digits(word: &str) -> Option<&str> {
    let digits = word.strip_prefix("U+")?;
    let hex = (4..=6).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_hexdigit());
    hex.then_some(digits)
}

/// Deshace los `\u{hex}`, que son la única barra invertida de `--plain`.
fn unescape(part: &str) -> Option<String> {
    let mut pieces = part.split('\\');
    let mut text = pieces.next()?.to_owned();
    for piece in pieces {
        let (hex, rest) = piece.strip_prefix("u{")?.split_once('}')?;
        text.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?)?);
        text.push_str(rest);
    }
    Some(text)
}
