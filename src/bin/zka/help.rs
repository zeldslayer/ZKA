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
";
