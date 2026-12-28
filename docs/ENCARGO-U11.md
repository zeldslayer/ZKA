# Encargo U11: análisis de teclados

Base: Q92 a Q102, F09, F10, METRICS §3, D-074 a D-076, D-087, D-094, D-097 a D-100, D-107 (salvo intervalos y Finger Effort), D-108. Q93 autoriza cambiar U10. De V1 solo se añade: `lib.rs`, `args.rs`, `cmd/mod.rs`, `help.rs`, `fail.rs`, `text.rs`, y hacer visibles dentro de `cmd` la cabecera, el estilo y el escape de `report.rs`. Un commit por comportamiento, rojo antes que verde. Sin dependencias nuevas.

Tres módulos con interfaz pequeña: `keyboard` (qué hace cada tecla; no conoce corpus), `evaluation` (rutas y métricas; no conoce archivos ni consola) y `cmd/analyze.rs` (presenta; no calcula).

## A. Teclas: niveles, capas y funciones

**Sitio** (`Slot`): capa (`base` o una con nombre) y nivel `plain`, `shift`, `altgr`, `shift-altgr`. En cada sitio de cada tecla hay una cosa o nada:

- `text` y `label`, como en U10;
- `dead`: tecla muerta, con una de `´` `` ` `` `¨` `^` `~` `¸` `ˇ` `°` `˘` `˛` `˙` `˝` `¯`;
- `function`: `enter`, en cualquier sitio; `shift`, `altgr`, `caps` y `layer` (con el nombre de la capa), solo en `base`/`plain`, y entonces la tecla no lleva nada en los otros niveles de `base` ni en ninguna capa.

Reglas:

- **Mayúscula implícita (Q94):** si el nivel `shift` (o `shift-altgr`) está vacío y `plain` (o `altgr`) de esa capa es un `text` de un carácter cuya mayúscula es otro carácter, uno solo, ese nivel escribe la mayúscula. Se calcula al consultar; no se guarda. Se puede sustituir por otra cosa o anular (`null` en el archivo).
- **Capas:** nombre `[a-z0-9_-]{1,20}`, distinto de `base`; hasta 8. Una capa existe si alguna tecla tiene algo en ella o la activa.
- `legend`, `set_legend` y `swap` de U10 siguen, sobre `base`/`plain` los dos primeros. Se añaden sus versiones con `Slot`. `swap` intercambia los cuatro niveles de la capa indicada (`base` si no se dice) o un solo nivel; lo de otras capas no se mueve.

**Archivo, versión 2.** Se escribe siempre la 2. La 1 se sigue leyendo: cada `{"text"}` o `{"label"}` es `base`/`plain`; un rótulo `Shift` sigue siendo un rótulo.

```json
"letters":{"C01":{"plain":{"text":"a"}},"D03":{"plain":{"text":"e"},"altgr":{"text":"€"}},
  "B99":{"plain":{"function":"shift"}},"LT3":{"plain":{"function":"layer","layer":"signos"}},
  "C11":{"plain":{"dead":"´"},"shift":{"dead":"¨"}},"E01":{"plain":{"text":"1"},"shift":null}},
"layers":{"signos":{"D01":{"plain":{"text":"1"}}}}
```

Mismas reglas que en U10: una tecla por línea, orden fijo, lectura estricta con el sitio del error, ida y vuelta con los mismos bytes.

**KLE.** Leer: con pareja a la izquierda (o centrada), inferior → `plain`, superior → `shift`, inferior derecha → `altgr`, superior derecha → `shift-altgr`; ya no cuentan como no conservadas. Una mayúscula superior sobre su minúscula o sobre ella misma queda implícita. Un rótulo de `plain` que sin mayúsculas sea `shift`; `enter`, `return`, `intro`; `altgr`, `alt gr`; `caps`, `caps lock`, `bloq mayús`, pasa a función, y se dice cuántas. Escribir: solo `plain` arriba a la izquierda si no hay otra cosa explícita; si la hay, las cuatro posiciones de arriba. Funciones con su nombre (`Shift`, `AltGr`, `Caps`, `Enter`, la capa). Las capas no caben: se avisa, y `--layer` exporta una.

**SVG.** `plain` en el centro; explícitos y más pequeños, `shift` arriba a la izquierda, `shift-altgr` arriba a la derecha y `altgr` abajo a la derecha; la mayúscula implícita no se dibuja. `--layer NOMBRE` dibuja esa capa.

### Fábrica

Forma, dedos y reposos no cambian. `spanish`, además de lo de U10 (vale en todos los teclados que tengan la tecla y, para AltGr, tecla AltGr):

| Tecla | plain | shift | altgr |
|---|---|---|---|
| E00 | º | ª | \ |
| E01–E06 | 1 2 3 4 5 6 | ! " · $ % & | \| @ # `dead ~` — ¬ |
| E07–E10 | 7 8 9 0 | / ( ) = | |
| E11, E12 | ' ¡ | ? ¿ | |
| D03 | e | (implícita) | € |
| D11, D12 | `` dead ` `` + | `dead ^` * | [ ] |
| C11, C12/D13 | `dead ´` ç | `dead ¨` (implícita) | { } |
| B00, B08–B10 | < , . - | > ; : _ | |

`us`: shift de E00–E12 `~!@#$%^&*()_+`; D11 `{`, D12 `}`, D13/C12 `|`, C10 `:`, C11 `"`, B08 `<`, B09 `>`, B10 `?`. `japanese`: shift de E01–E09 `!"#$%&'()`, E11 `=`, E12 `~`, E13 `|`, D11 `` ` ``, D12 `{`, C10 `+`, C11 `*`, C12/D13 `}`, B08 `<`, B09 `>`, B10 `?`, B11 `_`.

Funciones en los clásicos: B99 y la última de la fila B `shift`; C13 `enter`; C00 `caps`; AltGr (A04 en ansi e iso) `altgr`. Los demás rótulos siguen.

Teclados pequeños (Q101), con cualquier juego de letras menos `none`:

| | corne | sofle | ferris | ergodox | ortho4x12 |
|---|---|---|---|---|---|
| capa `signos` | LT3 | LT5 | LT1 | LT1 | A05 |
| espacio (U10) | RT3 | RT5 | RT1 | RT1 | A06 |
| `enter` | RT2 | RT4 | LT2 | RT2 | A07 |
| `shift` | B00 B11 | B00 B11 | RT2 | B00 B11 | B00 B11 |

`<` deja B00. En ferris con `spanish`, B10 es `dead ´` / `dead ¨`. Capa `signos`, columnas 01 a 10:

| Fila | plain | shift |
|---|---|---|
| D | `1234567890` | 05 `·`, 08 `ª`, 09 `º`, 10 `-` |
| C | `@#€%&/()=+` | 01 `\|`, 02 `ç`, 03 `$`, 04 `¬`, 06 `\`, 09 `Ç`, 10 `_` |
| B | `<[]*"'¿?¡!` | 01 `>`, 02 `{`, 03 `}` |

Con `us` y `japanese`, además, shift de D01 `~`, D02 `` ` ``, D03 `^`.

«Sin sitio» pasa a ser: lo que escribe el teclado clásico de ese juego (iso, ansi o jis; textos y teclas muertas, en cualquier nivel) y no está en ningún sitio de este. corne y `spanish`: `~` muerta. ferris y `spanish`: `` ` ``, `^` y `~` muertas. iso y `spanish`: nada.

### Consola

- `set ARCHIVO TECLA …` admite `--level plain|shift|altgr|shift-altgr` y `--layer NOMBRE`, y otras formas: `--dead ´`, `--function shift|altgr|caps|enter`, `--hold-layer NOMBRE`. Crear una capa se dice.
- `swap` admite `--layer` y `--level`. `export` admite `--layer`.
- `show`: columnas tecla, letra, Shift, AltGr, Shift+AltGr, dedo, reposo, x, y (la implícita se ve); después, un esquema y una tabla por capa, solo con las teclas que llevan algo. Avisa de una capa sin tecla que la active. Un archivo de versión 1 con rótulos `Shift`, `Enter`, `AltGr` o `Caps` avisa de que para analizarlo hay que ponerlos como función.
- Una muerta se ve `‹´ muerta›`; una función, `‹Shift›`.
- `TECLA` por carácter busca primero en `base`/`plain` y después en el resto.

## B. Cálculo: `zka_core::evaluation`

```rust
pub struct Options { scope: Scope, thumbs: Thumbs, shift: ShiftHand, caps_lock: bool, chosen: BTreeMap<String, String> }
Frequencies::from_counts(&Counts) / Frequencies::from_composite(&Composite)
analyze(&Keyboard, &Frequencies, &Options) -> Result<Analysis, AnalysisError>
```

Con conteos, todo entero exacto; con una mezcla, tasas por grafema en `f64`, sumadas en orden fijo (METRICS §2: numeradores antes que porcentajes). Una familia que falte deja «no disponible», no cero, lo que depende de ella.

### Rutas

Ruta de un grafema: pulsaciones en orden. Sitio (capa, nivel): `[Shift][AltGr][capa][tecla]`, con lo que haga falta. Ese orden es una convención y se declara. `enter` escribe LF. Con tecla muerta: ruta de la muerta y ruta de la base, si el grafema en NFC es un carácter cuya descomposición es exactamente base y esa marca; muerta y espacio escriben la marca suelta.

- **Válida:** todas las teclas tienen dedo, y en cada pulsación las teclas mantenidas y la que se pulsa son de dedos distintos.
- **Qué Shift:** `opposite`, `left` o `right` da la mano preferida (`opposite`: la contraria a la de la tecla que se pulsa); si ninguna de esa mano es válida, otra válida, y se cuentan las veces. AltGr y capa: mano contraria si se puede. Empate: orden de las teclas.
- **Entre rutas:** menos pulsaciones; sin tecla muerta; todas las manos preferidas; orden de las teclas; orden de los sitios (`base` y luego capas; `plain`, `shift`, `altgr`, `shift-altgr`). `chosen` limita un grafema a las rutas que acaban en esa tecla.
- Sin ruta: inaccesible; interrumpe ventanas.

### Ventanas y métricas

METRICS §3.1 literal para n = 1, 2, 3, con denominadores físicos propios. `Scope::Alphabetic`: el primer punto de código cumple Alphabetic (`char::is_alphabetic`); lo demás interrumpe. Se registra la versión de Unicode.

Todas las de la tabla de METRICS §3, salvo Alt-fingering, con sucesos, `%` de su denominador y por 1000 grafemas producidos: SFB; SKB; SFS d1 (misma tecla y distinta); ALT; Same Hand; rolls hacia dentro y fuera n = 2 y 3, con los que llevan pulgar aparte; redirect y weak redirect, y con pulgar aparte; alternación completa, dos y cambio, cambio y dos, una mano; carga por dedo; las tres de equilibrio; KPG; cobertura por ocurrencias y única; vista `community.*` (§3.3) aparte. Además, pulsaciones por tecla, para el mapa. SFS d ≥ 2: solo si el perfil trae esa familia, todas las rutas usadas son de una pulsación y nada interrumpe; si no, «no disponible».

`Thumbs::Exclude` (§3.2) quita las ventanas con pulgar solo de ALT, Same Hand, ritmo, rolls y redirects. Con `Include`, si una tecla `shared_thumb` tiene pulsaciones, el análisis trae el escenario con el pulgar contrario en ellas, rehaciendo rutas: ALT, Same Hand, Full Hand Balance, SFB, SFS d1 y cobertura.

### Bloq Mayús (Q99)

Apagado por defecto. Con él, y si hay tecla `caps` con dedo: M son los grafemas de un carácter en mayúscula cuya minúscula, de un carácter, tiene ruta sin Shift. Una racha es una secuencia máxima de 2 o más de M en el texto. La racha se escribe `[Caps]`, las rutas de las minúsculas y `[Caps]`. Una mayúscula suelta, con Shift.

Sale exacto de n1, n2 y n3 para una y dos pulsaciones: en racha(X) = Σc∈M C(cX) + Σc∈M C(Xc) − Σc,c'∈M C(cXc'); empieza en X = Σ C(XY) − Σ C(cXY); acaba en Y = Σ C(XY) − Σ C(XYc); y C(aXY) o C(XYb) separan la unión con racha de la unión con mayúscula suelta. Si hay alguna racha, todo lo de tres pulsaciones queda «no disponible».

Siempre, con o sin la opción: mayúsculas, cuántas van en rachas de 2 o más y cuántas rachas (mayúscula: un carácter cuya minúscula es otro, uno solo).

### Aviso de inicios (Q97)

De C(LF, x): si hay 100 o más y un mismo grafema reúne el 40 % o más, se da el grafema y su parte. Umbral provisional. Sin LF en el corpus, no aplicable, y se dice.

### Valores

T-094.1, .3, .4, .5, .6 y .7; T-097.1 a .3; T-098.1 a .3; T-099.1 y .2; T-107.3, .4 y .6; T-108.4, y los ejemplos de METRICS §3, literales. T-094.2: al azar, con todas las rutas de A, contra una expansión tecla a tecla escrita en la prueba; con y sin Bloq Mayús (n ≤ 2). Con iso `spanish`: `ZKA` da 6 pulsaciones y 5 con Bloq Mayús; `HOLA MUNDO`, 19 y 14; `¿Qué?`, 9: `[Shift]¿ [Shift]Q u ´e [Shift]?`. Con corne `spanish`: `1` es `[LT3][D01]`; `ç`, `[Shift][LT3][C02]`. `A` con `left` en iso usa el Shift derecho y cuenta 1.

## C. `zka keyboard analyze`

`zka keyboard analyze TECLADO OBJETIVO [--scope text|alphabetic] [--thumbs include|exclude] [--shift opposite|left|right] [--caps-lock] [--key CARÁCTER=TECLA]… [--decimals N] [--report ARCHIVO.html] [--overwrite]`

- `OBJETIVO`: corpus o compuesto, como en `stats`. Con `external:`, código 4: llega en otra unidad. Sin ninguna ruta posible por falta de dedos, código 4 y qué hacer. `--caps-lock` sin tecla, código 2.
- **Consola:** de qué (teclado, objetivo con versión, opciones), cobertura y lo que falta (los diez más frecuentes), carga por dedo y mano, tabla de métricas, tabla que compara los tres modos de Shift (SFB, ALT, carga de los dos meñiques, pulsaciones por carácter, veces que no se pudo), mayúsculas seguidas, pulgar contrario y avisos. Cada sigla, con su nombre en claro. «no disponible» e «indefinido» no se confunden con 0.
- **Informe HTML:** lo mismo y un mapa de calor: el teclado dibujado con cada tecla coloreada por su parte de las pulsaciones y el número escrito, para no depender del color; modo claro y oscuro, móvil e impresión, política de contenido como en U7. Explica cada métrica en una frase y declara los límites: orden de los modificadores, digitación fija, Shift por letra. No afirma que un teclado sea mejor.
- Aviso de privacidad de U7 al escribir el archivo. No se escribe sobre el teclado, el proyecto ni una base SQLite.

## Terminado

Pasa la comprobación de `CLAUDE.md`. Las 448 pruebas siguen; solo cambian las de U10 que fijan lo que A cambia, y se listan. Cada caso y error tiene prueba. `USO.md` y la ayuda, con salidas reales.

## Añadidos tras la parte A

- El `—` de AltGr en E05 es hueco. El orden de las capas es por nombre. Las demás lecturas de la parte A quedan aceptadas.
- En `show`, lo vacío se escribe `--`, porque `·` es un carácter que algunas teclas escriben.
- `examples/evaluar.rs`: `evaluar TECLADO.json TEXTO.txt [scope=…] [thumbs=…] [shift=…] [caps]`, un documento por archivo, con las familias n1, n2, n3 y s1 a s3. Escribe un JSON con los sucesos y denominadores enteros, `null` si no está disponible: `sfb`, `skb`, `sfs1_same`, `sfs1_other`, `alt`, `same_hand`, `in2`, `out2`, `in2_thumb`, `out2_thumb`, `in3`, `out3`, `in3_thumb`, `out3_thumb`, `redirect`, `redirect_thumb`, `weak_redirect`, `alternate3`, `two_one`, `one_two`, `one_hand`, `community_in`, `community_out` como `[sucesos, denominador]`; `sfs2`, `sfs3` como `[misma tecla, distinta, denominador]`; `fingers`, `keys`, `missing` como objetos; `activations`, `graphemes`, `required`, `fallbacks`; `unique` como `[producidos, requeridos]`; `capitals` como `[mayúsculas, en rachas, rachas]`; y `other_thumb`, con las métricas del escenario contrario, o `null`. No es del producto: sirve al oráculo.
