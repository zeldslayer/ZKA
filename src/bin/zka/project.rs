//! El archivo del proyecto: cuál es, abrirlo y publicar en él.

use std::path::PathBuf;

use zka_core::store::{CompositeEntry, Entry, Store, StoreError};

use crate::args::Args;
use crate::fail::Failure;
use crate::note;
use crate::target::Target;
use crate::text::Lang;

const DEFAULT_NAME: &str = "zka-project.zka";

pub struct Project {
    pub path: PathBuf,
}

impl Project {
    /// `--project`, `ZKA_PROJECT` o el archivo junto al ejecutable.
    pub fn locate(args: &Args) -> Result<Self, Failure> {
        let chosen = args
            .value("--project")
            .cloned()
            .or_else(|| std::env::var_os("ZKA_PROJECT").filter(|path| !path.is_empty()));
        let path = match chosen {
            Some(path) => path.into(),
            None => std::env::current_exe()?.with_file_name(DEFAULT_NAME),
        };
        Ok(Self { path })
    }

    pub fn open(&self) -> Result<Store, Failure> {
        Ok(Store::open(&self.path)?)
    }

    /// Las versiones de corpus; ninguna si el proyecto aún no existe.
    pub fn corpora(&self) -> Result<Vec<Entry>, Failure> {
        match Store::open(&self.path) {
            Ok(store) => Ok(store.list()?),
            Err(StoreError::NotFound) => Ok(Vec::new()),
            Err(error) => Err(error.into()),
        }
    }

    /// Hace `publication`, creando antes el proyecto si no existe. Si falla, el
    /// proyecto que se creó se retira: un fallo no publica nada.
    pub fn publish<T>(
        &self,
        lang: Lang,
        publication: impl FnOnce(&mut Store) -> Result<T, StoreError>,
    ) -> Result<T, Failure> {
        let (mut store, created) = match Store::open(&self.path) {
            Ok(store) => (store, false),
            Err(StoreError::NotFound) => (Store::create(&self.path)?, true),
            Err(error) => return Err(error.into()),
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
        let wanted = Target::parse(written.strip_prefix("corpus:").unwrap_or(written));
        let mut entries = store.list()?;
        let found = wanted.position(&entries, |e| (&e.corpus, e.version));
        let entry = entries.swap_remove(found.ok_or(StoreError::UnknownProfile)?);
        Ok((store, entry))
    }

    /// El proyecto abierto y la versión de compuesto que pide el objetivo.
    pub fn composite(&self, written: &str) -> Result<(Store, CompositeEntry), Failure> {
        let store = self.open()?;
        let wanted = Target::parse(written.strip_prefix("compose:").unwrap_or(written));
        let mut entries = store.list_composites()?;
        let found = wanted.position(&entries, |e| (&e.name, e.version));
        let entry = entries.swap_remove(found.ok_or(StoreError::UnknownProfile)?);
        Ok((store, entry))
    }
}
