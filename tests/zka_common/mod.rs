//! Carpetas temporales y ejecución del binario `zka`.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Carpeta vacía y propia, con espacios y tildes en el nombre.
pub struct Dir(pub PathBuf);

impl Dir {
    pub fn new(name: &str) -> Self {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("zka pruebas ñ")
            .join(format!("{name} {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub fn write(&self, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path(name);
        std::fs::write(&path, content).unwrap();
        path
    }

    /// `zka` en esta carpeta, con su proyecto y sin variables heredadas.
    pub fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_zka"));
        command
            .current_dir(&self.0)
            .env_remove("ZKA_LANG")
            .env("ZKA_PROJECT", "proyecto de prueba.zka");
        command
    }

    pub fn run(&self, arguments: &[&str]) -> Output {
        self.command().args(arguments).output().unwrap()
    }

    /// La salida estándar de una orden que debe terminar bien.
    pub fn ok(&self, arguments: &[&str]) -> String {
        let output = self.run(arguments);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{arguments:?}: {}",
            stderr(&output)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    /// El canal de errores de una orden que debe fallar con ese código.
    pub fn fails(&self, code: i32, arguments: &[&str]) -> String {
        let output = self.run(arguments);
        let message = stderr(&output);
        assert_eq!(output.status.code(), Some(code), "{arguments:?}: {message}");
        assert!(output.stdout.is_empty(), "{arguments:?}");
        assert!(!message.is_empty(), "{arguments:?}");
        message
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Filas de una tabla `--plain`, sin el encabezado, con las columnas unidas por `|`.
pub fn rows(table: &str) -> Vec<String> {
    table
        .lines()
        .skip(1)
        .map(|line| line.replace('\t', "|"))
        .collect()
}

/// Ningún texto español: ni tildes ni palabras frecuentes.
pub fn assert_english(text: &str) {
    assert!(!text.contains(|c| "áéíóúñÁÉÍÓÚÑ¿¡«»".contains(c)), "{text}");
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphabetic()).collect();
    for spanish in [
        "el",
        "la",
        "los",
        "las",
        "de",
        "del",
        "que",
        "uso",
        "no",
        "se",
        "es",
        "un",
        "una",
        "con",
        "archivo",
        "nombre",
        "falta",
        "orden",
        "grafemas",
        "documentos",
    ] {
        // `no` también es inglés.
        assert!(
            spanish == "no" || !words.contains(&spanish),
            "{spanish}: {text}"
        );
    }
}
