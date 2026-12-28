# Concordancia de conteos con Oxeylyzer (T-100.1)

- **Referencia:** `oxeylyzer-core` 0.1.2 de crates.io (Apache-2.0), SHA-256 del paquete `396c5acd322c115e3519440800c77bf589808ba493969f6ab80cfff66c1bc397`, commit `e707ae161986a5c8402c81dff44a3467356a1a97`.
- **Texto:** `orgullo.txt`, *Pride and Prejudice* de Jane Austen (dominio público), desde el título hasta el final de la obra. Viene de `1342-0.txt` del repositorio GITenberg/Pride-and-Prejudice_1342 (SHA-256 `48e0522844402a86a3ea98f0947ba85ea54838db3c59022299298ed968a5a163`), sin cabecera, licencia ni marca de Project Gutenberg. SHA-256: `d02c06ecdee0120842aa1274288a07fe68d5316d1e8285853eaf4fc65a0b39a0`.
- **Perfil común:** ASCII de U+0020 a U+007E se conserva; todo lo demás (salto de línea y comillas tipográficas) separa. Oxeylyzer recibe cada tramo como una línea y ZKA el texto entero con tres reglas `Boundary`. Así no influyen las diferencias entre `char` y grafema.
- **Arnés:** `arnes.rs.txt`, añadido al final de `src/data.rs` de la referencia, escribe sus mapas enteros internos antes de que los convierta en porcentajes. No cambia su algoritmo.
- **Salida:** `oxeylyzer.tsv` (familia, patrón, conteo), ordenada. SHA-256: `705ad97d96245ebbf36e362cd8070e798c87af0bc2338e6745f1129f5839f0a2`.

La concordancia fuera de ASCII no se afirma: Oxeylyzer cuenta `char`. Para eso están las comparaciones con ICU y Python de las unidades U1 a U3.

# Concordancia de métricas con Oxeylyzer (T-100.2)

- **Referencia:** `oxeylyzer-core` 0.2.0 (Apache-2.0), repositorio O-X-E-Y/oxeylyzer, commit `5a85ca0` (2026-11-12). Sin cambios en su código.
- **Texto:** el mismo `orgullo.txt`. Oxeylyzer falla con más de 60 caracteres distintos y si falta uno del teclado, así que recibe un salto de línea en lugar de cada carácter que el teclado no escribe y, al final, una línea con `/`. No cambia ningún trío ni pareja que se pueda escribir. ZKA recibe el texto original.
- **Teclado:** `teclado-30.json`, QWERTY de tres filas y diez columnas, digitación tradicional, sin espacio ni Shift: lo demás es inaccesible en ZKA e `Invalid` en Oxeylyzer.
- **Arnés:** `arnes-metricas.rs.txt`; clasifica cada trío del texto con `get_trigram_pattern`.
- **Salida:** `Alternate` 56747, `AlternateSfs` 20654, `BadRedirect` 1206, `BadRedirectSfs` 3716, `BadSfb` 24926, `Inroll` 65818, `Invalid` 382096, `Onehand` 7631, `Outroll` 49686, `Redirect` 17217, `RedirectSfs` 21716, `Sfb` 30540, `Sft` 2829; total 684782. SFB 0,037677629264 y SFS 0,074753717241 de todas las ventanas.

| Métrica de ZKA | En Oxeylyzer | Resultado |
|---|---|---|
| Alternación completa | `Alternate` + `AlternateSfs` | Igual: 77.401 |
| `community.roll_in`, `roll_out` | `Inroll`, `Outroll` | Igual: 65.818 y 49.686 |
| Rolls de tres, los dos sentidos | `Onehand` | Igual: 7.631 |
| Redirect y redirect débil | suma de sus cuatro clases, y de las dos `Bad` | Igual: 43.855 y 4.922 |
| SFB | `sfb` | 25.808 frente a 25.801: Oxeylyzer trunca al pasar de porcentaje a conteo; repetido su truncado sobre los conteos de ZKA, salen sus 25.801 |
| SFS a 1 | `dsfb` | No es comparable: Oxeylyzer cuenta también las que cruzan un carácter que el teclado no escribe, y METRICS §3 lo prohíbe |

Los denominadores difieren: Oxeylyzer divide por todas las ventanas y ZKA por las que se pueden escribir. No cubre pulgares, Shift, capas ni teclas muertas.
