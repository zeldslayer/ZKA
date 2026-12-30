//! U13-B: la imagen del teclado por carga (Q137).

mod common;

use common::{iso, session, Folder};
use zka_core::keyboard::svg;
use zka_core::profile::{Configuration, PartitionCount, ProfileBuilder};
use zka_core::statistics::Family;
use zka_core::store::Store;
use zka_editor::{ProblemKind, Target, TargetKind};

/// Los colores entre comillas que siguen a `mark` en el archivo de la ventana.
fn after(mark: &str) -> Vec<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../ui/src/colores.ts");
    let source = std::fs::read_to_string(path).unwrap();
    let from = &source[source.find(mark).unwrap() + mark.len()..];
    let end = from.find('\n').unwrap();
    let quoted = from[..end].split('"').skip(1).step_by(2);
    quoted.map(str::to_owned).collect()
}

#[test]
fn the_colours_are_the_ones_of_the_window() {
    let load = after("nombre: \"Azul\",\n    claro:");
    assert_eq!(load, svg::LOAD_COLOURS);
    let light = |mark: &str| {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../ui/src/colores.ts");
        let source = std::fs::read_to_string(path).unwrap();
        let theme = &source[source.find("nombre: \"Pastel\"").unwrap()..];
        let from = &theme[theme.find(mark).unwrap() + mark.len()..];
        from.split('"').nth(1).unwrap().to_owned()
    };
    assert_eq!(light("letra:"), svg::LETTER);
    assert_eq!(light("sinDedo:"), svg::NO_LOAD);
}

#[test]
fn the_image_by_load_carries_each_share_and_the_scale() {
    let (mut session, home) = session("imagen");
    let refused = session.svg_load(None, None).unwrap_err();
    assert_eq!(refused.kind, ProblemKind::Refused);
    session.open(iso()).unwrap();
    assert!(session.svg_load(None, None).is_err());

    // «aaab»: la tecla de la a hace 3 de 4 y la de la b, 1 de 4.
    let path = home.join("p.zka");
    let configuration = Configuration {
        processing: Default::default(),
        families: vec![Family::Unigrams, Family::Bigrams, Family::Trigrams],
    };
    let limits = zka_core::files::DEFAULT_LIMITS;
    let builder = ProfileBuilder::new(configuration, PartitionCount::default(), limits);
    let profile = builder.add_text(&["aaab"]).unwrap().finish();
    Store::create(&path)
        .unwrap()
        .publish("t", &profile)
        .unwrap();
    session.open_project(path).unwrap();
    session.choose(Some(Target::new(TargetKind::Corpus, "t", 1)));
    session.wait();

    let drawn = session.svg_load(None, None).unwrap();
    // La más usada, en el último color y con la letra blanca.
    assert!(drawn.contains("fill=\"#0555b7\""));
    assert!(drawn.contains(">75,00 %</text>"));
    assert!(drawn.contains(">25,00 %</text>"));
    // La escala: el paso i vale (i/8)² de la mayor.
    for value in ["0 %", "18,75 %", "75,00 %"] {
        assert!(drawn.contains(&format!(">{value}</text>")), "{value}");
    }
    for colour in svg::LOAD_COLOURS {
        assert!(drawn.contains(colour), "{colour}");
    }
    // Donde hay un símbolo de AltGr abajo a la derecha, el porcentaje se aparta.
    let key = |mark: &str| {
        let mut groups = drawn.split("</g>");
        groups
            .find(|group| group.contains(mark))
            .unwrap()
            .to_owned()
    };
    let beside = |group: String| {
        let mut lines = group.lines().filter(|line| line.contains(" %</text>"));
        lines.next().unwrap().contains("text-anchor=\"start\"")
    };
    assert!(beside(key(">@</text>")));
    assert!(!beside(key(">q</text>")));
    // El dibujo de siempre no cambia.
    assert!(!session.svg(None, false).unwrap().contains(" %<"));
    let folder = Folder::new("imagen-destino");
    let to = folder.join("carga.svg");
    session
        .export(
            to.clone(),
            zka_editor::Export::LoadSvg {
                layer: None,
                level: None,
            },
            false,
        )
        .unwrap();
    assert_eq!(std::fs::read_to_string(to).unwrap(), drawn);
}
