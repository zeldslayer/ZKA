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
