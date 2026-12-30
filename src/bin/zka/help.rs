//! La ayuda. Los nombres de órdenes y opciones no se traducen.

use crate::text::Lang;

/// La ayuda de un grupo, sacada de la general; `None` si no hay tal grupo.
pub fn group(help: &str, name: &str, lang: Lang) -> Option<String> {
    let mut lines = help.lines();
    let usage = lines.next()?.replace(
        lang.pick("GRUPO ORDEN", "GROUP COMMAND"),
        &format!("{name} {}", lang.pick("ORDEN", "COMMAND")),
    );
    let first = lines.find(|line| {
        let found = line.strip_prefix("  ").and_then(|l| l.split(' ').next());
        !name.is_empty() && found == Some(name)
    })?;
    let mut commands = vec![first];
    commands.extend(lines.by_ref().take_while(|line| line.starts_with("   ")));
    let mut text = format!("{usage}\n\n{}\n\n", commands.join("\n"));
    let target = lang.pick("OBJETIVO", "TARGET");
    if commands.iter().any(|line| line.contains(target)) {
        let defined = lines.find(|line| line.starts_with(target))?;
        // `keyboard analyze` no admite todavía estadística externa.
        let defined = match name {
            "keyboard" => defined.replace(
                lang.pick(
                    ", compose:NOMBRE o external:NOMBRE",
                    ", compose:NAME or external:NAME",
                ),
                lang.pick(" o compose:NOMBRE", " or compose:NAME"),
            ),
            _ => defined.to_owned(),
        };
        text += &format!("{defined}\n");
    }
    text += lang.pick(
        "zka --help: todas las órdenes y opciones.\n",
        "zka --help: every command and option.\n",
    );
    Some(text)
}

pub const ES: &str = "\
Uso: zka [--project ARCHIVO] [--lang es|en] GRUPO ORDEN ...

  project  init | info | verify | backup DESTINO
           export ARCHIVO.zip | import ARCHIVO.zip
  corpus   import NOMBRE RUTA... | add NOMBRE RUTA... | text NOMBRE TEXTO | list
           rename NOMBRE NUEVO | delete NOMBRE@VERSIÓN --yes | strip-fingerprints NOMBRE
  profile  show OBJETIVO | compare CORPUS CORPUS
           export OBJETIVO ARCHIVO.json | import ARCHIVO.json
  stats    show OBJETIVO | compare OBJETIVO OBJETIVO
           export OBJETIVO ARCHIVO
           import NOMBRE ARCHIVO | list | rename NOMBRE NUEVO
           delete NOMBRE@VERSIÓN --yes   (tablas de frecuencias externas)
  compose  mix NOMBRE CORPUS=PESO... | sum NOMBRE CORPUS... | list
           rename NOMBRE NUEVO | delete NOMBRE@VERSIÓN --yes
  keyboard presets | layouts [TEXTO] | new ARCHIVO --preset P | show ARCHIVO
           set ARCHIVO TECLA TEXTO|--label R|--clear|--dead M|--function F|--hold-layer N
               [--level N] [--layer N]
           swap ARCHIVO TECLA TECLA [--level N] [--layer N]
           finger ARCHIVO TECLA DEDO|--clear
           import KLE ARCHIVO | export ARCHIVO DESTINO [--layer N]
           (ARCHIVO es un teclado; no usan el proyecto)
           analyze TECLADO OBJETIVO   (este sí lee el texto del proyecto)
  effort   list | show PERFIL | copy PERFIL NOMBRE | rename NOMBRE NUEVO
           set NOMBRE CLAVE VALOR | reset NOMBRE | delete NOMBRE --yes
           (perfiles de esfuerzo, en la carpeta datos; no usan el proyecto)

OBJETIVO: NOMBRE, NOMBRE@3, corpus:NOMBRE, compose:NOMBRE o external:NOMBRE.

Generales:   --project ARCHIVO  --lang es|en  --help  -h  --version  -- (fin de opciones)
             Un valor se escribe detrás (--limit 5) o pegado (--limit=5).
Nombres:     --new-version (import, text, mix, sum)    --yes (delete)
Intercambio: --overwrite (export)  --with-fingerprints (profile export)
             --name NOMBRE (profile import)
Archivos:    --lines  --encoding auto|utf-8|utf-16le|utf-16be|windows-1252
             --replace-invalid  (import, add)
Conteo:      --remove G  --boundary G  --families n1+n2+n3+s1  --partitions K
             --no-fingerprints  (import, text)
             --max-patterns N  (import, text, add, profile import)
Validación:  --folds F  (profile show; 10 pliegues si no)
Mezcla:      --allow-different-rules
Externas:    --values counts|percent  --total N  --complete  --source TEXTO  --add
             --pattern-column C  --value-column C  (stats import; también
             --delimiter tab|semicolon|comma, --family, --encoding
             y --new-version)
Estadística: --family n1|n2|n3|sD  --pattern P  --contains G  --invisible
             --sort share|difference|pattern  --ascending  --limit N (0: todo; 20, o todo con --plain)
             --offset N  --decimals 0..8  --decimal-separator comma|point  --plain
Exportar:    --format csv|tsv|html (si no, la extensión)  --overwrite
             --literal  --delimiter comma|semicolon  (CSV y TSV)
             Las de estadística salvo --plain; sin --family, todas; sin --limit, todo (html: 100).
Teclados:    --preset ansi|iso|abnt2|jis|corne|sofle|ferris|ergodox|ortho4x12
             --size 60|65|75|tkl|100 (ansi, iso; abnt2: 60, tkl, 100; el resto, 60)
             --letters L (spanish, us, japanese, none y las demás de keyboard layouts)
             --fingering traditional|symmetric
             --name NOMBRE  --overwrite  (new, import)
             TECLA: su id (C01) o lo que escribe. TECLA y TEXTO admiten U+00F1.
             --level plain|shift|altgr|shift-altgr  --layer NOMBRE|base  (set, swap; export: --layer)
             --dead ´ ` ¨ ^ ~ ¸ ˇ ° ˘ ˛ ˙ ˝ ¯  --function shift|altgr|caps|enter
             --hold-layer NOMBRE  (la tecla que se mantiene para esa capa)
             DEDO: LP LR LM LI LT RT RI RM RR RP, o LT+RT (la pulsan los dos pulgares)
             --rest  --shared-thumb (con LT o RT, lo mismo que LT+RT)
             --format kle|svg (si no, .json o .svg)  --with-fingers (SVG)  --overwrite  (export)
Analizar:    --scope text|alphabetic  --thumbs include|exclude
             --shift opposite|left|right  --caps-lock  --key CARÁCTER=TECLA (repetible)
             --numpad (las cifras, con el teclado numérico; sin ella no cuenta)
             --lsb 0.25..3  (separación en u desde la que hay LSB; 1)
             --decimals 0..8  --report ARCHIVO.html  --overwrite  (keyboard analyze)
             --effort PERFIL  (balanced, light, strength, distance, uno propio o un .json)
Esfuerzo:    CLAVE: formula (sum|straight|log), LP ... RP, up, down, side, lsb,
             TABLA.same|one|two (TABLA: same_finger, pinky_ring, ring_middle,
             middle_index) y target (diez porcentajes que suman 100, o none).
             Pesos de 0 a 10. ZKA_DATA cambia la carpeta datos.
";

pub const EN: &str = "\
Usage: zka [--project FILE] [--lang es|en] GROUP COMMAND ...

  project  init | info | verify | backup DESTINATION
           export FILE.zip | import FILE.zip
  corpus   import NAME PATH... | add NAME PATH... | text NAME TEXT | list
           rename NAME NEW | delete NAME@VERSION --yes | strip-fingerprints NAME
  profile  show TARGET | compare CORPUS CORPUS
           export TARGET FILE.json | import FILE.json
  stats    show TARGET | compare TARGET TARGET
           export TARGET FILE
           import NAME FILE | list | rename NAME NEW
           delete NAME@VERSION --yes   (external frequency tables)
  compose  mix NAME CORPUS=WEIGHT... | sum NAME CORPUS... | list
           rename NAME NEW | delete NAME@VERSION --yes
  keyboard presets | layouts [TEXT] | new FILE --preset P | show FILE
           set FILE KEY TEXT|--label L|--clear|--dead M|--function F|--hold-layer N
               [--level N] [--layer N]
           swap FILE KEY KEY [--level N] [--layer N]
           finger FILE KEY FINGER|--clear
           import KLE FILE | export FILE DESTINATION [--layer N]
           (FILE is a keyboard; the project is not used)
           analyze KEYBOARD TARGET   (this one reads the text from the project)
  effort   list | show PROFILE | copy PROFILE NAME | rename NAME NEW
           set NAME KEY VALUE | reset NAME | delete NAME --yes
           (effort profiles, in the datos folder; the project is not used)

TARGET: NAME, NAME@3, corpus:NAME, compose:NAME or external:NAME.

General:     --project FILE  --lang es|en  --help  -h  --version  -- (end of options)
             A value follows its option (--limit 5) or is joined to it (--limit=5).
Names:       --new-version (import, text, mix, sum)    --yes (delete)
Exchange:    --overwrite (export)  --with-fingerprints (profile export)
             --name NAME (profile import)
Files:       --lines  --encoding auto|utf-8|utf-16le|utf-16be|windows-1252
             --replace-invalid  (import, add)
Counting:    --remove G  --boundary G  --families n1+n2+n3+s1  --partitions K
             --no-fingerprints  (import, text)
             --max-patterns N  (import, text, add, profile import)
Validation:  --folds F  (profile show; 10 folds otherwise)
Mixing:      --allow-different-rules
External:    --values counts|percent  --total N  --complete  --source TEXT  --add
             --pattern-column C  --value-column C  (stats import; also
             --delimiter tab|semicolon|comma, --family, --encoding
             and --new-version)
Statistics:  --family n1|n2|n3|sD  --pattern P  --contains G  --invisible
             --sort share|difference|pattern  --ascending  --limit N (0: all; 20, or all with --plain)
             --offset N  --decimals 0..8  --decimal-separator comma|point  --plain
Exporting:   --format csv|tsv|html (else the extension)  --overwrite
             --literal  --delimiter comma|semicolon  (CSV and TSV)
             Statistics options except --plain; no --family: all; no --limit: all (html: 100).
Keyboards:   --preset ansi|iso|abnt2|jis|corne|sofle|ferris|ergodox|ortho4x12
             --size 60|65|75|tkl|100 (ansi, iso; abnt2: 60, tkl, 100; others, 60)
             --letters L (spanish, us, japanese, none and the rest in keyboard layouts)
             --fingering traditional|symmetric
             --name NAME  --overwrite  (new, import)
             KEY: its id (C01) or what it writes. KEY and TEXT also take U+00F1.
             --level plain|shift|altgr|shift-altgr  --layer NAME|base  (set, swap; export: --layer)
             --dead ´ ` ¨ ^ ~ ¸ ˇ ° ˘ ˛ ˙ ˝ ¯  --function shift|altgr|caps|enter
             --hold-layer NAME  (the key held for that layer)
             FINGER: LP LR LM LI LT RT RI RM RR RP, or LT+RT (pressed by both thumbs)
             --rest  --shared-thumb (with LT or RT, the same as LT+RT)
             --format kle|svg (else .json or .svg)  --with-fingers (SVG)  --overwrite  (export)
Analysing:   --scope text|alphabetic  --thumbs include|exclude
             --shift opposite|left|right  --caps-lock  --key CHARACTER=KEY (repeatable)
             --numpad (digits on the numeric pad; without it, it does not count)
             --lsb 0.25..3  (stretch in u from which there is LSB; 1)
             --decimals 0..8  --report FILE.html  --overwrite  (keyboard analyze)
             --effort PROFILE  (balanced, light, strength, distance, one of yours or a .json)
Effort:      KEY: formula (sum|straight|log), LP ... RP, up, down, side, lsb,
             TABLE.same|one|two (TABLE: same_finger, pinky_ring, ring_middle,
             middle_index) and target (ten percentages adding up to 100, or none).
             Weights from 0 to 10. ZKA_DATA changes the datos folder.
";
