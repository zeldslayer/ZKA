//! U13-B: el explorador de la ventana. Las cifras están calculadas a mano.

mod common;

use std::path::Path;

use common::{session, Folder};
use zka_core::corpus::Action;
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;
use zka_editor::{Column, Session, TableRequest, TableState, Target, TargetKind};

fn publish(path: &Path, name: &str, lines: &[&str]) {
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams, Family::Bigrams],
    };
    let limits = zka_core::files::DEFAULT_LIMITS;
    let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
    let profile = builder.add_text(lines).unwrap().finish();
    if !path.exists() {
        Store::create(path).unwrap();
    }
    Store::open(path).unwrap().publish(name, &profile).unwrap();
}

fn corpus(name: &str) -> Target {
    Target::new(TargetKind::Corpus, name, 1)
}

/// Sesión con un proyecto de dos textos y el primero elegido.
fn opened(name: &str) -> (Session, Folder) {
    let (mut session, home) = session(name);
    let path = home.join("p.zka");
    publish(&path, "t", &["aaab"]);
    publish(&path, "u", &["abbb"]);
    session.open_project(path).unwrap();
    session.choose(Some(corpus("t")));
    (session, home)
}

fn request(family: &str) -> TableRequest {
    TableRequest {
        family: family.to_owned(),
        ..TableRequest::default()
    }
}

fn shown(session: &mut Session, request: TableRequest) -> Vec<String> {
    session.explore(request);
    session.wait();
    let table = session.table();
    assert_eq!(table.state, TableState::Current, "{:?}", table.message);
    let rows = session.rows(0..table.total);
    rows.iter()
        .map(|row| format!("{} {}", row.pattern, row.cells.join(" ")))
        .collect()
}

#[test]
fn a_table_gives_its_totals_and_the_rows_of_a_range_already_written() {
    let (mut session, _home) = opened("tabla");
    assert_eq!(session.table().state, TableState::NotAsked);
    assert_eq!(
        shown(&mut session, request("n2")),
        ["aa 2 66,67 50,00", "ab 1 33,33 25,00"]
    );
    let table = session.table();
    assert_eq!((table.total, table.distinct), (2, Some(2)));
    assert_eq!(table.windows.as_deref(), Some("3"));
    assert_eq!(table.label.as_deref(), Some("t@1"));
    assert_eq!(table.families, ["n1", "n2"]);
    assert_eq!(table.columns.len(), 4);
    assert_eq!(session.rows(1..50).len(), 1);
    assert!(session.rows(7..9).is_empty());
}

#[test]
fn the_rows_are_sorted_by_the_column_and_in_the_sense_asked() {
    let (mut session, _home) = opened("orden");
    let up = TableRequest {
        ascending: true,
        column: Column::Count,
        decimals: 0,
        ..request("n1")
    };
    assert_eq!(shown(&mut session, up), ["b 1 25 25", "a 3 75 75"]);
    let by_pattern = TableRequest {
        column: Column::Pattern,
        decimals: 0,
        ..request("n1")
    };
    assert_eq!(shown(&mut session, by_pattern), ["a 3 75 75", "b 1 25 25"]);
}

#[test]
fn without_project_or_text_it_says_so_and_a_new_text_is_computed_again() {
    let (mut session, home) = opened("estados");
    session.explore(request("n1"));
    session.wait();
    session.choose(Some(corpus("u")));
    session.wait();
    assert_eq!(session.table().label.as_deref(), Some("u@1"));
    assert_eq!(session.rows(0..1)[0].cells, ["3", "75,00", "75,00"]);
    session.choose(None);
    assert_eq!(session.table().state, TableState::NoText);
    assert!(session.rows(0..9).is_empty());
    session.close_project();
    assert_eq!(session.table().state, TableState::NoProject);
    session.open_project(home.join("p.zka")).unwrap();
    session.choose(Some(corpus("t")));
    session.wait();
    assert_eq!(session.table().label.as_deref(), Some("t@1"));
}

#[test]
fn a_family_that_was_not_counted_is_said() {
    let (mut session, _home) = opened("familia");
    session.explore(request("n3"));
    session.wait();
    let table = session.table();
    assert_eq!(table.state, TableState::Error);
    assert_eq!(table.message.unwrap(), "familia no contada: n3 (t@1)");
    assert_eq!(table.families, ["n1", "n2"]);
}

fn search(family: &str, written: &str) -> TableRequest {
    TableRequest {
        search: written.to_owned(),
        decimals: 0,
        ..request(family)
    }
}

#[test]
fn the_search_looks_for_the_graphemes_in_a_row_inside_the_pattern() {
    let (mut session, home) = session("busqueda");
    let path = home.join("p.zka");
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams, Family::Bigrams, Family::Trigrams],
    };
    let limits = zka_core::files::DEFAULT_LIMITS;
    let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
    // Trigramas: «ab␠», «b␠a», «␠ab», una vez cada uno.
    let profile = builder.add_text(&["ab ab"]).unwrap().finish();
    Store::create(&path)
        .unwrap()
        .publish("t", &profile)
        .unwrap();
    session.open_project(path).unwrap();
    session.choose(Some(corpus("t")));

    // Más corto que la familia: seguido, en cualquier sitio.
    assert_eq!(
        shown(&mut session, search("n3", "ab")),
        ["␠ab 1 33 20", "ab␠ 1 33 20"]
    );
    assert_eq!(shown(&mut session, search("n3", "b")).len(), 3);
    // Del largo de la familia es ese patrón, observado o no.
    assert_eq!(shown(&mut session, search("n2", "ab")), ["ab 2 50 40"]);
    assert_eq!(shown(&mut session, search("n2", "aa")), ["aa 0 0 0"]);
    assert_eq!(
        shown(&mut session, search("n2", "U+0061 U+0062")),
        ["ab 2 50 40"]
    );
    // El espacio, escrito o como se ve.
    for written in [" ", "␠", "U+0020"] {
        assert_eq!(shown(&mut session, search("n1", written)), ["␠ 1 20 20"]);
    }
    assert!(shown(&mut session, search("n1", "ab")).is_empty());

    session.explore(search("n1", "U+D800"));
    session.wait();
    let table = session.table();
    assert_eq!(table.message.as_deref(), Some("búsqueda no válida"));
}

#[test]
fn only_the_invisible_ones_can_be_asked_for() {
    let (mut session, home) = session("invisibles");
    let path = home.join("p.zka");
    publish(&path, "t", &["a\u{200b}"]);
    session.open_project(path).unwrap();
    session.choose(Some(corpus("t")));
    let invisible = TableRequest {
        invisible: true,
        decimals: 0,
        ..request("n1")
    };
    let rows = shown(&mut session, invisible);
    assert_eq!(rows.len(), 1);
    assert!(
        rows[0].contains("U+200B") && rows[0].ends_with(" 1 50 50"),
        "{rows:?}"
    );
}

fn against(name: &str, kind: TargetKind) -> TableRequest {
    TableRequest {
        compare: Some(Target::new(kind, name, 1)),
        column: Column::Difference,
        ..request("n1")
    }
}

#[test]
fn comparing_gives_both_shares_and_the_difference_sorted_by_its_size() {
    let (mut session, _home) = opened("compara");
    let u = || against("u", TargetKind::Corpus);
    assert_eq!(
        shown(&mut session, u()),
        ["a 75,00 25,00 -50,00", "b 25,00 75,00 +50,00"]
    );
    let table = session.table();
    assert_eq!(table.compared.as_deref(), Some("u@1"));
    assert_eq!((table.windows, table.distinct), (None, None));
    assert_eq!(
        table.columns,
        [
            Column::Pattern,
            Column::ShareA,
            Column::ShareB,
            Column::Difference
        ]
    );
    assert!(table.notes.is_empty(), "{:?}", table.notes);
    let by_b = TableRequest {
        column: Column::ShareB,
        ..u()
    };
    assert_eq!(shown(&mut session, by_b)[0], "b 25,00 75,00 +50,00");
}

#[test]
fn comparing_texts_with_other_rules_warns() {
    let (mut session, home) = opened("reglas");
    let path = home.join("p.zka");
    let configuration = Configuration {
        processing: zka_core::corpus::Profile::new([("z", Action::Remove)]).unwrap(),
        families: vec![Family::Unigrams],
    };
    let limits = zka_core::files::DEFAULT_LIMITS;
    let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
    let profile = builder.add_text(&["ab"]).unwrap().finish();
    Store::open(&path).unwrap().publish("r", &profile).unwrap();
    session.open_project(path).unwrap();
    session.choose(Some(corpus("t")));
    shown(&mut session, against("r", TargetKind::Corpus));
    let table = session.table();
    assert_eq!(table.families, ["n1"]);
    assert_eq!(
        table.notes,
        ["aviso: las reglas de procesamiento no son las mismas"]
    );
}

/// «a» 60 % y «z» 30 %: falta un 10 % y lo que no está no se sabe.
fn external(path: &Path) {
    use zka_core::external::{read, ExternalProfile, Kind, ReadOptions};
    let options = ReadOptions {
        values: Some(Kind::Percentages),
        ..ReadOptions::default()
    };
    let tables = read("a;60\nz;30\n".as_bytes(), &options).unwrap();
    let profile = ExternalProfile::new(None, tables).unwrap();
    Store::open(path)
        .unwrap()
        .publish_external("es", &profile)
        .unwrap();
}

#[test]
fn an_external_table_says_its_coverage_and_what_it_does_not_know() {
    let (mut session, home) = opened("externa");
    let path = home.join("p.zka");
    external(&path);
    let targets = session.open_project(path).unwrap();
    let es = targets.last().unwrap().clone();
    assert_eq!(
        (es.kind, es.label.as_str()),
        (TargetKind::External, "external:es@1")
    );

    session.choose(Some(corpus("t")));
    let compared = against("es", TargetKind::External);
    assert_eq!(
        shown(&mut session, compared.clone()),
        ["z 0 30,00 +30,00", "a 75,00 60,00 -15,00", "b 25,00 — —"]
    );
    assert_eq!(
        session.table().notes,
        ["external:es@1: estadística externa · cobertura: 90,00 %"]
    );
    // Lo que no se sabe va al final en los dos sentidos.
    let up = TableRequest {
        column: Column::ShareB,
        ascending: true,
        ..compared
    };
    assert_eq!(shown(&mut session, up)[2], "b 25,00 — —");

    session.choose(Some(es));
    assert_eq!(shown(&mut session, search("n1", "q")), ["q — — —"]);
    assert_eq!(
        session.table().notes,
        ["estadística externa · cobertura: 90 %"]
    );
    // Con el teclado, todavía no.
    session.open(common::iso()).unwrap();
    session.wait();
    let message = session.results().message.unwrap();
    assert_eq!(
        message,
        "analizar con una estadística externa aún no se puede"
    );
}

#[test]
fn choosing_the_compared_text_takes_the_comparison_away() {
    let (mut session, _home) = opened("compara-elegido");
    shown(
        &mut session,
        TableRequest {
            compare: Some(corpus("u")),
            ..request("n1")
        },
    );
    session.choose(Some(corpus("u")));
    session.wait();
    let table = session.table();
    assert_eq!(
        (table.label.as_deref(), table.compared),
        (Some("u@1"), None)
    );
    // Y no vuelve sola al elegir otro.
    session.choose(Some(corpus("t")));
    session.wait();
    assert_eq!(session.table().compared, None);
}
