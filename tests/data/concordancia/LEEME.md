# Concordancia de conteos con Oxeylyzer (T-100.1)

- **Referencia:** `oxeylyzer-core` 0.1.2 de crates.io (Apache-2.0), SHA-256 del paquete `396c5acd322c115e3519440800c77bf589808ba493969f6ab80cfff66c1bc397`, commit `e707ae161986a5c8402c81dff44a3467356a1a97`.
- **Texto:** `orgullo.txt`, *Pride and Prejudice* de Jane Austen (dominio público), desde el título hasta el final de la obra. Viene de `1342-0.txt` del repositorio GITenberg/Pride-and-Prejudice_1342 (SHA-256 `48e0522844402a86a3ea98f0947ba85ea54838db3c59022299298ed968a5a163`), sin cabecera, licencia ni marca de Project Gutenberg. SHA-256: `d02c06ecdee0120842aa1274288a07fe68d5316d1e8285853eaf4fc65a0b39a0`.
- **Perfil común:** ASCII de U+0020 a U+007E se conserva; todo lo demás (salto de línea y comillas tipográficas) separa. Oxeylyzer recibe cada tramo como una línea y ZKA el texto entero con tres reglas `Boundary`. Así no influyen las diferencias entre `char` y grafema.
- **Arnés:** `arnes.rs.txt`, añadido al final de `src/data.rs` de la referencia, escribe sus mapas enteros internos antes de que los convierta en porcentajes. No cambia su algoritmo.
- **Salida:** `oxeylyzer.tsv` (familia, patrón, conteo), ordenada. SHA-256: `705ad97d96245ebbf36e362cd8070e798c87af0bc2338e6745f1129f5839f0a2`.

La concordancia fuera de ASCII no se afirma: Oxeylyzer cuenta `char`. Para eso están las comparaciones con ICU y Python de las unidades U1 a U3.
