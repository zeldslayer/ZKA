//! Lo que dice Rust en `ventana/app`, en español. Para el inglés, otro archivo
//! con lo mismo. Lo demás llega escrito de `zka-editor` o está en la interfaz.

pub const NOT_ANSWERING: &str = "La ventana de ZKA no responde. ¿Cerrarla?";
pub const NOT_ANSWERING_WITH_CHANGES: &str = "La ventana de ZKA no responde. ¿Cerrarla? \
     Los cambios sin guardar quedan en la copia de recuperación.";
pub const CLOSE: &str = "Cerrar";
pub const WAIT: &str = "Esperar";

pub const NO_FOLDER: &str = "No se sabe en qué carpeta está el programa.";
pub const CLOSING: &str = "ZKA se está cerrando";
pub const UNKNOWN_KEYBOARD: &str = "teclado desconocido";
pub const NOT_A_FILE: &str = "eso no es un archivo";
pub const ALL_FILES: &str = "Todos los archivos";
pub const KEYBOARD_OR_KLE: &str = "Teclado de ZKA o de KLE";
pub const NO_PREVIOUS_KEYBOARD: &str = "no hay ningún teclado anterior";
pub const KEYBOARD_KIND: &str = "Teclado de ZKA";
pub const SVG_KIND: &str = "Dibujo SVG";
pub const PNG_KIND: &str = "Imagen PNG";
pub const PROJECT_KIND: &str = "Proyecto de ZKA";
pub const NO_PREVIOUS_PROJECT: &str = "no hay ningún proyecto anterior";
pub const CANNOT_CLOSE: &str = "no se puede cerrar la ventana";
pub const DEFAULT_NAME: &str = "teclado";
pub const KLE_KIND: &str = "KLE";
#[cfg(windows)]
pub const ENGINE_INCOMPLETE: &str =
    "La carpeta «motor» está incompleta. Extrae otra vez el ZIP entero.";
#[cfg(windows)]
pub const ENGINE_MISSING: &str = "Este equipo no tiene el motor WebView2 de Microsoft. \
     Usa el ZIP completo de ZKA, que lo lleva dentro.";
#[cfg(windows)]
pub const SYSTEM_ENGINE: &str = "WebView2 del sistema";
#[cfg(not(windows))]
pub const SYSTEM_ENGINE: &str = "WebKitGTK del sistema";

/// Lo que se escribe en la salida de errores.
pub fn said(message: &str) -> String {
    format!("zka: {message}")
}

pub fn cannot_start(error: &impl std::fmt::Display) -> String {
    format!("La ventana no puede arrancar: {error}")
}

pub const NEVER_SEEN: &str = "la ventana no ha llegado a verse";

pub fn cannot_write(file: &std::path::Path, error: &impl std::fmt::Display) -> String {
    format!("no se puede escribir {}: {error}", file.display())
}

#[cfg(test)]
mod tests {
    /// Las frases de este programa están aquí y en ningún otro archivo suyo.
    #[test]
    fn no_other_file_has_its_own_sentences() {
        let sources = [
            ("main.rs", include_str!("main.rs")),
            ("ordenes.rs", include_str!("ordenes.rs")),
            ("motor.rs", include_str!("motor.rs")),
            ("probar.rs", include_str!("probar.rs")),
            ("cierre.rs", include_str!("cierre.rs")),
        ];
        let mut found = Vec::new();
        for (name, source) in sources {
            let code = source.split("#[cfg(test)]").next().unwrap_or_default();
            let code: String = code
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n");
            // Lo que queda entre comillas, que es lo impar al partir.
            let literals = code.replace("\\\"", "'");
            for literal in literals.split('"').skip(1).step_by(2) {
                let words = literal.contains(' ') && literal.chars().any(char::is_alphabetic);
                let switches = literal.starts_with("--");
                if words && !switches {
                    found.push(format!("{name}: {literal}"));
                }
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }
}
