//! El archivo del proyecto: cuál es, abrirlo y publicar en él.

use std::path::PathBuf;

use unicode_normalization::UnicodeNormalization;
use zka_core::store::{CompositeEntry, Entry, ExternalEntry, Store, StoreError};

use crate::args::Args;
use crate::fail::{Failure, Owner};
use crate::note;
use crate::target::Target;
use crate::text::Lang;

const DEFAULT_NAME: &str = "zka-project.zka";

pub struct Project {
    pub path: PathBuf,
    lang: Lang,
}

impl Project {
    /// `--project`, `ZKA_PROJECT` o el archivo junto al ejecutable.
    pub fn locate(args: &Args, lang: Lang) -> Result<Self, Failure> {
        let chosen = args
            .value("--project")
            .cloned()
            .or_else(|| std::env::var_os("ZKA_PROJECT").filter(|path| !path.is_empty()));
        let path = match chosen {
            Some(path) => path.into(),
            None => std::env::current_exe()?.with_file_name(DEFAULT_NAME),
        };
        Ok(Self { path, lang })
    }

    /// El idioma de lo que se dice.
    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// Un fallo del almacén al crear o abrir este proyecto.
    pub fn failed(&self, error: StoreError) -> Failure {
        Failure::Project {
            path: self.path.clone(),
            error,
        }
    }

    pub fn open(&self) -> Result<Store, Failure> {
        self.store().map_err(|error| self.failed(error))
    }

    /// El almacén del proyecto, migrado antes si es de la versión anterior.
    fn store(&self) -> Result<Store, StoreError> {
        match Store::open(&self.path) {
            Err(StoreError::Outdated) => {
                if Store::migrate(&self.path)? {
                    let what = self.lang.pick(
                        "proyecto migrado al formato 3: se han añadido las tablas de \
                         estadística externa, sin cambiar lo que había; las versiones \
                         anteriores de zka ya no lo abren",
                        "project migrated to format 3: the tables for external statistics \
                         were added, without changing what was there; earlier versions of \
                         zka no longer open it",
                    );
                    note(&format!("{what}: {}", self.path.display()));
                }
                Store::open(&self.path)
            }
            opened => opened,
        }
    }

    /// Las versiones de corpus; ninguna si el proyecto aún no existe.
    pub fn corpora(&self) -> Result<Vec<Entry>, Failure> {
        match self.store() {
            Ok(store) => Ok(store.list()?),
            Err(StoreError::NotFound) => Ok(Vec::new()),
            Err(error) => Err(self.failed(error)),
        }
    }

    /// Las versiones de estadística externa; ninguna si el proyecto aún no existe.
    pub fn externals(&self) -> Result<Vec<ExternalEntry>, Failure> {
        match self.store() {
            Ok(store) => Ok(store.list_external()?),
            Err(StoreError::NotFound) => Ok(Vec::new()),
            Err(error) => Err(self.failed(error)),
        }
    }

    /// Hace `publication`, creando antes el proyecto si no existe. Si falla, el
    /// proyecto que se creó se retira: un fallo no publica nada.
    pub fn publish<T>(
        &self,
        lang: Lang,
        publication: impl FnOnce(&mut Store) -> Result<T, StoreError>,
    ) -> Result<T, Failure> {
        let (mut store, created) = match self.store() {
            Ok(store) => (store, false),
            Err(StoreError::NotFound) => {
                let created = Store::create(&self.path);
                (created.map_err(|error| self.failed(error))?, true)
            }
            Err(error) => return Err(self.failed(error)),
        };
        match publication(&mut store) {
            Ok(published) => {
                if created {
                    let what = lang.pick("proyecto creado", "project created");
                    note(&format!("{what}: {}", self.path.display()));
                }
                Ok(published)
            }
            Err(error) => {
                drop(store);
                if created {
                    let _ = std::fs::remove_file(&self.path);
                }
                Err(error.into())
            }
        }
    }

    /// El proyecto abierto y la versión de corpus que pide el objetivo.
    pub fn corpus(&self, written: &str) -> Result<(Store, Entry), Failure> {
        let store = self.open()?;
        let written = written.strip_prefix("corpus:").unwrap_or(written);
        let wanted = Target::parse(written);
        let mut entries = store.list()?;
        match wanted.position(&entries, |e| (&e.corpus, e.version)) {
            Some(found) => Ok((store, entries.swap_remove(found))),
            None => Err(missing(&store, Owner::Corpus, written, &wanted.name)?),
        }
    }

    /// El proyecto abierto y la versión de compuesto que pide el objetivo.
    pub fn composite(&self, written: &str) -> Result<(Store, CompositeEntry), Failure> {
        let store = self.open()?;
        let written = written.strip_prefix("compose:").unwrap_or(written);
        let wanted = Target::parse(written);
        let mut entries = store.list_composites()?;
        match wanted.position(&entries, |e| (&e.name, e.version)) {
            Some(found) => Ok((store, entries.swap_remove(found))),
            None => Err(missing(&store, Owner::Composite, written, &wanted.name)?),
        }
    }

    /// El proyecto abierto y la versión de estadística externa que pide el
    /// objetivo.
    pub fn external(&self, written: &str) -> Result<(Store, ExternalEntry), Failure> {
        let store = self.open()?;
        let written = written.strip_prefix("external:").unwrap_or(written);
        let wanted = Target::parse(written);
        let mut entries = store.list_external()?;
        match wanted.position(&entries, |e| (&e.name, e.version)) {
            Some(found) => Ok((store, entries.swap_remove(found))),
            None => Err(missing(&store, Owner::External, written, &wanted.name)?),
        }
    }
}

/// Qué decir de algo que no está: `name` en NFC, sin versión.
pub fn missing(
    store: &Store,
    wanted: Owner,
    written: &str,
    name: &str,
) -> Result<Failure, StoreError> {
    let name: String = name.nfc().collect();
    let has = |owner| -> Result<bool, StoreError> {
        Ok(match owner {
            Owner::Corpus => store.list()?.iter().any(|e| e.corpus == name),
            Owner::Composite => store.list_composites()?.iter().any(|c| c.name == name),
            Owner::External => store.list_external()?.iter().any(|e| e.name == name),
        })
    };
    let mut other = None;
    for owner in [Owner::Corpus, Owner::Composite, Owner::External] {
        if owner != wanted && other.is_none() && has(owner)? {
            other = Some(owner);
        }
    }
    let name_exists = has(wanted)?;
    Ok(Failure::Missing {
        wanted,
        written: written.to_owned(),
        name,
        name_exists,
        other,
    })
}
