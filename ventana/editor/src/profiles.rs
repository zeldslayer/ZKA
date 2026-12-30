//! Los perfiles de esfuerzo de la ventana: el que está en uso y los que hay.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use zka_core::effort::{
    parse_hundredths, written, Factory, Formula, Profile, SetError, Store, StoreError, CELLS,
    TABLES, WHOLE_TARGET,
};
use zka_core::evaluation::{key_effort, key_parts, KeyParts};
use zka_core::keyboard::{Finger, Keyboard, Level, Slot};
use zka_core::presentation::number::Value;
use zka_core::presentation::{
    damage_sentence, effort_sentence, factory_name, factory_origin, finger_name, formula_name,
    profile_name, set_error, store_error,
};

use crate::preferences;
use crate::problem::Problem;
use crate::view::face;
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

fn refused(error: StoreError) -> Problem {
    Problem::refused(store_error(WRITER, &error))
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

/// Lo que hay escrito en la ventana de un perfil.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    /// `sum`, `straight` o `log`.
    pub formula: String,
    /// Cada valor por su clave, la de `zka effort set`; los del objetivo,
    /// `target.LP`… si el perfil lo lleva.
    pub values: BTreeMap<String, String>,
}

/// Un perfil abierto en su ventana.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProfileSheet {
    /// Con qué pedirlo.
    pub id: String,
    /// Cómo se llama.
    pub name: String,
    /// Es de fábrica: no se edita.
    pub factory: bool,
    /// Es el que está en uso.
    pub in_use: bool,
    /// De dónde sale.
    pub about: String,
    /// Las fórmulas que hay.
    pub formulas: Vec<ProfileChoice>,
    /// Sus valores.
    pub draft: Draft,
}

/// La clave de cada valor suelto y lo que vale.
fn values(profile: &Profile) -> Vec<(String, u32)> {
    let fingers =
        Finger::ALL.map(|finger| (finger.code().to_owned(), profile.fingers[finger as usize]));
    let movements = [
        ("up", profile.up),
        ("down", profile.down),
        ("side", profile.side),
    ];
    let tables = [
        profile.same_finger,
        profile.pinky_ring,
        profile.ring_middle,
        profile.middle_index,
    ];
    let cells = TABLES.iter().zip(tables).flat_map(|(table, found)| {
        CELLS
            .iter()
            .zip(found)
            .map(move |(cell, value)| (format!("{table}.{cell}"), value))
    });
    let target = profile.target.into_iter().flat_map(|target| {
        Finger::ALL.map(|finger| (format!("target.{}", finger.code()), target[finger as usize]))
    });
    fingers
        .into_iter()
        .chain(movements.map(|(key, value)| (key.to_owned(), value)))
        .chain(cells)
        .chain([("lsb".to_owned(), profile.lsb)])
        .chain(target)
        .collect()
}

fn draft(profile: &Profile) -> Draft {
    // Como se escribe en la ventana, con coma.
    let said = |value: u32| written(value).replace('.', ",");
    Draft {
        formula: profile.formula.id().to_owned(),
        values: values(profile)
            .into_iter()
            .map(|(key, value)| (key, said(value)))
            .collect(),
    }
}

/// Lo que se dice de lo escrito antes de guardarlo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Checked {
    /// Qué está mal, por la clave de su casilla; `target`, la suma.
    pub errors: BTreeMap<String, String>,
    /// La fórmula, con sus palabras.
    pub words: &'static str,
    /// La cuenta de una tecla del teclado abierto; `None` sin ninguna de la
    /// que hacerla.
    pub example: Option<String>,
}

fn words(formula: Formula) -> &'static str {
    match formula {
        Formula::Sum => "peso del dedo × (1 + vertical + lateral)",
        Formula::Straight => "peso del dedo × (1 + √(vertical² + lateral²))",
        Formula::Log => "peso del dedo × (1 + log₂(1 + √(vertical² + lateral²)))",
    }
}

/// La tecla del índice izquierdo que más se aparta del reposo, que se mueve en
/// las dos direcciones; si no la hay, la de cualquier dedo.
fn example(keyboard: &Keyboard, profile: &Profile) -> Option<String> {
    let rank = |it: &KeyParts| (it.finger == Finger::Li, it.vertical + it.lateral);
    let mut chosen: Option<(&str, KeyParts)> = None;
    for key in keyboard.keys() {
        let Some(found) = key_parts(keyboard, profile, &key.id) else {
            continue;
        };
        let both = found.vertical > 0.0 && found.lateral > 0.0;
        if both
            && chosen
                .as_ref()
                .is_none_or(|(_, best)| rank(&found) > rank(best))
        {
            chosen = Some((&key.id, found));
        }
    }
    let (id, found) = chosen?;
    let effort = key_effort(keyboard, profile, id)?;
    let said = |value: f64| WRITER.format.percent(Value::Float(value / 100.0));
    let slot = Slot {
        layer: None,
        level: Level::Plain,
    };
    let legend = keyboard.effective(id, slot);
    let named = legend.map_or_else(String::new, |legend| format!("«{}» ", face(&legend).0));
    let finger = finger_name(WRITER, found.finger);
    let finger = finger.split(" (").next().unwrap_or_default().to_lowercase();
    let weight = said(profile.finger(found.finger));
    let (v, l) = (said(found.vertical), said(found.lateral));
    let sum = match profile.formula {
        Formula::Sum => format!("1 + {v} + {l}"),
        Formula::Straight => format!("1 + √({v}² + {l}²)"),
        Formula::Log => format!("1 + log₂(1 + √({v}² + {l}²))"),
    };
    Some(format!(
        "Con el teclado abierto, {named}({id}), {finger}: peso {weight}, vertical {v} y lateral \
         {l}. {weight} × ({sum}) = {}.",
        said(effort)
    ))
}

/// `profile` con lo escrito, y lo que no vale de ello.
fn applied(mut profile: Profile, draft: &Draft) -> (Profile, BTreeMap<String, String>) {
    let mut errors = BTreeMap::new();
    let mut set = |profile: &mut Profile, key: &str, value: &str| {
        if let Err(error) = profile.set(key, &[value]) {
            errors.insert(key.to_owned(), set_error(WRITER, error));
        }
    };
    set(&mut profile, "formula", &draft.formula);
    let mut target = Vec::new();
    for (key, value) in &draft.values {
        match key.starts_with("target.") {
            false => set(&mut profile, key, value.trim()),
            true => target.push(key),
        }
    }
    if target.is_empty() {
        profile.target = None;
        return (profile, errors);
    }
    // Cada objetivo por su casilla; la suma, con los diez buenos.
    let mut wrong = false;
    let written = Finger::ALL.map(|finger| {
        let key = format!("target.{}", finger.code());
        let value = draft.values.get(&key).map_or("", |value| value.trim());
        if parse_hundredths(value).is_none_or(|found| found > WHOLE_TARGET) {
            errors.insert(key, set_error(WRITER, SetError::Percent));
            wrong = true;
        }
        value
    });
    if !wrong {
        if let Err(error) = profile.set("target", &written) {
            errors.insert("target".to_owned(), set_error(WRITER, error));
        }
    }
    (profile, errors)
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
    fn found(&self, name: &str) -> Result<Profile, Problem> {
        let found = Store::new(&self.home).find(name);
        found.map_err(refused)
    }

    /// Un perfil, para verlo o editarlo.
    pub fn profile_sheet(&self, id: &str) -> Result<ProfileSheet, Problem> {
        let profile = self.found(id)?;
        let formulas = Formula::ALL.map(|formula| ProfileChoice {
            id: formula.id().to_owned(),
            name: formula_name(WRITER, formula).to_owned(),
        });
        Ok(ProfileSheet {
            id: profile.id().to_owned(),
            name: profile_name(WRITER, &profile),
            factory: profile.is_factory(),
            in_use: profile.id() == self.profile.id(),
            about: origin(&profile),
            formulas: formulas.into(),
            draft: draft(&profile),
        })
    }

    /// Lo que no vale de lo escrito en ese perfil.
    pub fn check_profile(&self, id: &str, draft: &Draft) -> Result<Checked, Problem> {
        let (profile, errors) = applied(self.found(id)?, draft);
        let document = self.document.as_ref();
        Ok(Checked {
            errors,
            words: words(profile.formula),
            example: document.and_then(|document| example(&document.keyboard, &profile)),
        })
    }

    /// Guarda lo escrito en un perfil propio; si es el que está en uso, se
    /// recalcula.
    pub fn save_profile(&mut self, id: &str, draft: &Draft) -> Result<(), Problem> {
        let (profile, errors) = applied(self.found(id)?, draft);
        if let Some(why) = errors.into_values().next() {
            return Err(Problem::refused(why));
        }
        self.keep_profile(profile)
    }

    fn keep_profile(&mut self, profile: Profile) -> Result<(), Problem> {
        if profile.is_factory() {
            return Err(refused(StoreError::Factory(profile.base)));
        }
        Store::new(&self.home).save(&profile).map_err(refused)?;
        if profile.id() == self.profile.id() {
            self.profile = profile;
            self.recompute();
        }
        Ok(())
    }

    /// Uno nuevo con los valores del que se diga, de fábrica o propio; da con
    /// qué pedirlo.
    pub fn copy_profile(&mut self, id: &str, name: &str) -> Result<String, Problem> {
        let copy = Profile {
            name: name.to_owned(),
            ..self.found(id)?
        };
        Store::new(&self.home).create(&copy).map_err(refused)?;
        Ok(copy.name)
    }

    /// Cambia el nombre de uno propio.
    pub fn rename_profile(&mut self, id: &str, name: &str) -> Result<String, Problem> {
        let old = self.found(id)?;
        Store::new(&self.home)
            .rename(old.id(), name)
            .map_err(refused)?;
        if old.id() == self.profile.id() {
            self.use_profile(name)?;
        }
        Ok(name.to_owned())
    }

    /// Devuelve a uno propio la fórmula y los pesos del de fábrica del que
    /// salió.
    pub fn reset_profile(&mut self, id: &str) -> Result<(), Problem> {
        let mut profile = self.found(id)?;
        profile.reset();
        self.keep_profile(profile)
    }

    /// Borra uno propio; si era el que estaba en uso, se vuelve a «Equilibrado»
    /// y se dice.
    pub fn delete_profile(&mut self, id: &str) -> Result<Vec<String>, Problem> {
        let gone = self.found(id)?;
        Store::new(&self.home).delete(gone.id()).map_err(refused)?;
        if gone.id() != self.profile.id() {
            return Ok(Vec::new());
        }
        self.use_profile(Factory::default().id())?;
        Ok(vec![format!(
            "Se usa el perfil «{}»: «{}» se ha borrado.",
            factory_name(WRITER, Factory::default()),
            profile_name(WRITER, &gone)
        )])
    }

    /// Los perfiles que hay y el que está en uso.
    pub fn profiles(&self) -> Profiles {
        let listing = Store::new(&self.home).list();
        let choice = |profile: &Profile| ProfileChoice {
            id: profile.id().to_owned(),
            name: profile_name(WRITER, profile),
        };
        let damaged = listing.damaged.iter().map(|it| {
            let why = damage_sentence(WRITER, &it.why);
            format!("No se puede usar un perfil: {}: {why}", it.path.display())
        });
        Profiles {
            chosen: self.profile.id().to_owned(),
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
        let found = self.found(name)?;
        self.unsaved_profile = preferences::set_effort(&self.home, found.id());
        self.profile = found;
        self.recompute();
        Ok(())
    }
}
