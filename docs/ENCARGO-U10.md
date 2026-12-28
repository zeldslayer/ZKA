# Encargo U10: teclados

Base: F07, F08, F09 (solo asignación directa), F18, D-001, D-007, D-008, D-012, D-027, D-030, D-053, D-107, Q83 a Q89. Rama `u10`. Un commit por comportamiento, rojo antes que verde. No se toca código aceptado, salvo añadir: `lib.rs` (módulo), `args.rs` (opciones), `cmd/mod.rs` (órdenes, antes de `Project::locate`: no necesitan proyecto), `help.rs`, `fail.rs` y `text.rs` (variantes). Sin dependencias nuevas.

## A. Biblioteca `zka_core::keyboard`

`mod.rs` (modelo y validación), `preset.rs`, `file.rs` (formato propio), `kle.rs`, `svg.rs`. El modelo no conoce KLE. Los nombres los fija quien implementa; los invariantes, no.

- **Tecla:** `id` (`[A-Z][A-Z0-9]{1,7}`, única), **centro** `x`,`y`, `w`,`h`, `angle` en grados, horario positivo, girada sobre su centro; `extra` opcional `[x2,y2,w2,h2]` (segundo rectángulo relativo a la esquina superior izquierda del primero, como KLE; solo dibujo); `shared_thumb`. Unidad `u`, `y` hacia abajo.
- **Geometría:** 1 a 1000 teclas; `stagger` `row|column|none` o desconocido; `split` sí, no o desconocido (independientes, F07); ángulo de cada mano (0 por defecto).
- **Dedos:** `LP LR LM LI LT RT RI RM RR RP`. Cada tecla, uno o ninguno. Cada dedo, una tecla de reposo o ninguna; el reposo de un dedo es una tecla suya, o una `shared_thumb` si el dedo es un pulgar y la tecla es del otro.
- **Letras:** cada tecla escribe un grafema (`text`), lleva un rótulo que no escribe nada (`label`) o está vacía. `text`: NFC, un solo grafema, sin controles. `label`: 1 a 40 caracteres, sin controles. Un grafema repetido en varias teclas es válido.
- **Referencia local por mano** (D-027): `local(mano, punto)` con origen en el reposo del índice, girada el ángulo de la mano; x positiva hacia el meñique, y positiva hacia el pulgar (hacia abajo). `None` sin reposo del índice.
- Números finitos: |x|,|y| ≤ 1000; 0 < w,h ≤ 100; |angle| ≤ 360.

### Teclados de fábrica

Los ocho TSV de `src/keyboard/presets/` se incrustan sin cambiarlos. Traen forma, digitación tradicional, reposos y `shared`. Teclas: ansi 61, iso 62, jis 65, corne 42, sofle 58, ferris 34, ergodox 76, ortho4x12 48. `stagger`/`split`: los tres clásicos `row`/no; ortho4x12 `none`/no; el resto `column`/sí. En los clásicos, el pulgar izquierdo también reposa en la barra (`shared`).

`--fingering symmetric`, solo ansi, iso y jis: B01→LR, B02→LM, B03→LI; lo demás igual.

Letras por id; una tecla que no existe se salta y su grafema se devuelve en «sin sitio». `/` son alternativas: la primera que exista.

| Conjunto | Letras |
|---|---|
| Todos | D01–D10 `qwertyuiop`, C01–C09 `asdfghjkl`, B01–B07 `zxcvbnm`, B08 `,`, B09 `.`, E01–E09 `1`–`9`, E10 `0`; espacio en A03 (ansi, iso), A04 (jis), A06 (ortho4x12), RT3 (corne), RT5 (sofle), RT1 (ferris, ergodox) |
| `spanish` | E00 `º`, E11 `'`, E12 `¡`, D11 rótulo `` ` ``, D12 `+`, C10 `ñ`, C11 rótulo `´`, C12/D13 `ç`, B00 `<`, B10 `-` |
| `us` | E00 `` ` ``, E11 `-`, E12 `=`, D11 `[`, D12 `]`, D13/C12 `\`, C10 `;`, C11 `'`, B10 `/` |
| `japanese` | E00 rótulo `半角/全角`, E11 `-`, E12 `^`, E13 `¥`, D11 `@`, D12 `[`, C10 `;`, C11 `:`, C12/D13 `]`, B10 `/`, B11 `\` |

Si el conjunto no usa la tecla, los clásicos llevan estos rótulos: D00 `Tab`, C00 `Caps`, B99 y la última de la fila B `Shift`, C13 `Enter`, la última de la fila E `Backspace`; fila A de ansi e iso `Ctrl Win Alt · AltGr Win Menu Ctrl`, de jis `Ctrl Win Alt 無変換 · 変換 かな Win Menu Ctrl`. Los demás teclados no llevan rótulos de función. Las teclas muertas son rótulos hasta U11. Por defecto: ansi `us`, jis `japanese`, los demás `spanish`; `none` deja todo vacío, también los rótulos.

Casos: iso y `spanish`, nada sin sitio. ansi y `spanish`: sin sitio `<`. ferris y `spanish`: sin sitio `º 1…9 0 ' ¡ + ç <` y los rótulos `` ` `` y `´`. corne y `spanish`: `<` en B00, y sin sitio `º 1…9 0 ' ¡ + ç`.

### Formato propio

```json
{"format":"ZKA-KEYBOARD","version":1,"name":"Mi teclado",
 "geometry":{"stagger":"row","split":false,"hands":{"left":0,"right":0},
  "keys":[{"id":"C13","x":14.375,"y":2,"w":1.25,"h":2,"angle":0,"extra":[-0.25,0,1.5,1]},{"id":"A03","x":6.875,"y":4.5,"w":6.25,"h":1,"angle":0,"shared_thumb":true}]},
 "fingering":{"fingers":{"C01":"LP"},"rest":{"LP":"C01"}},
 "letters":{"C01":{"text":"a"},"C13":{"label":"Enter"}}}
```

- UTF-8 sin marca al escribir (se tolera al leer), fin de línea LF, **una tecla por línea** en `keys`, y una entrada por línea en `fingers` y `letters`, en el orden de `keys`; determinista. `extra` y `shared_thumb` se omiten si no hay; las teclas sin dedo o sin letra no aparecen. Nombre: 1 a 200 caracteres sin controles.
- Números con la forma decimal más corta que da el mismo `f64`; los enteros, sin punto. Leer y escribir da los mismos bytes.
- **Lectura estricta**, máximo 4 MiB: campo desconocido, repetido, ausente u otro tipo, otro `format` o `version`, id que no existe, reposo que no cumple el invariante: error con el sitio. Otra `version` da un error propio que la nombra.

### KLE

**Leer** (máximo 4 MiB y 1000 teclas). JSON estricto, o los datos crudos de la web: sin el corchete exterior y con nombres de propiedad sin comillas. La semántica es la del editor (`serial.js`), no la de `kle-serial`: `rx` y `ry` **reinician** x e y al origen del grupo; al acabar cada fila, y+1 y x = `rx`. `r`, `rx` y `ry` solo valen en el primer elemento de la fila. `w` y `h` valen para una tecla; `x` e `y` se suman; `a` persiste (4 por defecto).
- Teclas `d` (adorno) y `g` (fantasma): no son teclas; se cuentan. `g` persiste.
- `x2,y2,w2,h2` → `extra` solo si el segundo rectángulo difiere del primero.
- Ids `K001`, `K002`… en orden; coordenadas a 6 decimales. Dedos, reposos, `stagger` y `split`: sin asignar.
- Leyendas, con la tabla de alineación del editor: si hay superior e inferior izquierdas, o superior e inferior centradas, vale la inferior; si hay una sola en las nueve de la cara, vale esa; si no, rótulo con todas unidas por espacio. La elegida es `text` si es un solo grafema y no es flecha, símbolo técnico ni uso privado (U+2190–21FF, U+2300–23FF, U+2B00–2BFF, U+E000–F8FF); una mayúscula sola pasa a minúscula si esta es un solo carácter (la de `İ` son dos, y se deja). Si no, `label` (recortado a 40). Se cuentan las leyendas que no se conservan.

**Escribir** JSON estricto que KLE abre, con el nombre en los metadatos. Primero las teclas sin girar, por filas; cada tecla girada en su propia fila con `r`, `rx`, `ry` en su centro. Error de posición ≤ 1e-6 u al releer. `text` y `label` como leyenda superior izquierda, igual que la escribe el usuario; si contiene un salto no existe por invariante.

Casos a mano:
- `[[{"r":30,"rx":6.5,"ry":4.25,"y":-1,"x":1},"",""]]` → centros (8,049038; 4,566987) y (8,915064; 5,066987), 30°.
- `[["Q",{"w":2},"!\n1"],[{"x":0.5},"A"]]` → `q` (0,5; 0,5), `1` (2; 0,5) w 2, `a` (1; 1,5).
- Crudo `["Q","W"],\n[{x:0.25,w:1.25,h:2,w2:1.5,h2:1,x2:-0.25},"Enter"]` → tercera tecla centro (0,875; 2), `extra` [-0,25 0 1,5 1], rótulo `Enter`.

### SVG

Autónomo, sin guiones ni recursos externos, 54 unidades por `u`, margen de 0,25 u, `viewBox` que contiene cada tecla girada, `<title>` con el nombre. Cada tecla es un grupo con `id` propio: contorno (unión visual con `extra`), y la letra o rótulo centrado, más pequeño si es largo. Con dedos: color por dedo, código del dedo y marca de reposo, para que no dependa solo del color. Todo texto ajeno, escapado como XML. Mismo teclado, mismos bytes.

## B. Consola

Dos idiomas, códigos, escape y escritura atómica como en U6 y U7. `ARCHIVO` es siempre el teclado propio.

| Orden | |
|---|---|
| `keyboard presets` | tabla: nombre, teclas, desplazamiento, partido, letras por defecto |
| `keyboard new ARCHIVO --preset P [--letters spanish\|us\|japanese\|none] [--fingering traditional\|symmetric] [--name N] [--overwrite]` | nombre por defecto: el del preset. `symmetric` en otro teclado: código 2. Avisa de lo que queda sin sitio |
| `keyboard show ARCHIVO` | nombre y resumen, un esquema por filas si los ids son de fila, y tabla: tecla, letra, dedo, reposo, x, y. Avisa de teclas con letra y sin dedo, dedos usados sin reposo y letras repetidas |
| `keyboard set ARCHIVO TECLA TEXTO`, `… TECLA --label R`, `… TECLA --clear` | exactamente una de las tres formas. `TEXTO` admite `U+00F1` |
| `keyboard swap ARCHIVO TECLA TECLA` | intercambia lo que llevan; la forma y los dedos no cambian |
| `keyboard finger ARCHIVO TECLA DEDO [--rest] [--shared-thumb]`, `… TECLA --clear` | `--rest`: pasa a ser su reposo. `--shared-thumb`: solo con LT o RT. Si la tecla era reposo del dedo anterior, ese reposo se retira y se avisa |
| `keyboard import KLE ARCHIVO [--name N] [--overwrite]` | dice teclas, letras, rótulos, adornos y leyendas no conservadas, y que faltan los dedos |
| `keyboard export ARCHIVO DESTINO [--format kle\|svg] [--with-fingers] [--overwrite]` | formato por extensión (`.json`, `.svg`). `--with-fingers` solo con SVG. En KLE avisa de lo que no guarda: dedos, reposos y pulgar compartido |

- `TECLA`: un id, sin distinguir mayúsculas, o el carácter que escribe. Si varias lo escriben, código 2 con sus ids; si ninguna, código 3.
- `set`, `swap` y `finger` reescriben `ARCHIVO` sin `--overwrite` y conservan permisos. Exportar sobre el propio `ARCHIVO`: código 6, aun con `--overwrite`.
- Archivo que no se puede interpretar: 4. Ruta que no existe o no se lee: 1, como en las demás órdenes.
- Un solo aviso por asunto, en el canal de errores.

## Terminado

Pasa la comprobación de `CLAUDE.md`; siguen las 392 pruebas anteriores; cada caso y cada error de arriba tiene prueba.
