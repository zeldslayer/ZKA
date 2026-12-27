//! Escritura y lectura de las filas de una versión.

use rusqlite::{params, Connection, Params, Row};

use super::error::{corrupt, Sql, StoreError};
use super::record::{PartRecord, Record};

fn number(value: u64) -> [u8; 8] {
    value.to_be_bytes()
}

fn read(row: &Row, column: usize) -> rusqlite::Result<u64> {
    row.get(column).map(u64::from_be_bytes)
}

/// Inserta la versión `version` del corpus de fila `corpus`.
pub(super) fn insert(
    connection: &Connection,
    corpus: i64,
    version: u32,
    record: &Record,
) -> Result<(), StoreError> {
    let [documents, marks, endings, composition, repaired, replacements, files, lines, texts, empty] =
        record.counters.map(number);
    connection
        .execute(
            "INSERT INTO version(corpus, version, scheme, unicode, codec, program, partitions,
                documents, byte_order_marks, line_endings_changed, composition_changed,
                repaired_documents, replacements, files, lines, texts, empty_lines, digest)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                ?18)",
            params![
                corpus,
                version,
                record.scheme,
                record.unicode,
                record.codec,
                record.program,
                record.partitions,
                documents,
                marks,
                endings,
                composition,
                repaired,
                replacements,
                files,
                lines,
                texts,
                empty,
                record.digest(),
            ],
        )
        .sql()?;
    let id = connection.last_insert_rowid();
    // Cada orden se prepara una vez: hay tablas de cientos de miles de filas.
    let prepare = |table: &str, columns: usize| {
        let values = vec!["?"; columns].join(", ");
        let statement = format!("INSERT INTO {table} VALUES ({values})");
        connection.prepare(&statement).sql()
    };
    let mut statement = prepare("rule", 3)?;
    for (grapheme, action) in &record.rules {
        statement.execute(params![id, grapheme, action]).sql()?;
    }
    let mut statement = prepare("family", 4)?;
    for (position, (kind, between)) in (0_u32..).zip(&record.families) {
        let values = params![id, position, kind, number(*between)];
        statement.execute(values).sql()?;
    }
    let mut statement = prepare("encoding", 3)?;
    for (encoding, count) in &record.encodings {
        let values = params![id, encoding, number(*count)];
        statement.execute(values).sql()?;
    }
    let mut statement = prepare("invisible", 3)?;
    for (character, count) in &record.invisible {
        let values = params![id, character, number(*count)];
        statement.execute(values).sql()?;
    }
    let mut statement = prepare("manifest", 3)?;
    for (fingerprint, copies) in &record.manifest {
        let values = params![id, fingerprint, number(*copies)];
        statement.execute(values).sql()?;
    }
    let mut statement = prepare("grapheme", 3)?;
    for (position, grapheme) in (0_u32..).zip(&record.graphemes) {
        statement.execute(params![id, position, grapheme]).sql()?;
    }
    let mut statement = prepare("part", 5)?;
    let mut block = prepare("block", 5)?;
    for part in &record.parts {
        let values = params![
            id,
            part.index,
            number(part.documents),
            number(part.unique_documents),
            number(part.graphemes),
        ];
        statement.execute(values).sql()?;
        for (family, (windows, entries)) in (0_u32..).zip(&part.blocks) {
            let values = params![id, part.index, family, number(*windows), entries];
            block.execute(values).sql()?;
        }
    }
    Ok(())
}

/// Las filas que devuelve una consulta, convertidas.
fn rows<T>(
    connection: &Connection,
    query: &str,
    values: impl Params,
    convert: impl FnMut(&Row) -> rusqlite::Result<T>,
) -> Result<Vec<T>, StoreError> {
    let mut statement = connection.prepare(query).sql()?;
    let mut found = Vec::new();
    for row in statement.query_map(values, convert).sql()? {
        found.push(row.sql()?);
    }
    Ok(found)
}

/// Comprueba que cada fila está donde dice su posición: 0, 1, 2…
fn consecutive<T>(found: Vec<(u32, T)>) -> Result<Vec<T>, StoreError> {
    let placed = (0..).zip(found).map(|(expected, (position, value))| {
        (position == expected)
            .then_some(value)
            .ok_or_else(|| corrupt("faltan filas"))
    });
    placed.collect()
}

/// El resumen guardado con la versión de fila `id`.
pub(super) fn digest(connection: &Connection, id: i64) -> Result<[u8; 32], StoreError> {
    let query = "SELECT digest FROM version WHERE id = ?1";
    connection.query_row(query, [id], |row| row.get(0)).sql()
}

/// Las filas de la versión de fila `id`.
pub(super) fn select(connection: &Connection, id: i64) -> Result<Record, StoreError> {
    let mut record = connection
        .query_row(
            "SELECT scheme, unicode, codec, program, partitions, documents, byte_order_marks,
                line_endings_changed, composition_changed, repaired_documents, replacements,
                files, lines, texts, empty_lines
             FROM version WHERE id = ?1",
            [id],
            |row| {
                let mut counters = [0; 10];
                for (column, counter) in (5..).zip(&mut counters) {
                    *counter = read(row, column)?;
                }
                Ok(Record {
                    scheme: row.get(0)?,
                    unicode: row.get(1)?,
                    codec: row.get(2)?,
                    program: row.get(3)?,
                    partitions: row.get(4)?,
                    counters,
                    rules: Vec::new(),
                    families: Vec::new(),
                    encodings: Vec::new(),
                    invisible: Vec::new(),
                    manifest: Vec::new(),
                    graphemes: Vec::new(),
                    parts: Vec::new(),
                })
            },
        )
        .sql()?;
    // Antes de leer las demás tablas: otra versión puede llenarlas de otro modo.
    record.check_versions()?;
    record.rules = rows(
        connection,
        "SELECT grapheme, action FROM rule WHERE version = ?1 ORDER BY grapheme",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    record.families = consecutive(rows(
        connection,
        "SELECT position, kind, between_graphemes FROM family WHERE version = ?1
         ORDER BY position",
        [id],
        |row| Ok((row.get(0)?, (row.get(1)?, read(row, 2)?))),
    )?)?;
    record.encodings = rows(
        connection,
        "SELECT encoding, documents FROM encoding WHERE version = ?1 ORDER BY encoding",
        [id],
        |row| Ok((row.get(0)?, read(row, 1)?)),
    )?;
    record.invisible = rows(
        connection,
        "SELECT character, occurrences FROM invisible WHERE version = ?1 ORDER BY character",
        [id],
        |row| Ok((row.get(0)?, read(row, 1)?)),
    )?;
    record.manifest = rows(
        connection,
        "SELECT fingerprint, copies FROM manifest WHERE version = ?1 ORDER BY fingerprint",
        [id],
        |row| Ok((row.get(0)?, read(row, 1)?)),
    )?;
    record.graphemes = consecutive(rows(
        connection,
        "SELECT id, grapheme FROM grapheme WHERE version = ?1 ORDER BY id",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?)?;
    record.parts = select_parts(connection, id, record.families.len())?;
    Ok(record)
}

/// Las particiones con sus bloques: uno por familia en cada una y ninguno más.
fn select_parts(
    connection: &Connection,
    id: i64,
    families: usize,
) -> Result<Vec<PartRecord>, StoreError> {
    let mut parts = rows(
        connection,
        "SELECT partition, documents, unique_documents, graphemes FROM part
         WHERE version = ?1 ORDER BY partition",
        [id],
        |row| {
            Ok(PartRecord {
                index: row.get(0)?,
                documents: read(row, 1)?,
                unique_documents: read(row, 2)?,
                graphemes: read(row, 3)?,
                blocks: Vec::new(),
            })
        },
    )?;
    let mut statement = connection
        .prepare(
            "SELECT partition, family, windows, entries FROM block WHERE version = ?1
             ORDER BY partition, family",
        )
        .sql()?;
    let mut blocks = statement.query([id]).sql()?;
    let misplaced = || corrupt("los bloques no corresponden a las particiones");
    for part in &mut parts {
        for family in (0_u32..).take(families) {
            let row = blocks.next().sql()?.ok_or_else(misplaced)?;
            let found: (u32, u32) = (row.get(0).sql()?, row.get(1).sql()?);
            if found != (part.index, family) {
                return Err(misplaced());
            }
            let block = (read(row, 2).sql()?, row.get(3).sql()?);
            part.blocks.push(block);
        }
    }
    if blocks.next().sql()?.is_some() {
        return Err(misplaced());
    }
    Ok(parts)
}
