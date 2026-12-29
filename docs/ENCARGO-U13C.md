# Encargo U13-C: idiomas, distribuciones y tamaños

Decisiones: Q138 a Q140, Q142 y Q144 a Q149. Q138 y Q140 permiten ampliar U10, U11 y U13-A. **Lo que ya hay no cambia:** los ocho teclados de fábrica, los juegos `spanish`, `us`, `japanese` y `none` y sus análisis dan los mismos bytes. Rama `u13c`. Un commit por comportamiento, rojo antes que verde. Sin dependencias nuevas.

## Piezas

| Pieza | Qué esconde | Quién la usa |
|---|---|---|
| `keyboard::Recipe` | Forma, tamaño, distribución y dedos: si combinan, el teclado y lo que queda sin sitio. `Preset::build` sigue y se apoya en ella | Consola y ventana |
| `keyboard::catalogue` | Qué formas, tamaños y distribuciones hay, su grupo, con qué combinan y por qué no | Consola y ventana |
| `src/keyboard/letters/*.tsv` | Lo que escribe cada tecla en cada distribución | `keyboard` |
| `scripts/distribuciones.py` | Saca esas tablas de sus fuentes; se puede repetir | Mantenimiento |

Ninguna combinación ni nombre se decide en la interfaz.

## A. Formas y tamaños

**ABNT2** (`abnt2`), nueva: el bloque ISO, con B11 en x 12,75 de 1 u, que escribe, y el Shift derecho, B12, en x 14,125 de 1,75 u. Dedos como ISO; B11 y B12, RP.

**Tamaños** (`60`, `65`, `75`, `tkl`, `100`), para `ansi` e `iso`; `abnt2`, solo `60`, `tkl` y `100`. Sin tamaño, 60. El bloque principal conserva sus ids y su sitio. Centros en `u`; 1×1 si no se dice.

- **TKL.** Fila en y −0,75: F00 (Esc) 0,5; F01–F04 2,5 a 5,5; F05–F08 7 a 10; F09–F12 11,5 a 14,5; PSCR, SLCK y PAUS 15,75, 16,75 y 17,75. En las mismas x: INS, HOME, PGUP en y 0,5; DEL, END, PGDN en y 1,5; UP en 16,75, y 3,5; LEFT, DOWN, RGHT en y 4,5.
- **100.** TKL más el numérico, columnas 19, 20, 21 y 22: NUMLCK, NUMDIV, NUMMUL, NUMSUB en y 0,5; NUM7–9 en y 1,5; NUM4–6 en y 2,5; NUM1–3 en y 3,5; NUM0 en 19,5 de 2 u y NUMDEC en 21, y 4,5; NUMADD en 22, y 2, alto 2; NUMENT en 22, y 4, alto 2. En `abnt2`, NUMADD es de 1×1 en y 1,5 y se añade NUMSEP en 22, y 2,5.
- **65.** Cambian: Shift derecho en 13,125 de 1,75 u; A04, A05 y A06 de 1 u en 10,5, 11,5 y 12,5; desaparece A07. Se añaden UP 14,5, y 3,5; LEFT, DOWN, RGHT 13,5, 14,5 y 15,5, y 4,5; y en x 15,5, de arriba abajo, DEL, PGUP, PGDN y END.
- **75.** El de 65 más la fila y −0,5: F00 a F12 en 0,5 a 12,5, PSCR 13,5, INS 14,5 y DEL 15,5; la tecla de y 0,5 pasa a ser HOME.

Rótulos: `Esc`, `F1`…, `Impr`, `Bloq Despl`, `Pausa`, `Insert`, `Inicio`, `Re Pág`, `Supr`, `Fin`, `Av Pág`, `↑ ← ↓ →`, `Bloq Num`. En 65 y 75, A04 a A06 son `AltGr`, `Fn` y `Ctrl`. Las teclas de fuera del bloque principal no llevan dedo, salvo el numérico: NUM1, 4 y 7 RI; 2, 5, 8 y NUMDIV RM; 3, 6, 9, NUMMUL y NUMDEC RR; NUMSUB, NUMADD, NUMENT y NUMSEP RP; NUM0 RT; NUMLCK RI. Ningún reposo.

Teclas esperadas (60, 65, 75, TKL y 100): `ansi` 61, 68, 84, 87 y 104; `iso` 62, 69, 85, 88 y 105; `abnt2` 63, 89 (TKL) y 107 (100).

**El numérico escribe** cifras, `/ * - +`, Enter y el decimal: `,` con `german`, `brazilian` y ninguno más; NUMSEP, `.`. **Solo cuenta si se pide (Q140).** Una tecla es del numérico si su id empieza por `NUM`:
- Por defecto, el análisis no la usa nunca, ni aunque sea el único sitio de un carácter o el más corto; tampoco cuenta como repetida.
- Con `numpad` activado, **las cifras** se escriben con él, salvo `--key`. Los signos, el decimal y Enter siguen en el bloque principal: si no, cada punto y cada salto de línea de un texto iría al numérico. Un signo que solo esté en el numérico sí lo usa.

## B. Distribuciones

Una tabla por distribución: id, `plain`, `shift`, `altgr`, `shift-altgr`. La mayúscula implícita no se escribe.

| Grupo | Nombres | Fuente |
|---|---|---|
| Idiomas | `spanish`, `latam`, `us`, `us-intl`, `uk`, `french` (AZERTY), `german` (QWERTZ), `italian`, `portuguese`, `brazilian` (ABNT2), `japanese` | CLDR 43.1, `keyboards/windows`: `es-419`, `en…-extended` («United States-International»), `en-GB`, `fr`, `de`, `it…-var` («Italian (142)»: no; se usa `it`), `pt-PT`, `pt…-var` («ABNT2»). Los tres que ya hay no se tocan |
| Alternativas | `dvorak`, `dvorak-es`, `dvorak-latam` | CLDR `en…-dvorak`; xkeyboard-config `es(dvorak)` (el de I. Fernández Galván, con R y H cambiadas) y `latam(dvorak)`, el mismo que el de Windows de `dyskette/latam-dvorak-windows` |
| | `colemak` | xkeyboard-config `us(colemak)`: el multilingüe de colemak.com, con sus AltGr |
| | `colemak-es`, `colemak-latam`; y `norman`, `minimak-4`, `minimak-8`, `minimak-12` y `qwpr`, cada una sola, con `-es` y con `-latam` | Las letras de abajo sobre `us`, `spanish` o `latam` |
| Con pulgar | `maltron`, `maltron-es` | ILLDB `maltron-us-90.en.ergodox` y `maltron-us.en.matrix` |

Letras de las derivadas, sobre las 30 teclas D01–D10, C01–C10 y B01–B10 de `us`:

```
norman      qwdfkjurl; asetgynioh zxcvbpm,./
colemak     qwfpgjluy; arstdhneio zxcvbkm,./
minimak-4   qwdrkyuiop astfghjel; zxcvbnm,./
minimak-8   qwdrkyuilp astfghneo; zxcvbjm,./
minimak-12  qwdfkyuil; astrghneop zxcvbjm,./
qwpr        qwprfyukl; asdtghnioe zxcvbjm,./
```

- **Sobre `spanish` o `latam`:** cada letra se mueve con todos sus niveles (`€` va con la `e`), la ñ ocupa el sitio del `;` y lo demás se queda como en la base. La combinación pierde o repite algo: fallo.
- **`maltron`:** D `qpycb` `vmuzl`, C `anisf` `dthor`, C11 `'`, B01–B04 `,` `.` `j` `g`, B06–B09 `;` `w` `k` `x`, B10 `-`, E11 `/`; lo demás, como `us`. B05, vacía. `maltron-es`: la ñ en el sitio del `;` (B06), signos y muertas de `spanish` donde el teclado tenga la tecla. Shift de `, . ;` en `maltron`: `< > :`.
  - Pulgares: la `e` en el reposo del pulgar izquierdo (ErgoDox LT1, Corne LT3, Sofle LT5, Ferris LT1) y la capa `signos` en la tecla de al lado (LT2, LT2, LT4, LT2). En Ferris, Enter pasa a la capa `signos`, en la tecla del espacio.
  - Solo con `ergodox`, `corne`, `sofle` y `ferris` (Q147).
- **Muertas:** las que la fuente declara muertas, si la marca es una de las 13 de ZKA. En `us-intl`, `'` y `"` son `´` y `¨` muertas: sin otro sitio, el apóstrofo y las comillas no se pueden escribir; se dice en «sin sitio».
- Un carácter de la fuente que no sea un solo grafema representable se omite y el guion lo enumera.
- **Tecla que no existe:** C12 y D13 son la misma con otro sitio; B00 solo en `iso` y `abnt2`; B11 escribe solo en `abnt2` y `jis`. AltGr solo donde hay tecla AltGr.
- **Teclado de origen,** para decir qué queda sin sitio: `ansi` para `us`, `us-intl` y las alternativas sin sufijo; `abnt2` para `brazilian`; `jis` para `japanese`; `ergodox` para las Maltron; `iso` para el resto.
- **Por defecto:** `abnt2`, `brazilian`; el resto, como hasta ahora.
- Los avisos de CLDR y xkeyboard-config van en `LICENCIAS.txt` y en `LICENCIAS-VENTANA.txt`.

**Hecho** (5f1bcfb): A, B y C. Con guiones aparte (`u13c_letras.py`, `u13c_formas.py`): las 16 distribuciones que trae xkeyboard-config coinciden en `plain` y `shift`, salvo un `~` que Linux añade a `french`; las 17 derivadas, iguales a permutar a mano; las 11 formas con plano en QMK, idénticas.

**Límites que se aceptan:** en `us-intl`, `'` y `"` no se pueden escribir en los teclados grandes, porque ZKA no tiene «muerta y espacio». `french` en Corne y Ferris pierde `é è à`. `maltron-es` en Ferris no tiene acentos. La digitación simétrica no vale en `abnt2`.

## C. Consola

- `keyboard new … --preset P [--size 60|65|75|tkl|100] [--letters L]`. Combinación que no existe: código 2 y dice cuáles sí.
- `keyboard presets` añade `abnt2` y una columna de tamaños. `keyboard layouts [TEXTO]`, nueva: nombre, qué es, grupo y teclados con que va; con texto, solo lo que lo contiene en su nombre, idioma o alias, sin distinguir mayúsculas ni tildes.
- `keyboard analyze … --numpad`. Ayuda en los dos idiomas.

## D. Ventana

- **«Nuevo teclado…»** sustituye a la lista de fábrica del menú «Abrir». Un diálogo con tres pestañas, «Forma», «Tamaño» y «Distribución», y siempre a la vista: la búsqueda, lo elegido en una línea y **el dibujo del teclado que saldrá**. En «Distribución», por grupos.
- **Búsqueda única** en las tres cosas: «azerty», «alemán», «tkl», «dvorak latam» o «sin numérico» llevan a su opción. Sin tildes ni mayúsculas. Elegir un resultado la deja puesta sin cerrar.
- Lo que no combina se ve apagado y dice por qué; elegir otra forma conserva lo demás si combina y, si no, dice qué ha cambiado.
- Dice qué queda sin sitio antes de crear. Con cambios sin guardar, pregunta como al abrir. Se recuerda la última elección.
- **«Opciones»** gana «Teclado numérico: no se usa / para las cifras», apagada si el teclado no lo tiene.
- Las teclas que se añaden se ven y se pueden editar; las filas nuevas no encogen el dibujo más de lo que obliga su tamaño.
- **Repetidos:** las teclas `NUM` no cuentan como repetidas; las formas de 65 a 100 se reconocen como de fábrica. `keyboard show` dibuja el esquema también en ellas.
- Reglas de U13-A: cola única, textos en su archivo, teclado, tema, foco. El dibujo previo lo hace Rust y no bloquea; solo vale el último pedido.

## Valores esperados

Los fija quien revisa, con guiones aparte: los idiomas, contra xkeyboard-config; las derivadas, contra `latam(colemak)` y `us(norman)` y permutando a mano; los tamaños, contra planos ajenos. A mano:

| Caso | Esperado |
|---|---|
| `iso` + `latam` | nada sin sitio; `@` en AltGr+Q; ´ y ¨ en D11 |
| `iso` + `french` | D01 `a`, C10 `m`, E02 `é`, Shift+E02 `2`; ^ y ¨ muertas en D11 |
| `iso` + `german` | D06 `z`, B01 `y`, E11 `ß`, D11 `ü`; NUMDEC `,` |
| `ansi` + `spanish` | sin sitio `<` y `>`, como hoy |
| `iso` + `minimak-8-es` | D03 `d` con AltGr vacío, C08 `e` con AltGr `€`, C10 `ñ` |
| `iso` + `qwpr-es` | D10 `ñ`, C10 `e` |
| `ansi` + `colemak` | AltGr+C07 `ñ`, AltGr+C01 `á` |
| `corne` + `maltron` | `e` en LT3, capa en LT2, espacio en RT3 |
| `iso` + `maltron` | no combina |

## Terminado

Comprobación de `CLAUDE.md` y la de `ventana/`; siguen las pruebas anteriores; cada caso y cada error de arriba tiene prueba.

## Correcciones de la primera vuelta

1. **Repetidos de fábrica.** Un repetido es nuevo solo si no venía de fábrica en ninguna distribución de esa forma y tamaño: se compara con la que más se parece a lo que hay. Esperado: ningún teclado recién creado, en ninguna combinación que se pueda construir, enseña la señal fuerte; repetir a mano una letra la enseña, también tras guardar, cerrar y abrir.
2. **Orden.** `colemak-es` y `colemak-latam` van detrás de `colemak`, en la ventana y en la consola.
3. **Nombre.** El teclado creado en la ventana se llama como la línea de lo elegido, sin el 60 % ni la distribución si es la de siempre: `ISO`, `ISO · 100 % · Dvorak latinoamericano`. La consola sigue con el nombre de la forma.
4. **Menores.** No se repite debajo el nombre interno si dice lo mismo que el título (`ANSI`/`ansi`, `60 %`/`60`). F1 a F12, del mismo tamaño de letra. El SVG no corta `Bloq Despl`. «Olvidar» dice también que olvida la última elección.

## Correcciones de la revisión

La revisión independiente (61e271f) no halló ninguna cifra de fábrica cambiada en 1.051 ejecuciones ni influencia del numérico apagado en 768 casos. Demostró esto:

5. **Nombrar por carácter (media).** Una tecla nombrada por lo que escribe es la del bloque principal, en cualquiera de sus niveles; la del numérico, solo si es la única, o por su id. Esperado: en `iso`, `french`, 100, `finger F 1 LI` cambia E01, `analyze … --key 1=1` da `1=E01`; en español, `*` es D12 y `/` es E07.
6. **Apagado es apagado.** Una tecla `NUM` sin dedo no afecta al análisis sin `--numpad`. Y con él, sus modificadores y capas no se usan: solo las cifras.
7. **Búsqueda.** «con numérico» y «teclado numérico» dan solo 100; «sin numérico», los que no lo tienen. «qwerty», todas las que lo son; «flechas» y «funciones», todos los tamaños que las tienen; el nombre de un grupo, sus opciones. Enter antes de que llegue la respuesta la espera y no elige de la lista anterior.
8. **Guardar sin querer.** En la pregunta de cambios sin guardar, el foco inicial va a «Cancelar», venga de donde venga. Esperado: dos Enter seguidos en «Crear» no tocan el archivo.
9. **`recientes.json`.** Una elección dañada se pierde ella sola.
10. **Nombre de archivo propuesto:** `ISO 100 Dvorak latinoamericano`, sin signos.
11. **`USO.md`** dice que un teclado que pasa por KLE pierde qué teclas son del numérico, y que un id que empieza por `NUM` es del numérico. Al importar de KLE, la nota que ya sale lo añade solo si hay cifras repetidas.
