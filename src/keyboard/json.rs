//! Lectura estricta de JSON para archivos ajenos, con el sitio de cada fallo.
//! Con [`Names::Bare`] admite los nombres de propiedad sin comillas de los datos
//! crudos de KLE. El anidamiento está limitado y los números son exactos.

use std::collections::HashSet;

use super::KeyboardError;

/// Lo que se admite de un archivo de teclado, propio o de KLE.
pub const MAX_BYTES: usize = 4 << 20;

/// Cuántas listas u objetos pueden ir unos dentro de otros.
const DEEPEST: usize = 64;

/// Por qué no se leyó un teclado. No hay resultado parcial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// Ocupa más de lo admitido.
    TooLarge {
        /// Límite aplicado.
        max_bytes: usize,
    },
    /// No es UTF-8.
    Utf8,
    /// No es JSON.
    Syntax {
        /// Línea, desde 1.
        line: usize,
        /// Columna en caracteres, desde 1.
        column: usize,
        /// Qué no cuadra.
        problem: ReadProblem,
    },
    /// Es de otro formato.
    Format(String),
    /// Donde va un teclado hay un archivo de KLE.
    Kle,
    /// Donde va un archivo de KLE hay un teclado de ZKA.
    Zka,
    /// Es de otra versión del formato.
    Version(String),
    /// El JSON se lee, pero no dice un teclado.
    Invalid {
        /// Dónde, como `geometry.keys[3].x`; vacío si es el documento entero.
        place: String,
        /// Qué no cuadra.
        problem: ReadProblem,
    },
}

/// Qué no cuadra en una lectura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadProblem {
    /// La sintaxis de JSON.
    Json,
    /// Demasiadas listas u objetos unos dentro de otros.
    Depth,
    /// Un número que no cabe.
    Range,
    /// Un campo repetido.
    Repeated(String),
    /// Falta un campo.
    Missing,
    /// Un campo que no es del formato.
    Unknown,
    /// Un valor de otro tipo.
    Type,
    /// Un valor que no es de los admitidos.
    Value,
    /// Un giro o su origen que no abre una fila, en KLE.
    Rotation,
    /// Lo leído no cumple un invariante del teclado.
    Model(KeyboardError),
}

/// Si los nombres de propiedad pueden ir sin comillas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Names {
    Quoted,
    Bare,
}

#[derive(Debug)]
pub(super) enum Value {
    Null,
    Bool(bool),
    /// Y lo escrito, que dice si es entero.
    Number(f64, String),
    Text(String),
    List(Vec<Value>),
    Object(Vec<(String, Value)>),
}

/// El texto de un archivo, sin la marca inicial.
pub(super) fn text(bytes: &[u8]) -> Result<&str, ReadError> {
    if bytes.len() > MAX_BYTES {
        let max_bytes = MAX_BYTES;
        return Err(ReadError::TooLarge { max_bytes });
    }
    let text = std::str::from_utf8(bytes).map_err(|_| ReadError::Utf8)?;
    Ok(text.strip_prefix('\u{feff}').unwrap_or(text))
}

/// Un documento de un solo valor.
pub(super) fn document(text: &str) -> Result<Value, ReadError> {
    let mut parser = Parser::new(text, Names::Quoted);
    let value = parser.value(0)?;
    parser.space();
    if parser.at < text.len() {
        return Err(parser.error(ReadProblem::Json));
    }
    Ok(value)
}

/// Los valores de arriba, separados por comas, como en los datos crudos de KLE:
/// sin el corchete exterior y con nombres sin comillas.
pub(super) fn sequence(text: &str) -> Result<Vec<Value>, ReadError> {
    let mut parser = Parser::new(text, Names::Bare);
    let mut values = Vec::new();
    loop {
        // Sin el corchete de fuera, el anidamiento admite uno menos.
        values.push(parser.value(1)?);
        if !parser.eat(b',') {
            break;
        }
    }
    parser.space();
    if parser.at < text.len() {
        return Err(parser.error(ReadProblem::Json));
    }
    Ok(values)
}

struct Parser<'a> {
    text: &'a str,
    /// En bytes.
    at: usize,
    names: Names,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str, names: Names) -> Self {
        Self { text, at: 0, names }
    }

    fn error(&self, problem: ReadProblem) -> ReadError {
        let before = &self.text[..self.at];
        let line = before.matches('\n').count() + 1;
        let start = before.rfind('\n').map_or(0, |at| at + 1);
        ReadError::Syntax {
            line,
            column: before[start..].chars().count() + 1,
            problem,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.at += 1;
        }
    }

    /// Salta ese signo si es el siguiente.
    fn eat(&mut self, sign: u8) -> bool {
        self.space();
        let found = self.peek() == Some(sign);
        self.at += usize::from(found);
        found
    }

    fn value(&mut self, depth: usize) -> Result<Value, ReadError> {
        self.space();
        match self.peek() {
            Some(b'{' | b'[') if depth >= DEEPEST => Err(self.error(ReadProblem::Depth)),
            Some(b'{') => self.object(depth + 1),
            Some(b'[') => self.list(depth + 1),
            Some(b'"') => Ok(Value::Text(self.string()?)),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => {
                let words = [
                    ("null", Value::Null),
                    ("true", Value::Bool(true)),
                    ("false", Value::Bool(false)),
                ];
                let rest = &self.text[self.at..];
                let found = words.into_iter().find(|word| rest.starts_with(word.0));
                let (word, value) = found.ok_or_else(|| self.error(ReadProblem::Json))?;
                self.at += word.len();
                Ok(value)
            }
        }
    }

    fn list(&mut self, depth: usize) -> Result<Value, ReadError> {
        self.at += 1;
        let mut items = Vec::new();
        if self.eat(b']') {
            return Ok(Value::List(items));
        }
        loop {
            items.push(self.value(depth)?);
            if self.eat(b']') {
                return Ok(Value::List(items));
            }
            if !self.eat(b',') {
                return Err(self.error(ReadProblem::Json));
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, ReadError> {
        self.at += 1;
        let mut fields: Vec<(String, Value)> = Vec::new();
        let mut seen = HashSet::new();
        if self.eat(b'}') {
            return Ok(Value::Object(fields));
        }
        loop {
            self.space();
            let start = self.at;
            let name = match self.peek() {
                Some(b'"') => self.string()?,
                _ if self.names == Names::Bare => self.bare()?,
                _ => return Err(self.error(ReadProblem::Json)),
            };
            if !seen.insert(name.clone()) {
                self.at = start;
                return Err(self.error(ReadProblem::Repeated(name)));
            }
            if !self.eat(b':') {
                return Err(self.error(ReadProblem::Json));
            }
            fields.push((name, self.value(depth)?));
            if self.eat(b'}') {
                return Ok(Value::Object(fields));
            }
            if !self.eat(b',') {
                return Err(self.error(ReadProblem::Json));
            }
        }
    }

    /// Un nombre sin comillas.
    fn bare(&mut self) -> Result<String, ReadError> {
        let rest = &self.text[self.at..];
        let letter = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
        let length = rest.find(|c| !letter(c)).unwrap_or(rest.len());
        if length == 0 || rest.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(self.error(ReadProblem::Json));
        }
        self.at += length;
        Ok(rest[..length].to_owned())
    }

    /// Busca las comillas de cierre; los escapes los comprueba `serde_json`.
    fn string(&mut self) -> Result<String, ReadError> {
        let bytes = self.text.as_bytes();
        let mut end = self.at + 1;
        while bytes.get(end).is_some_and(|byte| *byte != b'"') {
            end += if bytes[end] == b'\\' { 2 } else { 1 };
        }
        let quoted = self.text.get(self.at..=end);
        let found = quoted.and_then(|quoted| serde_json::from_str(quoted).ok());
        let found = found.ok_or_else(|| self.error(ReadProblem::Json))?;
        self.at = end + 1;
        Ok(found)
    }

    fn number(&mut self) -> Result<Value, ReadError> {
        let bytes = self.text.as_bytes();
        let start = self.at;
        let digits = |at: &mut usize| {
            let from = *at;
            while bytes.get(*at).is_some_and(u8::is_ascii_digit) {
                *at += 1;
            }
            *at - from
        };
        let mut at = start + usize::from(bytes[start] == b'-');
        let zero = bytes.get(at) == Some(&b'0');
        let whole = digits(&mut at);
        let mut formed = whole == 1 || (whole > 1 && !zero);
        if bytes.get(at) == Some(&b'.') {
            at += 1;
            formed &= digits(&mut at) > 0;
        }
        if matches!(bytes.get(at), Some(b'e' | b'E')) {
            at += 1;
            at += usize::from(matches!(bytes.get(at), Some(b'+' | b'-')));
            formed &= digits(&mut at) > 0;
        }
        let written = &self.text[start..at];
        let value = written.parse::<f64>().ok().filter(|_| formed);
        let value = value.ok_or_else(|| self.error(ReadProblem::Json))?;
        if !value.is_finite() {
            return Err(self.error(ReadProblem::Range));
        }
        self.at = at;
        Ok(Value::Number(value, written.to_owned()))
    }
}

/// Un fallo en un sitio del documento.
pub(super) fn invalid(place: &str, problem: ReadProblem) -> ReadError {
    let place = place.to_owned();
    ReadError::Invalid { place, problem }
}

/// El sitio de un campo dentro de otro.
pub(super) fn inside(place: &str, name: &str) -> String {
    match place {
        "" => name.to_owned(),
        place => format!("{place}.{name}"),
    }
}

impl Value {
    pub(super) fn object(self, place: &str) -> Result<Vec<(String, Value)>, ReadError> {
        match self {
            Self::Object(fields) => Ok(fields),
            _ => Err(invalid(place, ReadProblem::Type)),
        }
    }

    pub(super) fn list(self, place: &str) -> Result<Vec<Value>, ReadError> {
        match self {
            Self::List(items) => Ok(items),
            _ => Err(invalid(place, ReadProblem::Type)),
        }
    }

    pub(super) fn text(self, place: &str) -> Result<String, ReadError> {
        match self {
            Self::Text(text) => Ok(text),
            _ => Err(invalid(place, ReadProblem::Type)),
        }
    }

    pub(super) fn number(&self, place: &str) -> Result<f64, ReadError> {
        match self {
            Self::Number(value, _) => Ok(*value),
            _ => Err(invalid(place, ReadProblem::Type)),
        }
    }

    pub(super) fn boolean(&self, place: &str) -> Result<bool, ReadError> {
        match self {
            Self::Bool(value) => Ok(*value),
            _ => Err(invalid(place, ReadProblem::Type)),
        }
    }
}

/// Los campos de un objeto, que se van tomando; no puede sobrar ninguno.
pub(super) struct Fields {
    place: String,
    fields: Vec<(String, Value)>,
}

impl Fields {
    pub(super) fn new(value: Value, place: &str) -> Result<Self, ReadError> {
        let fields = value.object(place)?;
        let place = place.to_owned();
        Ok(Self { place, fields })
    }

    pub(super) fn optional(&mut self, name: &str) -> Option<(String, Value)> {
        let at = self.fields.iter().position(|field| field.0 == name)?;
        Some((inside(&self.place, name), self.fields.remove(at).1))
    }

    /// El campo y su sitio.
    pub(super) fn take(&mut self, name: &str) -> Result<(String, Value), ReadError> {
        let found = self.optional(name);
        found.ok_or_else(|| invalid(&inside(&self.place, name), ReadProblem::Missing))
    }

    pub(super) fn end(self) -> Result<(), ReadError> {
        match self.fields.first() {
            None => Ok(()),
            Some((name, _)) => Err(invalid(&inside(&self.place, name), ReadProblem::Unknown)),
        }
    }
}
