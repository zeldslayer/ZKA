# Encargo U6: programa de consola `zka`

Rama `u6`. Un commit por comportamiento. Base: Q31, Q33, Q34, Q36, D-055, D-071, D-073, D-084, TP-026, METRICS §1 y §2. El intercambio (JSON, CSV, HTML, ZIP) es U7: aquí no.

`src/bin/zka/` (binario `zka`), solo con la biblioteca pública. No calcula fórmulas: pide, ordena, redondea y presenta. Sin dependencias nuevas. `zka-experimental` no se toca. Cambios permitidos en la biblioteca: añadir `import::is_invisible(char) -> bool`, el mismo criterio que ya usa la lectura.

## Órdenes

```
zka [--project ARCHIVO] [--lang es|en] GRUPO ORDEN ...
project  init | info | verify | backup DESTINO
corpus   import NOMBRE RUTA...  | add NOMBRE RUTA... | text NOMBRE TEXTO | list
         rename NOMBRE NUEVO | delete NOMBRE@VERSIÓN --yes | strip-fingerprints NOMBRE
profile  show OBJETIVO | compare CORPUS CORPUS
stats    show OBJETIVO | compare OBJETIVO OBJETIVO
compose  mix NOMBRE CORPUS=PESO... | sum NOMBRE CORPUS... | list
         rename NOMBRE NUEVO | delete NOMBRE@VERSIÓN --yes
```

- Sin argumentos, `help`, `--help` o `-h` en cualquier nivel: ayuda por la salida estándar, código 0. `--version`. Los nombres de órdenes y opciones no se traducen.
- **Idioma:** `--lang`, o `ZKA_LANG`, o español. Ayuda, encabezados, avisos y todos los errores en los dos idiomas; ningún texto español aparece con `en`, tampoco los de la biblioteca (el detalle de `Corrupt` y de los errores del sistema puede citarse tal cual).
- **Proyecto:** `--project`, o `ZKA_PROJECT`, o `zka-project.zka` junto al ejecutable. `project init` lo crea; `corpus import` y `corpus text` también si no existe, y lo dicen. Las demás fallan si no existe.
- **Objetivo:** `NOMBRE` (última versión existente) o `NOMBRE@3`. Un compuesto se escribe `compose:NOMBRE`; `corpus:NOMBRE` fuerza corpus. `@` solo separa si lo que sigue al último son dígitos. En `mix`, el peso va tras el último `=`, con punto o coma decimal.
- **Nombre ya usado:** `import`, `text`, `mix` y `sum` fallan salvo `--new-version`. `add` y `strip-fingerprints` publican una versión nueva a partir de la última (o la indicada).
- Una ruta que es carpeta equivale a sus archivos `.txt` (sin distinguir mayúsculas), ordenados por nombre, sin subcarpetas; vacía es un error.

Opciones de `import` (y `text`, sin las de archivo): `--lines`, `--encoding auto|utf-8|utf-16le|utf-16be|windows-1252`, `--replace-invalid`, `--remove G`, `--boundary G`, `--families n1,n2,n3,s1`, `--partitions K`, `--no-fingerprints`, `--max-patterns N`. `add`: las de archivo y `--max-patterns`; el resto sale del corpus. Por defecto: archivos enteros, `auto`, rechazar lo no válido, sin reglas, `n1,n2,n3,s1`, K = 256, con huellas, 20.000.000 de patrones, grafema de 65.536 bytes, y texto de 256 MiB por línea o sin límite por archivo.

`mix`: `--allow-different-rules`. Tras `import`, `add`, `text`, `mix`, `sum`: nombre, versión, documentos, grafemas, y advertencias en el canal de errores.

Durante una lectura larga, si el canal de errores es una terminal, muestra los MB leídos como mucho una vez por segundo.

## Estadística (Q33, Q34)

`stats show`: `--family n1|n2|n3|sD` (por defecto `n1`), `--pattern P`, `--contains G`, `--invisible`, `--sort share|pattern` (por defecto `share`), `--ascending`, `--limit N` (20; `0` es todo), `--offset N`, `--decimals 0..8` (8), `--decimal-separator comma|point`, `--plain`.

- Orden por valor sin redondear; de mayor a menor por defecto. Empates siempre por patrón ascendente, también con `--ascending`. Los conteos se comparan como enteros.
- `--pattern` es el patrón entero y `--contains` un grafema que esté en él. Literales, en NFC y divididos en grafemas; no hay comodines. Si todo el argumento tiene la forma `U+0020` o `U+0071 U+0020`, son puntos de código. Una longitud que no es la de la familia es un error de uso. Un patrón posible y no observado sale con conteo 0.
- `--invisible`: patrones con algún carácter de `is_invisible`.
- **Vista humana:** título (objetivo con versión, familia, ventanas, patrones distintos, cuántos se muestran y cuántos cumplen el filtro) y columnas patrón, conteo, % de la familia y por 100 grafemas. Mezcla: el conteo es `—`, no se inventa. El espacio se ve `␠`; controles e invisibles, `[U+00A0]`. En skipgrams, `a … b`.
- **Redondeo:** al más cercano, empate al par, sobre la fracción exacta si hay conteos (enteros, sin pasar por `f64`), y sobre el `f64` en las mezclas. Cero observado es `0`; positivo que redondea a cero, `<0,00000001` (o `<1` con 0 decimales). Coma en español y punto en inglés, salvo `--decimal-separator`.
- `--plain`: tabulado, siempre con punto, encabezado estable `family pattern count windows share_percent per_100_graphemes`, todo lo que se pida sin título. Patrón: grafemas separados por espacio, con `\`, espacio, controles e invisibles como `\u{20}`. Sin conteo, vacío. Un positivo que redondea a cero sale como `<0.00000001`.
- Familia no contada: error que dice cuál y, en compuestos, qué corpus la impiden. Contada sin ventanas: título, y ninguna fila; no es un error.

`stats compare A B`: mismas opciones; columnas patrón, % en A, % en B y diferencia B−A en puntos, con signo. Orden por defecto (`--sort difference`): valor absoluto de la diferencia. Unión de patrones; ausente en uno que tiene ventanas, `0`. Avisa si las reglas de procesamiento no son las mismas. Si uno no tiene ventanas, su columna y la diferencia son `—` (vacío en `--plain`: `family pattern share_percent_a share_percent_b difference_points`).

`profile show`: versión, documentos y distintos, grafemas, familias con sus ventanas, reglas, codificaciones, orígenes, líneas vacías, sustituciones, invisibles, K y particiones ocupadas, incertidumbre explicada en una frase (Q5.3: un solo documento no la tiene), si conserva huellas, y advertencias. Compuesto: componentes con peso dado y normalizado, y advertencias.
`profile compare`: relación entre documentos (`DocumentComparison`), y qué difiere en reglas, familias y K.

## Errores (Q36)

Datos por la salida estándar, y todo lo demás por el canal de errores. Un fallo no publica nada.

| Código | Motivo |
|---|---|
| 0 | hecho |
| 1 | lectura, escritura u otro fallo del sistema |
| 2 | orden mal escrita |
| 3 | no existe el proyecto, el nombre, la versión o la familia |
| 4 | el texto o la mezcla no son válidos |
| 5 | proyecto dañado, ajeno o incompatible |
| 6 | conflicto: nombre usado, corpus en uso, destino existente u ocupado |

- Un fallo de importación dice qué ruta y, por líneas, qué línea si se puede saber. `delete` sin `--yes` es código 2 y explica qué se borraría.
- Una salida cerrada antes de tiempo (`| head`) termina en 0 y en silencio.
- Opción desconocida, repetida sin sentido o que no corresponde a esa orden: código 2. `--` termina las opciones. Un argumento que no sea Unicode válido vale como ruta; en otro lugar es código 2.

## Valores esperados

`corpus text` con `banana` (todas las familias por defecto), en `--plain`:

```
n1  a 3 6 50.00000000 50.00000000 | n 2 6 33.33333333 33.33333333 | b 1 6 16.66666667 16.66666667
n2  a n 2 5 40.00000000 33.33333333 | n a 2 5 40.00000000 33.33333333 | b a 1 5 20.00000000 16.66666667
s1  a a 2 4 50.00000000 33.33333333 | b n 1 4 25.00000000 16.66666667 | n n 1 4 25.00000000 16.66666667
```

| Caso | Valor |
|---|---|
| 200 grafemas con 1, 3 y 5 de una letra, `--decimals 0` | `<1`, `2`, `2` |
| los mismos, `--decimals 1`, español | `0,5`, `1,5`, `2,5` |
| 2 de 3, 8 decimales | `66,66666667` |
| mezcla banana=1, abc=1: `a`; `an` | 41,66666667; 22,22222222 y 16,66666667 por 100 grafemas |
| suma de los dos: `an` | conteo 2, 28,57142857 y 22,22222222 |
| comparar banana con abc, n1, orden por defecto | `c` +33,33333333; `n` −33,33333333; `a` −16,66666667; `b` +16,66666667 |

Pruebas sobre el binario (`CARGO_BIN_EXE_zka`), con carpetas temporales con espacios y tildes. El signo menos es `-`.
