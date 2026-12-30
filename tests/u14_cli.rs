//! U14-A: `zka keyboard analyze` con distancias, LSB, tijeras y filas. Las
//! cifras de `de be` en el ISO se calculan a mano con las del encargo.

mod zka_common;
use zka_common::{assert_english, Dir};
use zka_core::evaluation::Metric;
use zka_core::keyboard::Finger;
use zka_core::presentation::number::Format;
use zka_core::presentation::{named, unrested, Lang, Writer};

/// Un teclado ISO español en `k.json` y un corpus `c` con ese texto.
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

/// Las filas desde el título `title` hasta la línea en blanco, con las columnas
/// unidas por `|`.
#[track_caller]
fn section(output: &str, title: &str) -> Vec<String> {
    let mut lines = output.lines().skip_while(|line| *line != title);
    assert!(lines.next().is_some(), "{title}: {output}");
    lines
        .take_while(|line| !line.is_empty())
        .map(|line| {
            let cells = line.split("  ").map(str::trim);
            cells
                .filter(|c| !c.is_empty())
                .collect::<Vec<_>>()
                .join("|")
        })
        .collect()
}

#[test]
fn the_five_metrics_go_after_sfb_with_the_threshold_said() {
    let dir = ready("u14-metricas", "de be");
    let metrics = section(&analyze(&dir, &[]), "Métricas");
    assert_eq!(
        metrics[1..8],
        [
            "SFB: mismo dedo, otra tecla, seguidas|1|25,00 %|200,00",
            "LSB: estiramiento lateral, desde 1 u|1|25,00 %|200,00",
            "Tijera de una fila|0|0 %|0",
            "Tijera de 1 fila, medio o anular abajo|0|0 %|0",
            "Tijera de dos filas o más|1|25,00 %|200,00",
            "Tijera de 2 filas, medio o anular abajo|0|0 %|0",
            "SKB: la misma tecla dos veces seguidas|0|0 %|0",
        ]
    );
}

#[test]
fn the_threshold_is_asked_with_a_comma_or_a_point() {
    let dir = ready("u14-umbral", "de be");
    for written in ["2", "1,76", "1.76"] {
        let metrics = section(&analyze(&dir, &["--lsb", written]), "Métricas");
        let shown = written.replace('.', ",");
        let row = format!("LSB: estiramiento lateral, desde {shown} u|0|0 %|0");
        assert_eq!(metrics[2], row, "{written}");
    }
    let metrics = section(&analyze(&dir, &["--lsb=1.75"]), "Métricas");
    assert_eq!(
        metrics[2],
        "LSB: estiramiento lateral, desde 1,75 u|1|25,00 %|200,00"
    );
    for written in ["0,2", "3,01", "1,255", "uno", "", "1,2,5", "-1"] {
        let said = dir.fails(2, &["keyboard", "analyze", "k.json", "c", "--lsb", written]);
        assert!(said.contains("--lsb"), "{written}: {said}");
    }
}

/// Las dos `e` van y vuelven al medio y la `b`, al índice: 7,73 u en cinco
/// grafemas; el alcance, 3,86 u en cinco pulsaciones.
#[test]
fn travel_rows_and_heaviest_pairs_have_their_sections() {
    let dir = ready("u14-secciones", "de be");
    let output = analyze(&dir, &[]);
    let travel = section(&output, "Recorrido");
    for row in [
        "Total, por carácter|1,55",
        "Sin pulgares, por carácter|1,55",
        "Meñique izquierdo (LP), por carácter|0",
        "Medio izquierdo (LM), por carácter|0,82",
        "Índice izquierdo (LI), por carácter|0,72",
        "Alcance medio, por pulsación|0,77",
    ] {
        assert!(travel.iter().any(|found| found == row), "{row}: {travel:?}");
    }
    assert_eq!(
        section(&output, "Filas"),
        [
            "Fila|Pulsaciones|%",
            "Dos o más arriba|0|0 %",
            "Una arriba|2|40,00 %",
            "Reposo|1|20,00 %",
            "Una abajo|1|20,00 %",
            "Dos o más abajo|0|0 %",
            "Pulgares|1|20,00 %",
        ]
    );
    assert_eq!(
        section(&output, "Parejas que más pesan"),
        [
            "Métrica|Primera|Segunda|Veces|%",
            "LSB|b|e|1|25,00 %",
            "Tijera de dos filas o más|b|e|1|25,00 %",
        ]
    );
    // Tras lo que ya había, y antes de los avisos.
    let at = |title: &str| output.find(&format!("\n{title}\n")).expect("título");
    let order = [
        "Con el pulgar contrario",
        "Recorrido",
        "Filas",
        "Parejas que más pesan",
        "Avisos",
    ];
    assert!(order.map(at).is_sorted(), "{output}");
}

/// Una tecla sin letra ni función se nombra por su id; las demás, por su letra
/// o su función.
#[test]
fn a_key_of_a_pair_is_named_by_what_it_is() {
    let dir = Dir::new("u14-nombres");
    dir.ok(&["keyboard", "new", "k.json", "--preset", "iso"]);
    dir.ok(&["keyboard", "set", "k.json", "D03", "--clear"]);
    dir.ok(&["keyboard", "set", "k.json", "D03", "€", "--level", "altgr"]);
    // `€` es AltGr y D03; la `A`, el Shift derecho y la `a`.
    dir.ok(&["corpus", "text", "c", "€b lA"]);
    let pairs = section(&analyze(&dir, &[]), "Parejas que más pesan");
    // Hay dos Shift: se distinguen por su id. La `l` y la `b` son únicas.
    for row in ["LSB|D03|b|1|", "LSB|l|Shift (B11)|1|"] {
        assert!(
            pairs.iter().any(|found| found.starts_with(row)),
            "{row}: {pairs:?}"
        );
    }
}

#[test]
fn fingers_without_rest_are_named_in_one_sentence() {
    let dir = ready("u14-sin-reposo", "dei");
    // Al cambiar de dedo la tecla en que reposan, se quedan sin reposo.
    dir.ok(&["keyboard", "finger", "k.json", "C03", "LR"]);
    let output = analyze(&dir, &[]);
    let one = "El medio izquierdo no tiene reposo: márcalo en una de sus teclas. Sin él no hay \
               recorrido, LSB, tijeras ni filas.";
    assert!(
        section(&output, "Avisos").iter().any(|n| n == one),
        "{output}"
    );
    let metrics = section(&output, "Métricas");
    assert_eq!(
        metrics[2],
        "LSB: estiramiento lateral, desde 1 u|no disponible|no disponible|no disponible"
    );
    assert!(section(&output, "Recorrido")
        .iter()
        .any(|row| row == "Total, por carácter|no disponible"));
    assert!(section(&output, "Filas")
        .iter()
        .any(|row| row == "Reposo|no disponible|no disponible"));
    // No se achaca a que falten n-gramas.
    assert!(!output.contains("faltan n-gramas"), "{output}");

    dir.ok(&["keyboard", "finger", "k.json", "C08", "RR"]);
    let output = analyze(&dir, &[]);
    let two = "El medio izquierdo y el medio derecho no tienen reposo: márcalos en una tecla de \
               cada uno. Sin ellos no hay recorrido, LSB, tijeras ni filas.";
    assert!(
        section(&output, "Avisos").iter().any(|n| n == two),
        "{output}"
    );

    let english = analyze(&dir, &["--lang", "en"]);
    let said = "The left middle finger and the right middle finger have no rest: set each on one \
                of its keys. Without them there is no travel, LSB, scissors or rows.";
    assert!(
        section(&english, "Warnings").iter().any(|n| n == said),
        "{english}"
    );
}

#[test]
fn everything_new_is_also_said_in_english() {
    let dir = ready("u14-ingles", "de be");
    let output = analyze(&dir, &["--lang", "en", "--lsb", "1.25"]);
    for said in [
        "LSB: lateral stretch, from 1.25 u",
        "Scissor, two rows or more",
        "Travel",
        "Mean reach, per key press",
        "Rows",
        "Heaviest pairs",
    ] {
        assert!(output.contains(said), "{said}: {output}");
    }
    let new: String = ["Travel", "Rows", "Heaviest pairs"]
        .iter()
        .flat_map(|title| section(&output, title))
        .collect::<Vec<_>>()
        .join("\n");
    assert_english(&new);
}

/// El informe lleva lo mismo y lo explica.
#[test]
fn the_report_has_the_new_sections() {
    let dir = ready("u14-informe", "de be");
    analyze(&dir, &["--report", "i.html"]);
    let html = std::fs::read_to_string(dir.path("i.html")).unwrap();
    for said in [
        "<h2>Recorrido</h2>",
        "<h2>Filas</h2>",
        "<h2>Parejas que más pesan</h2>",
        "<th scope=\"row\">LSB: estiramiento lateral, desde 1 u</th>",
        "<dt>LSB: estiramiento lateral, desde 1 u</dt>",
    ] {
        assert!(html.contains(said), "{said}");
    }
}

/// Los límites no niegan lo que ya se mide: el recorrido es una estimación.
#[test]
fn the_limits_of_the_report_say_that_travel_is_an_estimate() {
    let dir = ready("u14-limites", "de be");
    for (lang, said) in [
        (
            "es",
            "El recorrido es una estimación desde el centro de las teclas, no un movimiento \
             observado. No se mide el esfuerzo ni la comodidad.",
        ),
        (
            "en",
            "Travel is an estimate from the centres of the keys, not observed movement. Effort \
             and comfort are not measured.",
        ),
    ] {
        analyze(&dir, &["--lang", lang, "--report", "i.html", "--overwrite"]);
        let html = std::fs::read_to_string(dir.path("i.html")).unwrap();
        assert!(html.contains(said), "{said}: {html}");
    }
}

/// Las teclas del numérico solo repiten nombre si este se usa.
#[test]
fn an_unused_numeric_pad_repeats_no_name() {
    let dir = Dir::new("u14-numerico");
    dir.ok(&[
        "keyboard", "new", "k.json", "--preset", "iso", "--size", "100",
    ]);
    dir.ok(&["corpus", "text", "c", "1x"]);
    let pairs = |options: &[&str]| section(&analyze(&dir, options), "Parejas que más pesan");
    let without = pairs(&[]);
    assert!(
        without.iter().any(|row| row.contains("|1|x|1|")),
        "{without:?}"
    );
    // Con el numérico, las cifras se escriben en él; el «!» sigue arriba.
    dir.ok(&["corpus", "text", "d", "!x"]);
    let asked = ["keyboard", "analyze", "k.json", "d", "--numpad"];
    let with = section(&dir.ok(&asked), "Parejas que más pesan");
    assert!(
        with.iter().any(|row| row.contains("|1 (E01)|x|1|")),
        "{with:?}"
    );
}

/// Un pulgar se nombra sin «finger».
#[test]
fn a_thumb_without_rest_is_the_right_thumb() {
    let english = Writer {
        lang: Lang::En,
        format: Format {
            decimals: 2,
            separator: '.',
        },
    };
    let said = unrested(english, &[Finger::Rt, Finger::Lm]).unwrap();
    assert!(
        said.starts_with("The right thumb and the left middle finger have no rest"),
        "{said}"
    );
}

/// Cada tijera se explica sola.
#[test]
fn each_scissor_is_explained_on_its_own() {
    let writer = |lang| Writer {
        lang,
        format: Format {
            decimals: 2,
            separator: ',',
        },
    };
    for metric in [
        Metric::ScissorsOne,
        Metric::ScissorsOneMiddleDown,
        Metric::ScissorsTwo,
        Metric::ScissorsTwoMiddleDown,
    ] {
        let (_, es) = named(writer(Lang::Es), metric);
        assert!(es.contains("dos dedos contiguos de una mano"), "{es}");
        let (_, en) = named(writer(Lang::En), metric);
        assert!(en.contains("two neighbouring fingers of one hand"), "{en}");
    }
    assert_eq!(
        named(writer(Lang::Es), Metric::ScissorsTwo).1,
        "Parejas seguidas de dos dedos contiguos de una mano que quedan a dos filas o más de \
         distancia."
    );
}
