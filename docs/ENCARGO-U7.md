# Encargo U7: intercambio y estadística externa

Base: Q21, Q32, Q35, Q52, Q72, F18, D-052, D-053, D-104, D-105, T-095.3, T-104.4, T-105.5. Un commit por comportamiento, rojo antes que verde. Los cambios en unidades aceptadas son solo los que aquí se nombran. Las opciones y órdenes nuevas siguen las reglas de U6 (dos idiomas, códigos, escape, `--opción=valor`).

**Escritura de archivos (todas las partes).** A un temporal junto al destino y luego su nombre; si falla, no queda nada. Si el destino existe, código 6 salvo `--overwrite`. Tras exportar, el canal de errores dice qué contiene el archivo y que los n-gramas pueden revelar partes de los textos (Q35.7).

## A. JSON y respaldo ZIP

### Biblioteca: `zka_core::exchange`

`corpus::Profile::rules()` pasa a ser pública (Q72) y `zka profile` la usa: nombra todas las reglas.

```rust
pub struct Document;   // corpus y, si lo hay, un compuesto; más adelante, tablas externas
Document::write(&self, impl Write) / Document::read(impl Read, &ReadLimits) -> Result<Document, ExchangeError>
Store::export(...) -> Document        // un corpus, o un compuesto con sus componentes
Store::import(&mut self, &Document, ...) -> publicado   // todo en una transacción
```

Los nombres y la forma exacta los fija quien implementa; el formato, no:

```json
{"format":"ZKA-EXCHANGE","version":1,"program":"0.1.0","unicode":"18.0.0","fingerprint_scheme":"KLS-FP/1",
 "corpora":[{"name":"es","version":1,"program":"0.1.0","partition_count":256,"families":["n1","n2","n3","s1"],
   "rules":[{"grapheme":",","action":"remove"}],
   "documents":{"total":"1","unique":"1","files":"0","lines":"0","texts":"1","empty_lines":"0"},
   "observations":{"encodings":[{"encoding":"utf-8","documents":"1"}],"byte_order_marks":"0","line_endings_changed":"0","composition_changed":"0","repaired_documents":"0","replacements":"0","invisible":[{"character":"U+00A0","occurrences":"1"}]},
   "fingerprints":null,
   "totals":{"graphemes":"6","windows":["6","5","4","4"]},
   "graphemes":["a","b","n"],
   "partitions":[{"index":22,"documents":"1","unique":"1","graphemes":"6","families":[{"windows":"6","patterns":[[0,"3"],[1,"1"],[2,"2"]]}]}],
   "empty_partitions":[[0,21],[23,255]],
   "sha256":"…"}],
 "composite":{"name":"mezcla","version":1,"mode":"mix","rules_may_differ":false,"components":[{"corpus":"es","version":1,"weight":"70"}]}}
```

- Los enteros de 64 bits son cadenas decimales canónicas (sin signo, sin ceros a la izquierda). Los índices, K y números de versión, números JSON. Un peso es la cadena decimal más corta que devuelve los mismos 64 bits. En una suma, `weight` es `null`. Sin compuesto, `composite` es `null`.
- `patterns`: identificadores de `graphemes` y, al final, el conteo; en orden. Familias en el orden de `families`. `empty_partitions`: tramos cerrados con todos los índices sin documentos.
- `fingerprints`: `null` por defecto (Q35.1): el perfil exportado es el mismo sin huellas. Con petición expresa, lista `{"sha256":hex,"copies":"1"}` en orden.
- `sha256`: resumen canónico de U4 de **lo que lleva el archivo** (sin huellas si no las lleva), con el `program` del corpus.
- UTF-8, sin marca, sin más espacios que los necesarios; ningún campo fuera del contrato; nada de rutas, textos ni fecha.
- **Lectura estricta:** campo desconocido, repetido, ausente o de otro tipo, otro `format`, `version`, `unicode` o esquema, número no canónico, reglas o familias no válidas, orden, índices, sumas, totales, tramos vacíos o resumen que no cuadren: error con el sitio, sin publicar nada. Lo hostil no reserva memoria a partir de un número declarado; `ReadLimits` limita bytes (2 GiB por defecto) y patrones.
- Escritura por partes: no crea en memoria una copia del texto JSON. Se mide con 1 millón de líneas sintéticas.
- **Importar:** transacción única. Un corpus idéntico (mismo resumen canónico sin la versión del programa) ya presente con ese nombre se reutiliza. Nombre ya usado con otro contenido: conflicto, salvo pedir versión nueva. El compuesto apunta a las versiones que hayan quedado. Los números de versión del archivo no se imponen.

### Órdenes

- `profile export OBJETIVO ARCHIVO.json [--with-fingerprints] [--overwrite]`
- `profile import ARCHIVO.json [--name NOMBRE] [--new-version]` (`--name`: del compuesto o, si no lo hay, del corpus)
- `project export ARCHIVO.zip [--overwrite]`: `project.zka` (copia coherente y verificada) y `README.txt` en los dos idiomas: qué es, qué contiene (incluidas huellas) y cómo se restaura. Q21: respaldo estadístico; los textos originales no están porque ZKA no los guarda.
- `project import ARCHIVO.zip`: crea el proyecto de `--project` (no debe existir) a partir del ZIP. Solo mira la entrada `project.zka`, con límite de tamaño real descomprimido; rutas, enlaces y otras entradas se ignoran; se verifica antes de darle su nombre.

Dependencias permitidas, fijadas con `=`: `serde`, `serde_json`, `zip` (solo deflate).

### Valores

Exportar e importar da un perfil `==` al original sin huellas (o con ellas si se pidieron), con K, particiones, índices vacíos y pliegues iguales. Exportar dos veces da los mismos bytes. Para `banana` (K = 256) valen literalmente los campos del ejemplo, salvo `invisible` (vacío), `rules` (vacío) y `sha256`.

## B. Tablas e informe

`stats export OBJETIVO ARCHIVO [--format csv|tsv|html] [--literal] [--delimiter comma|semicolon] [--overwrite]` y los filtros, orden, decimales, `--limit` y `--offset` de `stats show`. El formato sale de la extensión si no se da. Sin `--family`, todas las contadas, en su orden. Sin `--limit`, todo (HTML: 100 por familia, y dice cuántas hay).

### CSV y TSV

- RFC 4180, UTF-8 con marca inicial, CRLF. Encabezado `family,pattern,count,windows,share_percent,per_100_graphemes`; valores como `--plain`, con punto. `--delimiter semicolon` es para Excel configurado con coma decimal: separa con `;` y usa coma en los decimales. No vale con TSV.
- **Protegido (por defecto):** el patrón es `«` + la notación de `--plain` + `»`: `«a n»`, `«= \u{20} 1»`. Nunca empieza por algo que una hoja de cálculo tome por fórmula, número o fecha, y es reversible.
- **`--literal`:** en vez de `pattern`, `grapheme_1,grapheme_2,grapheme_3` con los caracteres tal cual y las comillas de RFC 4180. Avisa de que no debe abrirse directamente en una hoja de cálculo.
- En TSV no hay comillas: en modo literal, tabulador, LF, CR y `\` van como `\t`, `\n`, `\r`, `\\`.

### HTML

Un archivo sin peticiones externas ni código: ningún `script`, política `default-src 'none'; style-src 'unsafe-inline'`. En el idioma de `--lang`. Contiene: objetivo y versión, documentos, grafemas, reglas, familias, componentes y pesos si es mezcla, incertidumbre y advertencias; por familia, tabla con barra proporcional a su porcentaje; aviso de privacidad; versión del programa, sin fecha ni rutas. Todo dato va escapado. Legible en móvil, en tema claro y oscuro, e impreso; encabezados de tabla con `scope`; la barra no es la única forma de ver el valor.

## C. Estadística externa (Q52)

Una tabla ajena de frecuencias, con conteos o porcentajes. Nunca se confunde con un corpus: **lo que la tabla no trae es «no disponible», no cero; no tiene documentos, particiones ni incertidumbre.**

### `zka_core::external`

```rust
pub enum Values { Counts { total: Option<u64> }, Percentages }
pub struct Table  // familia, completa o no, valores por patrón
pub struct ExternalProfile  // nota de procedencia y tablas, una por familia
```

- Patrones en NFC y con la longitud de su familia; repetido tras normalizar: error, no se suma. No se cambian mayúsculas.
- **Conteos:** enteros. Denominador: `total` si se declara (≥ suma), o la suma de lo listado. La fracción es exacta.
- **Porcentajes:** decimales exactos de 0 a 100, hasta 18 decimales, sin pasar por `f64`. Su suma no puede pasar de 100 más el redondeo posible (media unidad del último decimal por fila).
- **Completa** (declarado por quien importa): un patrón ausente vale 0. Con conteos exige que `total`, si se da, sea la suma. Por defecto no lo es.
- **Fracción de un patrón ausente:** no disponible, salvo tabla completa.
- **Cobertura:** suma de lo listado entre el denominador; con conteos sin `total` ni «completa», desconocida, y las fracciones son «de lo listado»: se dice siempre que se muestran.
- Por 100 grafemas: solo en `n1`.

### Lectura de la tabla

`stats import NOMBRE ARCHIVO [--family F] [--values counts|percent] [--total N] [--complete] [--source TEXTO] [--pattern-column C] [--value-column C] [--encoding …] [--add] [--new-version]`

- CSV, TSV o `;`: separador por la extensión y, si no, el que aparezca en la primera línea, con prioridad tabulador, `;`, `,`. Comillas de RFC 4180. Coma decimal admitida si el separador no es la coma. Un `%` final en el valor se admite solo con `percent`.
- Hay encabezado si el valor de la primera fila no es un número. Columnas por nombre o número (desde 1); por defecto `pattern` y `count` o `share_percent` si existen (lo que exporta ZKA), y si no, la 1 y la 2.
- Patrón: literal, `«…»` de ZKA o `U+0020`. Un espacio literal vale; un patrón vacío es error con su línea.
- `--values`: obligatorio si no lo dice el encabezado (`count`, `share_percent`); no se adivina. `--family`: obligatoria si las filas no traen columna `family` o no tienen todas la misma longitud; con 2 grafemas, `n2` (los skipgrams hay que pedirlos). Una tabla de ZKA con varias familias se importa entera.
- `--add` añade una familia que falte a la última versión y publica otra. Todo error da la línea y no publica nada. Límites: 256 MiB y 5.000.000 de filas.
- `--source`: procedencia (autor, dirección, licencia); si falta, se avisa.

Objetivo `external:NOMBRE` en `stats show`, `compare`, `export`, `profile show` y `profile export`. `stats list`, `stats rename`, `stats delete NOMBRE@V --yes`. En `compare`, lo no disponible y su diferencia son `—` (vacío en `--plain`). No se admite en `compose`: hacen falta grafemas por documento; se explica.

### Almacén 3 y migración

- Tablas nuevas para lo externo, con resumen canónico propio, documentado, y las mismas garantías (inmutable, transaccional, verificado, respaldado). `user_version` 3.
- **Un proyecto de versión 2 se abre y se migra solo**, en una transacción que únicamente añade tablas y cambia la versión; el programa lo dice. Si falla o se interrumpe, sigue siendo un proyecto 2 intacto. `back_up`, `verify` y todos los resúmenes dan lo mismo antes y después. Muestra: `tests/data/proyecto-v2.zka` (hecha con el ejecutable de U6; trabaja sobre una copia) y `proyecto-v2.mezcla.tsv`, su `stats show compose:mezcla --limit 0 --plain`.
- El intercambio lleva lo externo en `"external"` (`null` si no hay): `{"name","version","source","tables":[{"family","values":"counts|percentages","total":"…"|null,"complete":bool,"patterns":[[["t","h"],"123"]]}],"sha256"}`; los porcentajes, como cadena decimal canónica sin ceros finales.

### Valores

| Caso | Valor |
|---|---|
| `e;12,5` y `t;9,1`, percent | `e` 12,5 %, `t` 9,1 %, `z` no disponible, cobertura 21,6 % |
| conteos `th` 3, `he` 1, sin total | 75 % y 25 % «de lo listado», cobertura desconocida |
| los mismos con `--total 10` | 30 % y 10 %, cobertura 40 % |
| los mismos, `--complete` | 75 % y 25 %, `zz` 0 |
| `--total 3` | error: la suma es 4 |
| `a` 33,3; `b` 33,3; `c` 33,5 | válido (100,1 ≤ 100 + 0,15) |
| `a` 60; `b` 50 | error |
| `é` precompuesta y descompuesta en dos filas | error en la segunda |
| tabla de ZKA exportada de `banana` y reimportada (`count`) | mismos conteos; ventanas → `total` |

## D. Después de unir A y B

1. **Una sola escritura de archivos.** `output.rs` y `safe_write.rs` hacen lo mismo: queda `output.rs`, con `write` sobre un `BufWriter`. El destino no puede ser el proyecto abierto por ninguna orden, tampoco con otro nombre de la misma ruta o un enlace: código 6, también con `--overwrite`.
2. **Informe HTML.** 2 decimales por defecto (`--decimals` manda); los pesos, en %. En los patrones, el espacio se escribe con la palabra «espacio» («space») en un estilo distinto del texto literal, porque `␠` no se lee en el móvil; la explicación lo dice. «Cómo leer las tablas» va en un `<details>` cerrado. `--limit 0` con más de 10.000 filas en total avisa de que quizá no se abra en un móvil.
3. **`profile import --max-patterns N`**, 20.000.000 por defecto.
4. **Detalle de un intercambio inválido** en los dos idiomas, salvo el texto propio de `serde_json`, que se cita.
5. **Memoria:** exportar sin huellas no copia el perfil.
6. **Documentos:** `U7-TABLAS.md` se integra en `U7.md`. `USO.md` gana una sección breve «Exportar e importar» con ejemplos que se puedan ejecutar en PowerShell tras los anteriores: informe HTML, CSV para Excel (coma y punto y coma), JSON a otro proyecto, respaldo ZIP y restauración, e importar una tabla externa creada en el propio ejemplo.
