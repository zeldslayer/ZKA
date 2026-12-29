//! Lo común de las pruebas de la sesión.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use zka_core::keyboard::{Fingering, Letters, Preset, Size};
use zka_editor::{KeyView, Origin, Session, View};

/// Una carpeta propia que desaparece al soltarla.
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new(name: &str) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("zka-editor-{name}-{}-{next}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub fn files(&self) -> Vec<String> {
        files(&self.0)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn files(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).unwrap();
    let mut found: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    found.sort();
    found
}

/// Una sesión con su carpeta de programa.
pub fn session(name: &str) -> (Session, Folder) {
    let home = Folder::new(name);
    (Session::new(home.0.clone()), home)
}

pub fn iso() -> Origin {
    preset(Preset::Iso)
}

pub fn preset(preset: Preset) -> Origin {
    Origin::Preset {
        preset,
        size: Size::S60,
        letters: preset.letters(),
        fingering: Fingering::Traditional,
    }
}

pub fn without_letters(preset: Preset) -> Origin {
    Origin::Preset {
        preset,
        size: Size::S60,
        letters: Letters::None,
        fingering: Fingering::Traditional,
    }
}

pub fn key<'a>(view: &'a View, id: &str) -> &'a KeyView {
    view.keys.iter().find(|key| key.id == id).unwrap()
}
