//! Por qué el modelo rechaza un cambio o no se lee un archivo de teclado.

use super::foreign::cited;
use super::Lang;
use crate::keyboard::{KeyboardError, Preset, ReadError, ReadProblem, Refusal, Size};

/// Por qué no combina lo pedido, y con qué sí.
pub fn refusal_words(refusal: &Refusal, lang: Lang) -> String {
    let shapes = |wanted: Vec<Preset>| {
        let names: Vec<&str> = wanted.into_iter().map(Preset::name).collect();
        names.join(" ")
    };
    match *refusal {
        Refusal::Size { shape, size } => {
            let sizes: Vec<&str> = shape.sizes().iter().copied().map(Size::name).collect();
            let (shape, size, sizes) = (shape.name(), size.name(), sizes.join(" "));
            lang.pick(
                format!("{shape} no tiene el tamaño {size}; tiene: {sizes}"),
                format!("{shape} has no size {size}; it has: {sizes}"),
            )
        }
        Refusal::Letters { shape, letters } => {
            let (shape, fits) = (shape.name(), shapes(letters.shapes()));
            let letters = letters.name();
            lang.pick(
                format!("{letters} no va en {shape}; va en: {fits}"),
                format!("{letters} does not go on {shape}; it goes on: {fits}"),
            )
        }
        Refusal::Symmetric { .. } => keyboard_error(&KeyboardError::NoSymmetric, lang),
    }
}

/// Qué invariante de un teclado no se cumple.
pub fn keyboard_error(error: &KeyboardError, lang: Lang) -> String {
    let fixed = |es: &str, en: &str| lang.pick(es, en).to_owned();
    let named = |es: &str, en: &str, what: &str| format!("{}: {}", lang.pick(es, en), cited(what));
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
            format!("tecla {}: {field} fuera de sus límites", cited(id)),
            format!("key {}: {field} out of range", cited(id)),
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
        KeyboardError::Combination(refusal) => refusal_words(refusal, lang),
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
            format!("{what}: {}", cited(name))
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

/// Como [`read_error`], de un archivo de perfil de esfuerzo.
pub fn profile_read_error(error: &ReadError, lang: Lang) -> String {
    match error {
        ReadError::Format(found) => {
            let what = lang.pick(
                "no es un perfil de esfuerzo, sino",
                "it is not an effort profile but",
            );
            format!("{what} \"{}\"", cited(found))
        }
        ReadError::Version(found) => {
            let what = lang.pick(
                "este programa no admite esta versión de perfil",
                "this program does not support this profile version",
            );
            format!("{what}: {}", cited(found))
        }
        other => read_error(other, lang),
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
            format!("{what} \"{}\"", cited(found))
        }
        ReadError::Version(found) => {
            let what = lang.pick(
                "este programa no admite esta versión de teclado",
                "this program does not support this keyboard version",
            );
            format!("{what}: {}", cited(found))
        }
        ReadError::Invalid { place, problem } => {
            let problem = read_problem(problem, lang);
            match place.as_str() {
                "" => problem,
                place => format!("{}: {problem}", cited(place)),
            }
        }
    }
}
