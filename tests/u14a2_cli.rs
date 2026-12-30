//! U14-A2 §3: lo que dicen la consola y el informe de la barra compartida.

mod zka_common;
use zka_common::{stderr, Dir};

fn ready(name: &str, written: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["keyboard", "new", "k.json", "--preset", "iso"]);
    dir.ok(&["corpus", "text", "c", written]);
    dir
}

fn analyze(dir: &Dir, options: &[&str]) -> String {
    let arguments = ["keyboard", "analyze", "k.json", "c"];
    dir.ok(&[&arguments[..], options].concat())
}

/// Las filas de la sección que se llama `title`, hasta la línea en blanco, con
/// las columnas unidas por `|`.
#[track_caller]
fn section(output: &str, title: &str) -> Vec<String> {
    let lines = output.lines().skip_while(|line| *line != title);
    let lines: Vec<String> = lines
        .skip(1)
        .take_while(|line| !line.is_empty())
        .map(|line| {
            let cells = line.split("  ").map(str::trim);
            let cells = cells.filter(|cell| !cell.is_empty());
            cells.collect::<Vec<_>>().join("|")
        })
        .collect();
    assert!(!lines.is_empty(), "{title}: {output}");
    lines
}

#[test]
fn by_thumb_gives_both_left_and_right() {
    let dir = ready("segun", "a b");
    let output = analyze(&dir, &[]);
    let found = section(&output, "Según el pulgar");
    assert_eq!(found[0], "Medida|Los dos|Izquierdo|Derecho");
    assert_eq!(
        found[4],
        "Mano izquierda, con pulgar|83,33 %|100,00 %|66,67 %"
    );
    assert_eq!(found.len(), 10, "{found:?}");
    assert!(!output.contains("pulgar contrario"), "{output}");
    let loads = section(&output, "Carga por dedo y mano");
    assert!(
        loads.contains(&"Pulgar izquierdo (LT)|0,5|16,67 %".to_owned()),
        "{loads:?}"
    );
    let english = analyze(&dir, &["--lang", "en"]);
    let found = section(&english, "By thumb");
    assert_eq!(found[0], "Measure|Both|Left|Right");
}

#[test]
fn the_warning_and_the_assumptions_say_the_bar_is_shared_in_halves() {
    let dir = ready("medias", "a b");
    let output = analyze(&dir, &["--report", "informe.html"]);
    let said = "Los dos pulgares se reparten a medias las teclas que comparten (A03): si usas \
                siempre el mismo, asígnasela.";
    assert!(output.contains(said), "{output}");
    let assumed = "un dedo fijo por tecla (las que comparten los pulgares, a medias)";
    assert!(output.contains(assumed), "{output}");
    let report = std::fs::read_to_string(dir.path("informe.html")).unwrap();
    let limit = "con el dedo que tiene asignado; las que comparten los pulgares, a medias.";
    assert!(report.contains(limit), "{report}");
    let english = analyze(&dir, &["--lang", "en"]);
    assert!(
        english.contains("a fixed finger per key (keys shared by both thumbs go half and half)"),
        "{english}"
    );
    // Sin pulsar la barra no hay reparto que decir.
    let dir = ready("sin-barra", "ab");
    let output = analyze(&dir, &[]);
    assert!(!output.contains("a medias"), "{output}");
    assert!(!output.contains("Según el pulgar"), "{output}");
}

/// La barra con AltGr: el derecho ya pulsa AltGr y no puede con los dos.
#[test]
fn a_thumb_that_cannot_type_everything_is_said() {
    let dir = ready("un-pulgar", "a ∑");
    dir.ok(&["keyboard", "set", "k.json", "A03", "∑", "--level", "altgr"]);
    let output = analyze(&dir, &[]);
    let said = "Con el pulgar derecho no se puede escribir todo: las teclas compartidas van solo \
                con el izquierdo.";
    assert_eq!(output.matches(said).count(), 2, "{output}");
    let found = section(&output, "Según el pulgar");
    assert_eq!(found[0], said);
    assert_eq!(found[1], "Medida|Izquierdo|Derecho");
    assert_eq!(found[2], "Cobertura|100,00 %|66,67 %");
    assert!(!output.contains("a medias"), "{output}");
    let english = analyze(&dir, &["--lang", "en"]);
    let said = "The right thumb cannot type everything: the shared keys go only with the left one.";
    assert!(english.contains(said), "{english}");
    // Sin la columna de los dos, nada habla de ella.
    dir.ok(&["keyboard", "analyze", "k.json", "c", "--report", "r.html"]);
    let report = std::fs::read_to_string(dir.path("r.html")).unwrap();
    assert!(!report.contains("Los dos: la media"), "{report}");
}

/// Con una cifra que falta con un pulgar, la media falta también, sea cual sea.
#[test]
fn a_figure_missing_with_either_thumb_is_missing_for_both() {
    for thumb in ["LT", "RT"] {
        let dir = Dir::new(&format!("falta-uno-{thumb}"));
        let ok = |arguments: &[&str]| {
            dir.ok(arguments);
        };
        std::fs::write(dir.path("t.txt"), "Q Q").unwrap();
        ok(&["corpus", "import", "c", "t.txt", "--families", "n1"]);
        ok(&["keyboard", "new", "k.json", "--preset", "iso"]);
        ok(&["keyboard", "set", "k.json", "D01", "--clear"]);
        ok(&["keyboard", "set", "k.json", "D01", "Q"]);
        for level in ["plain", "shift", "altgr", "shift-altgr"] {
            for key in ["A04", "A05"] {
                ok(&[
                    "keyboard", "set", "k.json", key, "--clear", "--level", level,
                ]);
            }
        }
        ok(&["keyboard", "set", "k.json", "A04", "--hold-layer", "x"]);
        ok(&["keyboard", "finger", "k.json", "A04", thumb]);
        ok(&["keyboard", "set", "k.json", "A05", "q", "--layer", "x"]);
        ok(&["keyboard", "finger", "k.json", "A05", "LT+RT"]);
        let output = analyze(&dir, &["--caps-lock"]);
        let found = section(&output, "Según el pulgar");
        assert_eq!(found[0], "Medida|Los dos|Izquierdo|Derecho", "{output}");
        let hand = found.iter().find(|row| row.starts_with("Mano izquierda"));
        let cells: Vec<&str> = hand.expect("la mano").split('|').collect();
        assert_eq!(cells[1], "no disponible", "{thumb}: {cells:?}");
        let missing = cells[2..].iter().filter(|cell| **cell == "no disponible");
        assert_eq!(missing.count(), 1, "{thumb}: {cells:?}");
    }
}

fn finger(dir: &Dir, arguments: &[&str]) -> String {
    let arguments = [&["keyboard", "finger", "k.json"][..], arguments].concat();
    let output = dir.run(&arguments);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    stderr(&output)
}

/// El dedo y el reposo de A03 en `show`.
fn bar(dir: &Dir) -> [String; 2] {
    let shown = dir.ok(&["keyboard", "show", "k.json"]);
    let line = shown.lines().find(|line| line.starts_with("A03"));
    let cells: Vec<&str> = line.expect("la barra").split_whitespace().collect();
    let at = cells.len() - 4;
    [cells[at].to_owned(), cells[at + 1].to_owned()]
}

#[test]
fn a_key_is_given_to_both_thumbs_or_to_one_alone() {
    let dir = Dir::new("dar-barra");
    dir.ok(&["keyboard", "new", "k.json", "--preset", "iso"]);
    assert_eq!(bar(&dir), ["LT+RT", "LT+RT"]);
    // Darla a uno solo deja de compartirla y retira el reposo del otro.
    let warned = finger(&dir, &["A03", "LT"]);
    assert!(warned.contains("A03") && warned.contains("RT"), "{warned}");
    assert_eq!(bar(&dir), ["LT", "LT"]);
    finger(&dir, &["A03", "LT+RT", "--rest"]);
    assert_eq!(bar(&dir), ["LT+RT", "LT+RT"]);
    finger(&dir, &["A03", "rt"]);
    assert_eq!(bar(&dir), ["RT", "RT"]);
    finger(&dir, &["A03", "RT+LT"]);
    assert_eq!(bar(&dir)[0], "LT+RT");
    finger(&dir, &["A03", "LT"]);
    finger(&dir, &["A03", "LT", "--shared-thumb"]);
    assert_eq!(bar(&dir)[0], "LT+RT");
}

#[test]
fn the_help_names_both_thumbs_in_both_languages() {
    let dir = Dir::new("ayuda-pulgares");
    for lang in ["es", "en"] {
        let help = dir.ok(&["--lang", lang, "--help"]);
        assert!(help.contains("LT+RT"), "{help}");
    }
}
