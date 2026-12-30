//! U14-B §4: el esfuerzo en la consola y en el informe.

mod zka_common;
use zka_common::{assert_english, stderr, Dir};

fn ready(name: &str, written: &str) -> Dir {
    let dir = Dir::new(name);
    dir.ok(&["keyboard", "new", "k.json", "--preset", "iso"]);
    dir.ok(&["corpus", "text", "c", written]);
    dir
}

/// `zka` con su carpeta `datos` dentro de la de la prueba.
fn zka(dir: &Dir, arguments: &[&str]) -> String {
    let output = dir
        .command()
        .env("ZKA_DATA", "datos")
        .args(arguments)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{arguments:?}: {}",
        stderr(&output)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn analyze(dir: &Dir, options: &[&str]) -> String {
    let arguments = ["keyboard", "analyze", "k.json", "c"];
    zka(dir, &[&arguments[..], options].concat())
}

/// Las líneas de la sección que se llama `title`, hasta la línea en blanco, con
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

#[track_caller]
fn has(lines: &[String], expected: &str) {
    assert!(
        lines.iter().any(|line| line == expected),
        "{expected}: {lines:#?}"
    );
}

/// `de`: teclas 3,4298 y parejas 3, entre dos grafemas.
#[test]
fn analyze_gives_the_effort_after_the_travel() {
    let dir = ready("esfuerzo", "de");
    let output = analyze(&dir, &[]);
    let titles = [
        "Recorrido",
        "Esfuerzo",
        "Parejas que más pesan en el esfuerzo",
        "Según el perfil",
        "Filas",
    ];
    let at: Vec<usize> = titles
        .iter()
        .map(|title| output.find(&format!("\n{title}\n")).expect(title))
        .collect();
    assert!(at.windows(2).all(|pair| pair[0] < pair[1]), "{at:?}");
    let effort = section(&output, "Esfuerzo");
    has(&effort, "Perfil: Equilibrado. Fórmula: línea recta.");
    has(
        &effort,
        "Es un modelo con pesos elegidos, no una medida: solo se comparan cifras del mismo perfil.",
    );
    has(&effort, "Total|3,21");
    has(&effort, "Teclas|1,71");
    has(&effort, "Parejas|1,50");
    has(&effort, "Parejas: mismo dedo|1,50");
    has(&effort, "Parejas: meñique y anular|0");
    has(&effort, "Parejas: LSB|0");
    has(&effort, "Medio izquierdo (LM)|1,71");
    let heaviest = section(&output, "Parejas que más pesan en el esfuerzo");
    assert_eq!(heaviest[1], "d|e|1,50");
    let by_profile = section(&output, "Según el perfil");
    assert_eq!(
        by_profile[1..],
        [
            "Equilibrado|3,21",
            "Suave|3,06",
            "Fuerza|3,06",
            "Solo distancia|1,52"
        ]
    );
    assert!(!output.contains("Carga objetivo"), "{output}");
}

#[test]
fn the_effort_is_said_in_english_too() {
    let dir = ready("ingles", "de");
    let output = analyze(&dir, &["--lang", "en"]);
    let effort = section(&output, "Effort");
    has(&effort, "Profile: Balanced. Formula: straight line.");
    has(&effort, "Total|3.21");
    has(&effort, "Pairs: same finger|1.50");
    for title in ["Effort", "Heaviest pairs by effort", "By profile"] {
        assert_english(&section(&output, title).join("\n"));
    }
}

/// El de fábrica por su id, uno propio por su nombre o un archivo.
#[test]
fn the_profile_is_chosen_by_id_name_or_file() {
    let dir = ready("elegido", "de");
    let output = analyze(&dir, &["--effort", "distance"]);
    has(&section(&output, "Esfuerzo"), "Total|1,52");
    zka(&dir, &["effort", "copy", "distance", "Mío"]);
    zka(&dir, &["effort", "set", "Mío", "same_finger.one", "1"]);
    // `d` y `e`, a una fila: 1 de castigo entre dos grafemas.
    let output = analyze(&dir, &["--effort", "Mío"]);
    has(&section(&output, "Esfuerzo"), "Total|2,02");
    has(&section(&output, "Según el perfil"), "Mío|2,02");
    let file = "datos/perfiles/Mío.json";
    let other = analyze(&dir, &["--effort", file]);
    assert_eq!(other, output);
}

/// `as`: `a` es del meñique y `s`, del anular.
#[test]
fn a_target_load_has_its_own_section() {
    let dir = ready("objetivo", "as");
    zka(&dir, &["effort", "copy", "balanced", "Meta"]);
    zka(
        &dir,
        &[
            "effort", "set", "Meta", "target", "30", "70", "0", "0", "0", "0", "0", "0", "0", "0",
        ],
    );
    let output = analyze(&dir, &["--effort", "Meta"]);
    let target = section(&output, "Carga objetivo");
    has(&target, "Dedo|Carga|Objetivo|Desviación");
    has(&target, "Meñique izquierdo (LP)|50,00 %|30,00 %|+20,00 pp");
    has(&target, "Anular izquierdo (LR)|50,00 %|70,00 %|−20,00 pp");
    has(&target, "Medio izquierdo (LM)|0 %|0 %|0 pp");
    has(&target, "Total|20,00 pp");
}

#[test]
fn by_thumb_has_an_effort_row() {
    let dir = ready("pulgar", "a b");
    let found = section(&analyze(&dir, &[]), "Según el pulgar");
    let row = found.iter().find(|row| row.starts_with("Esfuerzo|"));
    // 6,7623 más el LSB de ninguna pareja, entre tres grafemas.
    assert!(
        row.expect("hay fila").starts_with("Esfuerzo|2,25|"),
        "{found:?}"
    );
}

#[test]
fn the_report_says_effort_is_a_model_and_comfort_is_not_measured() {
    let dir = ready("informe", "de");
    analyze(&dir, &["--report", "informe.html"]);
    let report = std::fs::read_to_string(dir.path("informe.html")).unwrap();
    assert!(report.contains(
        "El esfuerzo es un modelo con pesos elegidos, no una medida. No se mide la comodidad."
    ));
    assert!(!report.contains("No se mide el esfuerzo"));
    assert!(report.contains("<h2>Esfuerzo</h2>"));
    analyze(&dir, &["--report", "report.html", "--lang", "en"]);
    let report = std::fs::read_to_string(dir.path("report.html")).unwrap();
    assert!(report.contains(
        "Effort is a model with chosen weights, not a measurement. Comfort is not measured."
    ));
}

fn fails(dir: &Dir, code: i32, arguments: &[&str]) -> String {
    let output = dir
        .command()
        .env("ZKA_DATA", "datos")
        .args(arguments)
        .output()
        .unwrap();
    let message = stderr(&output);
    assert_eq!(output.status.code(), Some(code), "{arguments:?}: {message}");
    message
}

#[test]
fn a_factory_profile_is_not_changed_and_says_how_to_copy_it() {
    let dir = Dir::new("fabrica");
    for arguments in [
        &["effort", "set", "balanced", "LP", "1"][..],
        &["effort", "rename", "balanced", "Otro"],
        &["effort", "reset", "balanced"],
        &["effort", "delete", "balanced", "--yes"],
    ] {
        let message = fails(&dir, 6, arguments);
        assert!(
            message.contains("zka effort copy balanced NOMBRE"),
            "{message}"
        );
    }
}

#[test]
fn own_profiles_are_listed_shown_reset_renamed_and_deleted() {
    let dir = Dir::new("propios");
    zka(&dir, &["effort", "copy", "light", "Mío"]);
    zka(&dir, &["effort", "set", "Mío", "LP", "2,5"]);
    let listed = zka(&dir, &["effort", "list"]);
    for name in [
        "balanced",
        "light",
        "strength",
        "distance",
        "copia de light",
    ] {
        assert!(listed.contains(name), "{name}: {listed}");
    }
    let shown = zka(&dir, &["effort", "show", "Mío"]);
    assert!(shown.contains("Meñique izquierdo (LP)   2,5"), "{shown}");
    zka(&dir, &["effort", "reset", "Mío"]);
    let shown = zka(&dir, &["effort", "show", "Mío"]);
    assert!(shown.contains("Meñique izquierdo (LP)   1,2"), "{shown}");
    zka(&dir, &["effort", "rename", "Mío", "Otro"]);
    let message = fails(&dir, 2, &["effort", "delete", "Otro"]);
    assert!(message.contains("--yes"), "{message}");
    zka(&dir, &["effort", "delete", "Otro", "--yes"]);
    fails(&dir, 3, &["effort", "show", "Otro"]);
    fails(&dir, 6, &["effort", "copy", "light", "Suave"]);
    fails(&dir, 2, &["effort", "copy", "light", ""]);
    zka(&dir, &["effort", "copy", "light", "Uno"]);
    let message = fails(&dir, 2, &["effort", "set", "Uno", "LP", "11"]);
    assert!(message.contains("LP: va de 0 a 10"), "{message}");
}

#[test]
fn factory_profiles_say_where_they_come_from() {
    let dir = Dir::new("origen");
    for (id, said) in [
        ("balanced", "Colemak-DH"),
        ("light", "orden de velocidad"),
        ("strength", "Li, 2002"),
        ("distance", "Sin juicio"),
    ] {
        let shown = zka(&dir, &["effort", "show", id]);
        assert!(shown.contains(said), "{shown}");
    }
    let english = zka(&dir, &["effort", "show", "distance", "--lang", "en"]);
    assert_english(&english);
    let help = zka(&dir, &["effort"]);
    assert!(help.contains("copy PERFIL NOMBRE"), "{help}");
}

#[test]
fn a_damaged_profile_is_warned_about_and_the_rest_still_work() {
    let dir = Dir::new("roto");
    zka(&dir, &["effort", "copy", "light", "Bueno"]);
    dir.write("datos/perfiles/roto.json", "{\"format\":\"otro\"}");
    let output = dir
        .command()
        .env("ZKA_DATA", "datos")
        .args(["effort", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Bueno"));
    let warned = stderr(&output);
    assert!(warned.contains("roto.json"), "{warned}");
    assert!(warned.contains("no es un perfil de esfuerzo"), "{warned}");
}

/// Un archivo suelto no puede llamarse como uno de fábrica, ni por el id ni por
/// el nombre en ningún idioma, sin mirar mayúsculas: como en la carpeta.
#[test]
fn a_loose_file_with_a_factory_name_is_refused() {
    let dir = ready("suelto", "de");
    zka(&dir, &["effort", "copy", "light", "Mío"]);
    let own = std::fs::read_to_string(dir.path("datos/perfiles/Mío.json")).unwrap();
    for name in ["balanced", "SUAVE", "fuerza", "Distance Only"] {
        dir.write(
            "suelto.json",
            own.replace("\"Mío\"", &format!("\"{name}\"")),
        );
        let message = fails(&dir, 4, &["effort", "show", "suelto.json"]);
        assert!(message.contains("su nombre ya lo lleva otro"), "{message}");
        let analyze = ["keyboard", "analyze", "k.json", "c", "--effort"];
        fails(&dir, 4, &[&analyze[..], &["suelto.json"]].concat());
    }
    dir.write("suelto.json", own.replace("\"Mío\"", "\"Ajeno\""));
    let shown = zka(&dir, &["effort", "show", "suelto.json"]);
    assert!(shown.contains("Perfil de esfuerzo: Ajeno"), "{shown}");
}

/// Diez `set` a la vez dejan los diez cambios.
#[test]
fn ten_sets_at_once_leave_the_ten_changes() {
    let dir = Dir::new("a la vez");
    zka(&dir, &["effort", "copy", "light", "Mío"]);
    let fingers = ["LP", "LR", "LM", "LI", "LT", "RT", "RI", "RM", "RR", "RP"];
    for _ in 0..5 {
        zka(&dir, &["effort", "reset", "Mío"]);
        let running = fingers.map(|finger| {
            let mut command = dir.command();
            command
                .env("ZKA_DATA", "datos")
                .args(["effort", "set", "Mío", finger, "7"]);
            command
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        });
        for child in running {
            let output = child.wait_with_output().unwrap();
            assert!(output.status.success(), "{}", stderr(&output));
        }
        let path = dir.path("datos/perfiles/Mío.json");
        let saved = std::fs::read_to_string(path).unwrap();
        for finger in fingers {
            assert!(
                saved.contains(&format!("\"{finger}\":7")),
                "{finger}: {saved}"
            );
        }
    }
}

/// `set`, `rename`, `reset` y `delete` avisan del archivo dañado que
/// corresponde a ese nombre.
#[test]
fn changing_a_profile_warns_about_the_damaged_file_of_that_name() {
    let dir = Dir::new("de su nombre");
    zka(&dir, &["effort", "copy", "light", "Bueno"]);
    dir.write("datos/perfiles/Mío.json", "{");
    dir.write("datos/perfiles/otro.json", "{");
    for arguments in [
        &["effort", "set", "Mío", "LP", "1"][..],
        &["effort", "rename", "Mío", "Nuevo"],
        &["effort", "reset", "mío"],
        &["effort", "delete", "Mío", "--yes"],
    ] {
        let message = fails(&dir, 3, arguments);
        assert!(message.contains("Mío.json"), "{message}");
        assert!(!message.contains("otro.json"), "{message}");
    }
    // Con uno bueno de ese nombre y otro que lo repite, también al cambiarlo.
    let good = std::fs::read(dir.path("datos/perfiles/Bueno.json")).unwrap();
    dir.write("datos/perfiles/repetido.json", good);
    let output = dir
        .command()
        .env("ZKA_DATA", "datos")
        .args(["effort", "set", "Bueno", "LP", "1"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(
        stderr(&output).contains("repetido.json"),
        "{}",
        stderr(&output)
    );
}

/// Con `--lang en`, todo en inglés.
#[test]
fn what_goes_wrong_with_a_profile_is_said_in_english() {
    let dir = Dir::new("ingles");
    std::fs::create_dir_all(dir.path("datos/perfiles/carpeta.json")).unwrap();
    std::fs::create_dir_all(dir.path("suelto.json")).unwrap();
    let output = dir
        .command()
        .env("ZKA_DATA", "datos")
        .args(["effort", "list", "--lang", "en"])
        .output()
        .unwrap();
    let warned = stderr(&output);
    assert!(warned.contains("it is not a file"), "{warned}");
    let message = fails(&dir, 4, &["effort", "show", "suelto.json", "--lang", "en"]);
    assert!(message.contains("it is not a file"), "{message}");
}
