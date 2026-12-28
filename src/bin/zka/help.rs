//! La ayuda. Los nombres de órdenes y opciones no se traducen.

pub const ES: &str = "\
Uso: zka [--project ARCHIVO] [--lang es|en] GRUPO ORDEN ...

  project  init | info | verify | backup DESTINO
  corpus   import NOMBRE RUTA... | add NOMBRE RUTA... | text NOMBRE TEXTO | list
           rename NOMBRE NUEVO | delete NOMBRE@VERSIÓN --yes | strip-fingerprints NOMBRE
  profile  show OBJETIVO | compare CORPUS CORPUS
  stats    show OBJETIVO | compare OBJETIVO OBJETIVO
  compose  mix NOMBRE CORPUS=PESO... | sum NOMBRE CORPUS... | list
           rename NOMBRE NUEVO | delete NOMBRE@VERSIÓN --yes

OBJETIVO: NOMBRE, NOMBRE@3, corpus:NOMBRE o compose:NOMBRE.

Generales:   --project ARCHIVO  --lang es|en  --help  -h  --version  -- (fin de opciones)
             Un valor se escribe detrás (--limit 5) o pegado (--limit=5).
Nombres:     --new-version (import, text, mix, sum)    --yes (delete)
Archivos:    --lines  --encoding auto|utf-8|utf-16le|utf-16be|windows-1252
             --replace-invalid  (import, add)
Conteo:      --remove G  --boundary G  --families n1+n2+n3+s1  --partitions K
             --no-fingerprints  (import, text)
             --max-patterns N  (import, text, add)
Mezcla:      --allow-different-rules
Estadística: --family n1|n2|n3|sD  --pattern P  --contains G  --invisible
             --sort share|difference|pattern  --ascending  --limit N (0: todo; 20, o todo con --plain)
             --offset N  --decimals 0..8  --decimal-separator comma|point  --plain
";

pub const EN: &str = "\
Usage: zka [--project FILE] [--lang es|en] GROUP COMMAND ...

  project  init | info | verify | backup DESTINATION
  corpus   import NAME PATH... | add NAME PATH... | text NAME TEXT | list
           rename NAME NEW | delete NAME@VERSION --yes | strip-fingerprints NAME
  profile  show TARGET | compare CORPUS CORPUS
  stats    show TARGET | compare TARGET TARGET
  compose  mix NAME CORPUS=WEIGHT... | sum NAME CORPUS... | list
           rename NAME NEW | delete NAME@VERSION --yes

TARGET: NAME, NAME@3, corpus:NAME or compose:NAME.

General:     --project FILE  --lang es|en  --help  -h  --version  -- (end of options)
             A value follows its option (--limit 5) or is joined to it (--limit=5).
Names:       --new-version (import, text, mix, sum)    --yes (delete)
Files:       --lines  --encoding auto|utf-8|utf-16le|utf-16be|windows-1252
             --replace-invalid  (import, add)
Counting:    --remove G  --boundary G  --families n1+n2+n3+s1  --partitions K
             --no-fingerprints  (import, text)
             --max-patterns N  (import, text, add)
Mixing:      --allow-different-rules
Statistics:  --family n1|n2|n3|sD  --pattern P  --contains G  --invisible
             --sort share|difference|pattern  --ascending  --limit N (0: all; 20, or all with --plain)
             --offset N  --decimals 0..8  --decimal-separator comma|point  --plain
";
