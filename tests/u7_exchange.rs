//! U7-A: el formato de intercambio, por la biblioteca.

use std::path::{Path, PathBuf};

use zka_core::exchange::Document;
use zka_core::import::Limits;
use zka_core::profile::{Configuration, CorpusProfile, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::{Selection, Store};

/// Un proyecto vacío y propio, que se borra al terminar.
struct Project {
    store: Option<Store>,
    path: PathBuf,
}

impl Project {
    fn new(name: &str) -> Self {
        let file = format!("u7-{name}-{}.zka", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(file);
        let _ = std::fs::remove_file(&path);
        let store = Some(Store::create(&path).unwrap());
        Self { store, path }
    }

    fn store(&mut self) -> &mut Store {
        self.store.as_mut().unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        // Windows no borra un archivo abierto.
        self.store = None;
        let _ = std::fs::remove_file(&self.path);
    }
}

fn builder() -> ProfileBuilder {
    let skip = Family::Skipgrams(1.try_into().unwrap());
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams, Family::Bigrams, Family::Trigrams, skip],
    };
    let limits = Limits {
        max_grapheme_bytes: 64,
        max_entries: 1000,
    };
    ProfileBuilder::new(configuration, PartitionCount::default(), limits)
}

fn banana() -> CorpusProfile {
    builder().add_text(&["banana"]).unwrap().finish()
}

fn written(document: &Document) -> String {
    let mut bytes = Vec::new();
    document.write(&mut bytes).unwrap();
    String::from_utf8(bytes).unwrap()
}

/// Los campos del ejemplo de `ENCARGO-U7.md` para `banana`, con `invisible` y
/// `rules` vacíos. El resumen lo calculó aparte un programa en Python desde la
/// forma canónica de `U4.md`.
const BANANA: &str = concat!(
    r#"{"format":"ZKA-EXCHANGE","version":1,"program":"0.1.0","unicode":"18.0.0","#,
    r#""fingerprint_scheme":"KLS-FP/1","#,
    r#""corpora":[{"name":"es","version":1,"program":"0.1.0","partition_count":256,"#,
    r#""families":["n1","n2","n3","s1"],"rules":[],"#,
    r#""documents":{"total":"1","unique":"1","files":"0","lines":"0","texts":"1","empty_lines":"0"},"#,
    r#""observations":{"encodings":[{"encoding":"utf-8","documents":"1"}],"byte_order_marks":"0","#,
    r#""line_endings_changed":"0","composition_changed":"0","repaired_documents":"0","#,
    r#""replacements":"0","invisible":[]},"#,
    r#""fingerprints":null,"#,
    r#""totals":{"graphemes":"6","windows":["6","5","4","4"]},"#,
    r#""graphemes":["a","b","n"],"#,
    r#""partitions":[{"index":22,"documents":"1","unique":"1","graphemes":"6","families":["#,
    r#"{"windows":"6","patterns":[[0,"3"],[1,"1"],[2,"2"]]},"#,
    r#"{"windows":"5","patterns":[[0,2,"2"],[1,0,"1"],[2,0,"2"]]},"#,
    r#"{"windows":"4","patterns":[[0,2,0,"2"],[1,0,2,"1"],[2,0,2,"1"]]},"#,
    r#"{"windows":"4","patterns":[[0,0,"2"],[1,2,"1"],[2,2,"1"]]}]}],"#,
    r#""empty_partitions":[[0,21],[23,255]],"#,
    r#""sha256":"c58d6584d9d6048ab52ec62b71f6f8258dc54bd3234e04366614ced2ed57c81f"}],"#,
    r#""composite":null}"#
);

#[test]
fn a_corpus_is_written_as_in_the_contract() {
    let mut project = Project::new("banana");
    project.store().publish("es", &banana()).unwrap();
    let document = project
        .store()
        .export(Selection::Corpus("es", 1), false)
        .unwrap();
    assert_eq!(written(&document), BANANA);
}
