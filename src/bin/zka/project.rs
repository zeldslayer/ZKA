//! El archivo del proyecto: cuál es, abrirlo y publicar en él.

use std::path::PathBuf;

use unicode_normalization::UnicodeNormalization;
use zka_core::files::WriteError;
use zka_core::store::{CompositeEntry, Entry, ExternalEntry, Store, StoreError};

use crate::args::Args;
use crate::fail::{Failure, Owner};
use crate::note;
use crate::output::{self, Destination, Draft, SIDECARS};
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

    /// Hace `publication`, en un proyecto nuevo si no existe.
    pub fn publish<T>(
        &self,
        lang: Lang,
        publication: impl FnOnce(&mut Store) -> Result<T, StoreError>,
    ) -> Result<T, Failure> {
        match self.store() {
            Ok(mut store) => Ok(publication(&mut store)?),
            Err(StoreError::NotFound) => {
                let published = self.create(publication)?;
                let what = lang.pick("proyecto creado", "project created");
                note(&format!("{what}: {}", self.path.display()));
                Ok(published)
            }
            Err(error) => Err(self.failed(error)),
        }
    }

    /// Crea el proyecto con lo que haga `publication`: entero en un temporal, y
    /// solo al final le da su nombre, sin pisar. Si algo falla, o alguien lo ha
    /// creado entretanto, no toca lo que haya con ese nombre.
    pub fn create<T>(
        &self,
        publication: impl FnOnce(&mut Store) -> Result<T, StoreError>,
    ) -> Result<T, Failure> {
        const NAME: &str = "project.zka";
        let draft = self.draft()?;
        let mut store = Store::create(&draft.path(NAME)).map_err(|error| self.failed(error))?;
        let published = publication(&mut store)?;
        // Windows no renombra un archivo abierto.
        drop(store);
        self.publish_draft(draft, NAME)?;
        Ok(published)
    }

    /// Un borrador junto al proyecto, que no existe ni tiene diarios que SQLite
    /// le aplicaría.
    pub fn draft(&self) -> Result<Draft<'_>, Failure> {
        let taken = SIDECARS.iter().copied().chain([""]).any(|suffix| {
            let mut path = self.path.as_os_str().to_owned();
            path.push(suffix);
            std::fs::symlink_metadata(path).is_ok()
        });
        if taken {
            return Err(self.failed(StoreError::AlreadyExists));
        }
        let destination = Destination {
            path: &self.path,
            overwrite: false,
            keep: None,
        };
        output::draft(destination, self.lang)
    }

    /// Da al archivo de ese nombre del borrador el nombre del proyecto.
    pub fn publish_draft(&self, draft: Draft<'_>, name: &str) -> Result<(), Failure> {
        draft.publish(name).map_err(|error| match error {
            WriteError::Exists(_) => self.failed(StoreError::AlreadyExists),
            other => output::failure(other, self.lang),
        })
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

#[cfg(test)]
mod tests {
    //! Lo que pasa mientras se crea un proyecto no se ve desde fuera.
    use super::*;

    fn project(name: &str) -> (Project, PathBuf) {
        let folder = std::env::temp_dir().join(format!("zka-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("p.zka");
        (
            Project {
                path,
                lang: Lang::Es,
            },
            folder,
        )
    }

    #[test]
    fn a_new_project_takes_its_name_only_when_it_is_whole() {
        let (project, folder) = project("entero");
        let seen = project.publish(Lang::Es, |_| Ok(project.path.exists()));
        assert!(!seen.unwrap());
        assert!(project.path.is_file());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_project_created_meanwhile_by_another_is_a_conflict_and_is_not_touched() {
        let (project, folder) = project("ajeno");
        for fails in [false, true] {
            let found = project.publish(Lang::Es, |_| {
                std::fs::write(&project.path, "de otro").unwrap();
                match fails {
                    false => Ok(()),
                    true => Err(StoreError::Busy),
                }
            });
            assert_eq!(found.unwrap_err().code(), 6);
            assert_eq!(std::fs::read_to_string(&project.path).unwrap(), "de otro");
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
            std::fs::remove_file(&project.path).unwrap();
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
}
