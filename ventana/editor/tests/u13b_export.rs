//! U13-B: exportar desde el explorador. Los archivos esperados son los de
//! `zka stats export` con las mismas opciones, escritos a mano.

mod common;

use std::path::Path;

use common::{session, Folder};
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;
use zka_editor::{
    Column, ProblemKind, Scope, Separators, Session, TableExport, TableFormat, TableRequest,
    Target, TargetKind,
};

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

fn opened(name: &str) -> (Session, Folder) {
    let (mut session, home) = session(name);
    let path = home.join("p.zka");
    publish(&path, "t", &["aaab"]);
    publish(&path, "u", &["abbb"]);
    session.open_project(path).unwrap();
    session.choose(Some(Target::new(TargetKind::Corpus, "t", 1)));
    (session, home)
}

fn view(session: &mut Session) {
    session.explore(TableRequest {
        column: Column::Count,
        ascending: true,
        ..TableRequest::default()
    });
    session.wait();
}

fn options(what: Scope, format: TableFormat, list: &str, decimal: &str) -> TableExport {
    TableExport {
        what,
        format,
        overwrite: false,
        separators: Some(Separators::new(list, decimal)),
    }
}

const HEADER: &str = "family;pattern;count;windows;share_percent;per_100_graphemes\r\n";

#[test]
fn what_is_seen_is_written_with_the_separators_of_the_system() {
    let (mut session, home) = opened("exporta-vista");
    view(&mut session);
    let to = home.join("v.csv");
    let csv = options(Scope::View, TableFormat::Csv, ";", ",");
    let notices = session.export_table(to.clone(), csv.clone()).unwrap();
    let rows = "n1;«b»;1;4;25,00;25,00\r\nn1;«a»;3;4;75,00;75,00\r\n";
    let written = std::fs::read_to_string(&to).unwrap();
    assert_eq!(written, format!("\u{feff}{HEADER}{rows}"));
    assert_eq!(notices.len(), 1);
    assert!(notices[0].contains("t@1 (n1)"), "{notices:?}");

    let again = session.export_table(to.clone(), csv).unwrap_err();
    assert_eq!(again.kind, ProblemKind::Exists);

    let to = home.join("v.tsv");
    let tsv = options(Scope::View, TableFormat::Tsv, ";", ",");
    session.export_table(to.clone(), tsv).unwrap();
    let written = std::fs::read_to_string(to).unwrap();
    assert!(
        written.contains("n1\t«b»\t1\t4\t25.00\t25.00\r\n"),
        "{written}"
    );
}

#[test]
fn separators_that_cannot_combine_are_replaced_and_it_is_said() {
    let (mut session, home) = opened("exporta-separadores");
    view(&mut session);
    let to = home.join("v.csv");
    let csv = options(Scope::View, TableFormat::Csv, ",", ",");
    let notices = session.export_table(to.clone(), csv).unwrap();
    assert!(std::fs::read_to_string(to).unwrap().contains(";25,00;"));
    assert_eq!(
        notices[0],
        "los separadores de Windows no se pueden combinar en un CSV: \
         se ha escrito con «;» entre campos y «,» decimal"
    );
}

#[test]
fn everything_takes_every_family_without_the_filters_of_the_view() {
    let (mut session, home) = opened("exporta-todo");
    session.explore(TableRequest {
        search: "a".to_owned(),
        ..TableRequest::default()
    });
    session.wait();
    let to = home.join("todo.csv");
    let all = options(Scope::All, TableFormat::Csv, ";", ",");
    session.export_table(to.clone(), all).unwrap();
    let rows = "n1;«a»;3;4;75,00;75,00\r\nn1;«b»;1;4;25,00;25,00\r\n\
                n2;«a a»;2;3;66,67;50,00\r\nn2;«a b»;1;3;33,33;25,00\r\n";
    let written = std::fs::read_to_string(to).unwrap();
    assert_eq!(written, format!("\u{feff}{HEADER}{rows}"));

    let to = home.join("v.html");
    let html = options(Scope::View, TableFormat::Html, ";", ".");
    session.export_table(to.clone(), html).unwrap();
    let written = std::fs::read_to_string(to).unwrap();
    assert!(written.starts_with("<!DOCTYPE html>"));
    assert!(written.contains("75,00") && !written.contains("25,00"));
}

#[test]
fn it_is_not_written_without_current_figures_when_comparing_or_over_the_project() {
    let (mut session, home) = opened("exporta-no");
    let to = home.join("v.csv");
    let csv = || options(Scope::View, TableFormat::Csv, ";", ",");
    let refused = session.export_table(to.clone(), csv()).unwrap_err();
    assert_eq!(refused.message, "sin cifras al día no se exporta");

    session.explore(TableRequest {
        compare: Some(Target::new(TargetKind::Corpus, "u", 1)),
        ..TableRequest::default()
    });
    session.wait();
    let refused = session.export_table(to.clone(), csv()).unwrap_err();
    assert_eq!(
        refused.message,
        "una comparación no se puede exportar: la consola tampoco lo hace"
    );
    assert!(!to.exists());

    view(&mut session);
    let project = home.join("p.zka");
    let before = std::fs::read(&project).unwrap();
    let over = TableExport {
        overwrite: true,
        ..csv()
    };
    assert!(session.export_table(project.clone(), over).is_err());
    assert_eq!(std::fs::read(project).unwrap(), before);
}
