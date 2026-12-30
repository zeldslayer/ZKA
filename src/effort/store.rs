//! Los perfiles propios: un archivo por cada uno en `datos/perfiles`, la misma
//! carpeta para la ventana y la consola.

use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

use unicode_normalization::UnicodeNormalization;

use crate::files::{self, Destination};
use crate::keyboard::ReadError;

use super::{valid_name, Factory, Profile, MAX_BYTES};

/// La variable que cambia la carpeta `datos`.
pub const DATA_VARIABLE: &str = "ZKA_DATA";

/// La carpeta `datos`: la de [`DATA_VARIABLE`] o la de junto al programa.
pub fn data_folder(program: &Path, variable: Option<OsString>) -> PathBuf {
    match variable.filter(|value| !value.is_empty()) {
        Some(folder) => PathBuf::from(folder),
        None => program.join("datos"),
    }
}

/// Un perfil propio y su archivo.
#[derive(Debug, Clone)]
pub struct Stored {
    /// El perfil.
    pub profile: Profile,
    /// Dónde está.
    pub path: PathBuf,
}

/// Por qué un archivo de la carpeta no da un perfil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Damage {
    /// Es una carpeta u otra cosa que no se lee.
    NotFile,
    /// No se pudo leer.
    Unreadable(String),
    /// No es un perfil.
    Format(ReadError),
    /// Su nombre ya lo lleva otro.
    Repeated(String),
}

/// Un archivo que no se usa.
#[derive(Debug, Clone)]
pub struct Damaged {
    /// El archivo.
    pub path: PathBuf,
    /// Por qué.
    pub why: Damage,
}

/// Lo que hay en la carpeta.
#[derive(Debug, Clone, Default)]
pub struct Listing {
    /// Los propios, por nombre.
    pub profiles: Vec<Stored>,
    /// Los que no se pueden usar, por archivo.
    pub damaged: Vec<Damaged>,
}

/// Por qué no se hace algo con los perfiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// El nombre no vale.
    Name,
    /// Ya hay uno que se llama así.
    Taken(String),
    /// No hay ninguno que se llame así.
    Missing(String),
    /// Los de fábrica no se modifican.
    Factory(Factory),
    /// En el destino ya hay un archivo, que no se pisa.
    Exists(PathBuf),
    /// El sistema no pudo, con lo que dijo.
    Failed(PathBuf, String),
}

/// El archivo de la carpeta que se cierra mientras se cambia algo; no es un
/// perfil.
const LOCK: &str = ".cerrojo";

/// Los perfiles de una carpeta `datos`.
#[derive(Debug, Clone)]
pub struct Store {
    folder: PathBuf,
}

/// Lo que hace iguales dos nombres: Windows no distingue mayúsculas.
fn folded(name: &str) -> String {
    name.nfc().collect::<String>().to_lowercase()
}

/// El de fábrica que se llama así, por su id o por sus nombres.
pub fn factory_named(name: &str) -> Option<Factory> {
    let wanted = folded(name);
    Factory::ALL.into_iter().find(|own| {
        let mut names = own.names().into_iter().chain([own.id()]);
        names.any(|name| folded(name) == wanted)
    })
}

/// El nombre de archivo, sin extensión, que vale en Windows.
fn stem(name: &str) -> String {
    let forbidden = |c: char| c.is_control() || "<>:\"/\\|?*".contains(c);
    let mut stem: String = name
        .chars()
        .map(|c| if forbidden(c) { '_' } else { c })
        .collect();
    // Ni oculto ni acabado en punto.
    if stem.starts_with('.') {
        stem.replace_range(..1, "_");
    }
    if stem.ends_with('.') {
        stem.pop();
        stem.push('_');
    }
    let base = stem.split('.').next().unwrap_or("").to_ascii_uppercase();
    let base = base.trim_end();
    let numbered = |prefix: &str| {
        let rest = base.strip_prefix(prefix);
        rest.is_some_and(|rest| rest.chars().count() == 1 && "123456789¹²³".contains(rest))
    };
    if ["CON", "PRN", "AUX", "NUL"].contains(&base) || numbered("COM") || numbered("LPT") {
        stem.insert(0, '_');
    }
    stem
}

fn failed(path: &Path, error: impl std::fmt::Display) -> StoreError {
    StoreError::Failed(path.to_owned(), error.to_string())
}

impl Store {
    /// Los de la carpeta `datos`.
    pub fn new(data: &Path) -> Self {
        Self {
            folder: data.join("perfiles"),
        }
    }

    /// Dónde están.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Lo que hay: un archivo dañado no impide usar los demás.
    pub fn list(&self) -> Listing {
        let mut found = Listing::default();
        let entries = match std::fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return found,
            Err(error) => {
                found.damaged.push(Damaged {
                    path: self.folder.clone(),
                    why: Damage::Unreadable(error.to_string()),
                });
                return found;
            }
        };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| {
                let extension = path.extension();
                extension.is_some_and(|e| e.eq_ignore_ascii_case("json"))
            })
            .collect();
        paths.sort();
        for path in paths {
            let read = match std::fs::metadata(&path) {
                Ok(found) if !found.is_file() => Err(Damage::NotFile),
                _ => files::read(&path, MAX_BYTES)
                    .map_err(|error| Damage::Unreadable(error.to_string())),
            };
            let read =
                read.and_then(|bytes| Profile::from_json(&bytes).map_err(Damage::Format))
                    .and_then(|profile| {
                        let taken = factory_named(&profile.name).is_some()
                            || found.profiles.iter().any(|stored| {
                                folded(&stored.profile.name) == folded(&profile.name)
                            });
                        match taken {
                            true => Err(Damage::Repeated(profile.name)),
                            false => Ok(profile),
                        }
                    });
            match read {
                Ok(profile) => found.profiles.push(Stored { profile, path }),
                Err(why) => found.damaged.push(Damaged { path, why }),
            }
        }
        found
            .profiles
            .sort_by_cached_key(|stored| folded(&stored.profile.name));
        found
    }

    /// Los archivos que no se usan y que corresponden a ese nombre: el que se
    /// llamaría así o el que dice ese nombre y lo repite.
    pub fn damaged_named(&self, name: &str) -> Vec<Damaged> {
        let wanted = folded(name);
        let file = folded(&stem(name));
        let mut damaged = self.list().damaged;
        damaged.retain(|it| {
            let found = it.path.file_stem().and_then(|stem| stem.to_str());
            let found = found.map(folded).unwrap_or_default();
            // Sin el número que se añade a un nombre de archivo ya ocupado.
            let numbered = found.strip_prefix(&file).is_some_and(|rest| {
                let digits = rest.strip_prefix(" (").and_then(|r| r.strip_suffix(')'));
                digits.is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))
            });
            let says = matches!(&it.why, Damage::Repeated(other) if folded(other) == wanted);
            found == file || numbered || says
        });
        damaged
    }

    /// El que se llama así, propio o de fábrica por su id o su nombre.
    pub fn find(&self, name: &str) -> Result<Profile, StoreError> {
        if let Some(found) = factory_named(name) {
            return Ok(Profile::factory(found));
        }
        Ok(self.own(name)?.profile)
    }

    /// El propio que se llama así.
    fn own(&self, name: &str) -> Result<Stored, StoreError> {
        let wanted = folded(name);
        let mut found = self.list().profiles.into_iter();
        let stored = found.find(|stored| folded(&stored.profile.name) == wanted);
        stored.ok_or_else(|| match factory_named(name) {
            Some(factory) => StoreError::Factory(factory),
            None => StoreError::Missing(name.to_owned()),
        })
    }

    /// Falla si ese nombre no vale para uno nuevo.
    pub fn free(&self, name: &str) -> Result<(), StoreError> {
        if !valid_name(name) {
            return Err(StoreError::Name);
        }
        match self.own(name) {
            Err(StoreError::Missing(_)) => Ok(()),
            _ => Err(StoreError::Taken(name.to_owned())),
        }
    }

    /// Mientras viva lo que devuelve, ningún otro programa cambia los perfiles.
    /// El cerrojo es del sistema: se suelta solo si el programa se cierra.
    fn lock(&self) -> Result<File, StoreError> {
        std::fs::create_dir_all(&self.folder).map_err(|error| failed(&self.folder, error))?;
        let path = self.folder.join(LOCK);
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .and_then(|file| file.lock().map(|()| file));
        file.map_err(|error| failed(&path, error))
    }

    /// La ruta libre para ese nombre.
    fn path_for(&self, name: &str) -> PathBuf {
        let stem = stem(name);
        let taken: Vec<String> = std::fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .filter_map(|entry| Some(folded(entry.ok()?.file_name().to_str()?)))
            .collect();
        let mut file = format!("{stem}.json");
        let mut next = 2;
        while taken.contains(&folded(&file)) {
            file = format!("{stem} ({next}).json");
            next += 1;
        }
        self.folder.join(file)
    }

    /// Con el cerrojo ya puesto, que crea la carpeta.
    fn write(&self, path: &Path, profile: &Profile, overwrite: bool) -> Result<(), StoreError> {
        let destination = Destination {
            path,
            overwrite,
            keep: None,
        };
        let content = profile.to_json();
        files::write(destination, |out| {
            std::io::Write::write_all(out, content.as_bytes())
        })
        .map_err(|error| match error {
            files::WriteError::Failed(path, error) => failed(&path, error),
            files::WriteError::Exists(path) => StoreError::Exists(path),
            other => failed(path, format!("{other:?}")),
        })
    }

    /// Guarda uno nuevo.
    pub fn create(&self, profile: &Profile) -> Result<(), StoreError> {
        let _lock = self.lock()?;
        self.free(&profile.name)?;
        self.write(&self.path_for(&profile.name), profile, false)
    }

    /// Reemplaza el propio que se llama como él.
    pub fn save(&self, profile: &Profile) -> Result<(), StoreError> {
        if profile.is_factory() {
            return Err(StoreError::Factory(profile.base));
        }
        let _lock = self.lock()?;
        let stored = self.own(&profile.name)?;
        self.write(&stored.path, profile, true)
    }

    /// Lee uno propio, lo cambia y lo escribe sin que nadie lo cambie entre
    /// medias. Si `change` se rinde, no se escribe nada y ese error se entrega.
    pub fn update<E>(
        &self,
        name: &str,
        change: impl FnOnce(&mut Profile) -> Result<(), E>,
    ) -> Result<Result<Profile, E>, StoreError> {
        let _lock = self.lock()?;
        let Stored { mut profile, path } = self.own(name)?;
        if let Err(given_up) = change(&mut profile) {
            return Ok(Err(given_up));
        }
        self.write(&path, &profile, true)?;
        Ok(Ok(profile))
    }

    /// Cambia el nombre de uno propio, y el de su archivo.
    pub fn rename(&self, name: &str, new: &str) -> Result<(), StoreError> {
        let _lock = self.lock()?;
        let Stored { mut profile, path } = self.own(name)?;
        if !valid_name(new) {
            return Err(StoreError::Name);
        }
        let same = folded(name) == folded(new);
        if !same {
            self.free(new)?;
        }
        profile.name = new.to_owned();
        if same {
            let renamed = self.folder.join(format!("{}.json", stem(new)));
            let moves = renamed != path
                && folded(&renamed.to_string_lossy()) == folded(&path.to_string_lossy());
            // Donde se distinguen las mayúsculas puede haber otro en el destino.
            if moves && renamed.symlink_metadata().is_ok() && !files::same_file(&renamed, &path) {
                return Err(StoreError::Exists(renamed));
            }
            // En Windows es el mismo archivo: se reescribe y cambia de nombre.
            self.write(&path, &profile, true)?;
            if moves {
                std::fs::rename(&path, &renamed).map_err(|error| failed(&path, error))?;
            }
            return Ok(());
        }
        self.write(&self.path_for(new), &profile, false)?;
        std::fs::remove_file(&path).map_err(|error| failed(&path, error))
    }

    /// Borra uno propio.
    pub fn delete(&self, name: &str) -> Result<(), StoreError> {
        let _lock = self.lock()?;
        let stored = self.own(name)?;
        std::fs::remove_file(&stored.path).map_err(|error| failed(&stored.path, error))
    }
}
