//! U14-B §2: los perfiles y su archivo.

use std::path::{Path, PathBuf};
use zka_core::effort::{Factory, Formula, Profile, SetError, Store, StoreError};
use zka_core::keyboard::{ReadError, ReadProblem};

/// Escrito a mano, con todo distinto para que nada se confunda.
const MINE: &str = r#"{"format":"ZKA-EFFORT","version":1,"name":"Mío","copied_from":"light",
 "formula":"log",
 "fingers":{"LP":1.25,"LR":1.5,"LM":1,"LI":0.9,"LT":0,"RT":10,"RI":1.01,"RM":1.02,"RR":1.03,"RP":1.04},
 "movements":{"up":1.1,"down":1.2,"side":2.50},
 "penalties":{"same_finger":[1,2,3],"pinky_ring":[4,5,6],"ring_middle":[7,8,9],
  "middle_index":[0.1,0.2,0.3],"lsb":0.4},
 "target":{"LP":8,"LR":10,"LM":12,"LI":12.5,"LT":7.5,"RT":7.5,"RI":12.5,"RM":12,"RR":10,"RP":8}}"#;

fn mine() -> Profile {
    let mut profile = Profile::factory(Factory::Light);
    profile.name = "Mío".to_owned();
    profile.formula = Formula::Log;
    profile.fingers = [125, 150, 100, 90, 0, 1000, 101, 102, 103, 104];
    (profile.up, profile.down, profile.side) = (110, 120, 250);
    profile.same_finger = [100, 200, 300];
    profile.pinky_ring = [400, 500, 600];
    profile.ring_middle = [700, 800, 900];
    profile.middle_index = [10, 20, 30];
    profile.lsb = 40;
    profile.target = Some([800, 1000, 1200, 1250, 750, 750, 1250, 1200, 1000, 800]);
    profile
}

#[test]
fn a_profile_file_is_read_and_written_back() {
    assert_eq!(Profile::from_json(MINE.as_bytes()), Ok(mine()));
    let written = mine().to_json();
    assert_eq!(Profile::from_json(written.as_bytes()), Ok(mine()));
    assert!(written.ends_with('\n'));
    let mut without = mine();
    without.target = None;
    assert!(!without.to_json().contains("target"));
    assert_eq!(
        Profile::from_json(without.to_json().as_bytes()),
        Ok(without)
    );
}

#[track_caller]
fn refused(change: (&str, &str), place: &str, problem: ReadProblem) {
    assert!(MINE.contains(change.0), "{}", change.0);
    let written = MINE.replacen(change.0, change.1, 1);
    let expected = ReadError::Invalid {
        place: place.to_owned(),
        problem,
    };
    assert_eq!(Profile::from_json(written.as_bytes()), Err(expected));
}

#[test]
fn what_is_not_of_the_format_is_refused_saying_where() {
    use ReadProblem::*;
    refused(("\"LP\":1.25", "\"LP\":10.01"), "fingers.LP", Value);
    refused(("\"LP\":1.25", "\"LP\":1.255"), "fingers.LP", Value);
    refused(("\"LP\":1.25", "\"LP\":-1"), "fingers.LP", Value);
    refused(("\"LP\":1.25", "\"LP\":\"1\""), "fingers.LP", Type);
    refused(("\"LP\":1.25,", ""), "fingers.LP", Missing);
    refused(
        ("\"up\":1.1", "\"up\":1.1,\"back\":1"),
        "movements.back",
        Unknown,
    );
    refused(("[1,2,3]", "[1,2]"), "penalties.same_finger", Type);
    refused(("[4,5,6]", "[4,5,11]"), "penalties.pinky_ring[2]", Value);
    refused(("\"log\"", "\"cubic\""), "formula", Value);
    refused(("\"light\"", "\"mine\""), "copied_from", Value);
    refused(("\"LP\":8", "\"LP\":8.01"), "target", Value);
    refused(("\"Mío\"", "\"\""), "name", Value);
    refused(("\"Mío\"", "\" Mío\""), "name", Value);
    refused(
        ("\"Mío\"", &format!("\"{}\"", "a".repeat(61))),
        "name",
        Value,
    );
}

#[test]
fn another_format_version_or_size_is_refused() {
    let read = |text: String| Profile::from_json(text.as_bytes());
    let other = MINE.replace("ZKA-EFFORT", "ZKA-KEYBOARD");
    assert_eq!(
        read(other),
        Err(ReadError::Format("ZKA-KEYBOARD".to_owned()))
    );
    let newer = MINE.replace("\"version\":1", "\"version\":2");
    assert_eq!(read(newer), Err(ReadError::Version("2".to_owned())));
    let huge = format!("{MINE}{}", " ".repeat(70_000));
    assert_eq!(read(huge), Err(ReadError::TooLarge { max_bytes: 65_536 }));
    assert!(matches!(
        read("{".to_owned()),
        Err(ReadError::Syntax { .. })
    ));
}

/// Una carpeta `datos` vacía y propia.
fn data(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("perfiles ñ")
        .join(format!("{name} {}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    path
}

fn names(store: &Store) -> Vec<String> {
    let found = store.list().profiles.into_iter();
    found.map(|stored| stored.profile.name).collect()
}

fn named(name: &str) -> Profile {
    let mut profile = Profile::factory(Factory::Balanced);
    profile.name = name.to_owned();
    profile
}

#[test]
fn each_own_profile_is_a_file_in_perfiles() {
    let data = data("crear");
    let store = Store::new(&data);
    assert_eq!(names(&store), Vec::<String>::new());
    store.create(&named("Zurdo")).unwrap();
    store.create(&named("Mío")).unwrap();
    assert_eq!(names(&store), ["Mío", "Zurdo"]);
    let written = std::fs::read(data.join("perfiles").join("Mío.json")).unwrap();
    assert_eq!(Profile::from_json(&written), Ok(named("Mío")));
    assert_eq!(store.find("Zurdo"), Ok(named("Zurdo")));
    assert_eq!(store.find("zurdo"), Ok(named("Zurdo")));
    assert_eq!(store.find("light"), Ok(Profile::factory(Factory::Light)));
    assert_eq!(
        store.find("otro"),
        Err(StoreError::Missing("otro".to_owned()))
    );
}

#[test]
fn no_name_is_repeated_not_even_a_factory_one() {
    let store = Store::new(&data("repetidos"));
    store.create(&named("Mío")).unwrap();
    for name in ["Mío", "mÍo", "balanced", "Equilibrado", "distance only"] {
        assert_eq!(
            store.create(&named(name)),
            Err(StoreError::Taken(name.to_owned())),
            "{name}"
        );
    }
    let long = "a".repeat(61);
    for name in ["", " x", long.as_str()] {
        assert_eq!(store.create(&named(name)), Err(StoreError::Name), "{name}");
    }
    assert_eq!(names(&store), ["Mío"]);
}

/// El nombre del archivo sale del nombre y vale en Windows.
#[test]
fn the_file_name_is_valid_on_windows() {
    let data = data("archivos");
    let store = Store::new(&data);
    for name in ["a/b", "a:b", "CON", "nul.x", "fin.", "..", "<>\"\\|?*"] {
        store.create(&named(name)).unwrap();
    }
    let folder = data.join("perfiles");
    let mut files: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    assert_eq!(
        files,
        [
            ".cerrojo",
            "_CON.json",
            "__.json",
            "_______.json",
            "_nul.x.json",
            "a_b (2).json",
            "a_b.json",
            "fin_.json",
        ]
    );
    assert_eq!(store.list().profiles.len(), 7);
}

#[test]
fn a_damaged_file_is_reported_and_the_rest_still_work() {
    let data = data("dañado");
    let store = Store::new(&data);
    store.create(&named("Bueno")).unwrap();
    let folder = data.join("perfiles");
    std::fs::write(folder.join("roto.json"), "{").unwrap();
    std::fs::write(folder.join("zz.json"), named("bueno").to_json()).unwrap();
    std::fs::write(folder.join("notas.txt"), "nada").unwrap();
    let found = store.list();
    assert_eq!(found.profiles.len(), 1);
    let damaged: Vec<_> = found
        .damaged
        .iter()
        .map(|damaged| damaged.path.file_name().unwrap().to_str().unwrap())
        .collect();
    assert_eq!(damaged, ["roto.json", "zz.json"]);
    assert_eq!(store.find("Bueno"), Ok(named("Bueno")));
}

#[test]
fn own_profiles_are_saved_renamed_and_deleted_and_factory_ones_are_not() {
    let data = data("cambios");
    let store = Store::new(&data);
    store.create(&named("Uno")).unwrap();
    store.create(&named("Dos")).unwrap();
    let mut changed = named("Uno");
    changed.up = 500;
    store.save(&changed).unwrap();
    assert_eq!(store.find("Uno"), Ok(changed.clone()));

    store.rename("Uno", "Tres").unwrap();
    assert_eq!(names(&store), ["Dos", "Tres"]);
    assert!(!data.join("perfiles/Uno.json").exists());
    assert_eq!(store.find("Tres").unwrap().up, 500);
    // Cambiar solo las mayúsculas es cambiar de nombre.
    store.rename("Tres", "TRES").unwrap();
    assert_eq!(names(&store), ["Dos", "TRES"]);
    assert_eq!(
        store.rename("TRES", "dos"),
        Err(StoreError::Taken("dos".to_owned()))
    );

    store.delete("TRES").unwrap();
    assert_eq!(names(&store), ["Dos"]);

    let factory = Err(StoreError::Factory(Factory::Balanced));
    assert_eq!(store.save(&Profile::factory(Factory::Balanced)), factory);
    assert_eq!(store.rename("balanced", "Otro"), factory);
    assert_eq!(store.delete("balanced"), factory);
}

#[test]
fn every_value_can_be_set_by_its_key_with_point_or_comma() {
    let mut profile = mine();
    let mut set = |key: &str, value: &str| profile.set(key, &[value]).unwrap();
    set("formula", "sum");
    set("LP", "2,5");
    set("RT", "0.05");
    set("up", "10");
    set("down", "0");
    set("side", "1.250");
    set("same_finger.same", "9");
    set("pinky_ring.one", "8");
    set("ring_middle.two", "7");
    set("middle_index.same", "6");
    set("lsb", "3");
    assert_eq!(profile.formula, Formula::Sum);
    assert_eq!((profile.fingers[0], profile.fingers[5]), (250, 5));
    assert_eq!((profile.up, profile.down, profile.side), (1000, 0, 125));
    assert_eq!(profile.same_finger, [900, 200, 300]);
    assert_eq!(profile.pinky_ring, [400, 800, 600]);
    assert_eq!(profile.ring_middle, [700, 800, 700]);
    assert_eq!(profile.middle_index, [600, 20, 30]);
    assert_eq!(profile.lsb, 300);

    let ten = [
        "5", "5", "10", "15,5", "14,5", "14.5", "15.5", "10", "5", "5",
    ];
    profile.set("target", &ten).unwrap();
    assert_eq!(
        profile.target,
        Some([500, 500, 1000, 1550, 1450, 1450, 1550, 1000, 500, 500])
    );
    // También en un solo argumento, y se quita.
    profile
        .set("target", &["10 10 10 10 10 10 10 10 10 10"])
        .unwrap();
    assert_eq!(profile.target, Some([1000; 10]));
    profile.set("target", &["none"]).unwrap();
    assert_eq!(profile.target, None);
}

#[test]
fn a_value_that_does_not_fit_changes_nothing() {
    use SetError::*;
    let mut profile = mine();
    let mut refused = |key: &str, values: &[&str], why: SetError| {
        assert_eq!(profile.set(key, values), Err(why), "{key} {values:?}");
        assert_eq!(profile, mine());
    };
    refused("LX", &["1"], Key);
    refused("same_finger.three", &["1"], Key);
    refused("same_finger", &["1"], Key);
    refused("formula", &["cubic"], Formula);
    refused("LP", &["10,01"], Weight);
    refused("LP", &["1.005"], Weight);
    refused("lsb", &["-1"], Weight);
    refused("up", &["1", "2"], Count);
    refused("target", &["100"], Count);
    refused("target", &["10 10 10 10 10 10 10 10 10 x"], Percent);
    refused("target", &["10 10 10 10 10 10 10 10 10 11"], Sum(10_100));
}

/// Devuelve los pesos del de fábrica del que se copió; el nombre y el objetivo
/// se quedan.
#[test]
fn reset_brings_back_the_weights_of_its_factory_profile() {
    let mut profile = mine();
    profile.reset();
    let mut expected = Profile::factory(Factory::Light);
    expected.name = "Mío".to_owned();
    expected.target = mine().target;
    assert_eq!(profile, expected);
}

/// Lo de fábrica se reconoce por de dónde sale, no por cómo se llame.
#[test]
fn a_name_never_makes_a_profile_a_factory_one() {
    for name in ["balanced", "Equilibrado", "light"] {
        assert!(!named(name).is_factory(), "{name}");
    }
    assert!(Profile::factory(Factory::Balanced).is_factory());
    assert_eq!(Profile::factory(Factory::Light).id(), "light");
    assert_eq!(named("Mío").id(), "Mío");
}

/// Renombrar no pisa un archivo que ya esté en el destino, aunque esté dañado.
#[test]
fn renaming_never_overwrites_a_file_at_the_destination() {
    let data = data("pisar");
    let store = Store::new(&data);
    store.create(&named("mio")).unwrap();
    let damaged = data.join("perfiles/MIO.json");
    std::fs::write(&damaged, "{").unwrap();
    // Donde no se distinguen las mayúsculas son el mismo archivo.
    if std::fs::read(data.join("perfiles/mio.json")).unwrap() == b"{" {
        return;
    }
    assert_eq!(
        store.rename("mio", "MIO"),
        Err(StoreError::Exists(damaged.clone()))
    );
    assert_eq!(std::fs::read(&damaged).unwrap(), b"{");
    assert_eq!(names(&store), ["mio"]);
}
