//! Los perfiles de esfuerzo de la ventana: el que está en uso y los que hay.

use std::path::Path;

use serde::Serialize;
use zka_core::effort::{Factory, Profile, Store};
use zka_core::presentation::{
    damage_sentence, effort_sentence, factory_name, factory_origin, profile_name, store_error,
};

use crate::preferences;
use crate::problem::Problem;
use crate::words::WRITER;
use crate::Session;

/// El perfil recordado; si ya no está, «Equilibrado» y lo que hay que decir.
pub(crate) fn remembered(home: &Path) -> (Profile, Option<String>) {
    let Some(name) = preferences::effort(home) else {
        return (Profile::default(), None);
    };
    match Store::new(home).find(&name) {
        Ok(found) => (found, None),
        Err(error) => {
            let why = store_error(WRITER, &error);
            let said = format!("Se usa el perfil «Equilibrado»: {why}.");
            (Profile::default(), Some(said))
        }
    }
}

/// Un perfil que se puede elegir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProfileChoice {
    /// Con qué pedirlo: el id de uno de fábrica o el nombre de uno propio.
    pub id: String,
    /// Cómo se llama.
    pub name: String,
}

/// Lo que se puede elegir en «Opciones».
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Profiles {
    /// El que está en uso.
    pub chosen: String,
    /// Los de fábrica.
    pub factory: Vec<ProfileChoice>,
    /// Los propios, por nombre.
    pub own: Vec<ProfileChoice>,
    /// De dónde sale el que está en uso y qué son sus cifras.
    pub about: String,
    /// Los archivos que no se pueden usar, y por qué.
    pub damaged: Vec<String>,
}

/// De dónde sale un perfil.
fn origin(profile: &Profile) -> String {
    match profile.is_factory() {
        true => factory_origin(WRITER, profile.base).to_owned(),
        false => format!(
            "Perfil tuyo, copiado de «{}».",
            factory_name(WRITER, profile.base)
        ),
    }
}

impl Session {
    /// Los perfiles que hay y el que está en uso.
    pub fn profiles(&self) -> Profiles {
        let listing = Store::new(&self.home).list();
        let choice = |profile: &Profile| ProfileChoice {
            id: profile.name.clone(),
            name: profile_name(WRITER, profile),
        };
        let damaged = listing.damaged.iter().map(|it| {
            let why = damage_sentence(WRITER, &it.why);
            format!("No se puede usar un perfil: {}: {why}", it.path.display())
        });
        Profiles {
            chosen: self.profile.name.clone(),
            factory: Factory::ALL
                .map(|factory| choice(&Profile::factory(factory)))
                .into(),
            own: listing
                .profiles
                .iter()
                .map(|it| choice(&it.profile))
                .collect(),
            about: format!("{} {}", origin(&self.profile), effort_sentence(WRITER)),
            damaged: damaged.collect(),
        }
    }

    /// Usa el perfil que se llama así y lo recuerda.
    pub fn use_profile(&mut self, name: &str) -> Result<(), Problem> {
        let found = Store::new(&self.home).find(name);
        let found = found.map_err(|error| Problem::refused(store_error(WRITER, &error)))?;
        self.unsaved_profile = preferences::set_effort(&self.home, &found.name);
        self.profile = found;
        self.recompute();
        Ok(())
    }
}
