# PROTOTIPO DESECHABLE (Q51)

**Pregunta:** ¿bastan los conteos de V1 (n1, n2, n3) para calcular exactamente las métricas básicas de V2, y el resultado se reconoce como un teclado?

No es código de producto. Vive en la rama `prototipo/q51-teclado`.

## Supuestos (no aprobados como norma)

- QWERTY de España (Q61; la tabla de teclas de abajo es la latinoamericana inicial, `teclas.json` manda), geometría ISO, digitación tradicional fija. Espacio con pulgar derecho; variante con el izquierdo.
- El LF es Boundary: cada línea es una oración independiente. Resto: Preserve.
- Dos variantes del texto: `completo` y `sin_inicio` (sin las dos primeras palabras de cada línea; quita el sesgo de un texto ordenado que casi siempre empieza por «El»).

## Teclas (base / Shift / AltGr), dedo, unidades u; `x` es el borde izquierdo

Fila 0 (y=0, x desde 0, ancho 1): `|/°/¬` LP, `1/!` LP, `2/"` LR, `3/#` LM, `4/$` LI, `5/%` LI, `6/&` RI, `7//` RI, `8/(` RM, `9/)` RR, `0/=` RP, `'/?/\` RP, `¿/¡` RP; Retroceso (x=13, ancho 2, sin uso).
Fila 1 (y=1): Tab (ancho 1.5, sin uso), desde x=1.5: `q/Q/@` LP, w LR, e LM, r LI, t LI, y RI, u RI, i RM, o RR, p RP, `´/¨` RP (muertas), `+/*/~` RP; Enter (x=13.5, ancho 1.5, sin uso).
Fila 2 (y=2): Bloq Mayús (ancho 1.75, sin uso), desde x=1.75: a LP, s LR, d LM, f LI, g LI, h RI, j RI, k RM, l RR, ñ RP, `{/[/^` RP, `}/]/\u0060` RP (AltGr `^` y acento grave son muertas).
Fila 3 (y=3): Shift izquierdo LP (ancho 1.25), desde x=1.25: `</>` LP, z LP, x LR, c LM, v LI, b LI, n RI, m RI, `,/;` RM, `./:` RR, `-/_` RP; Shift derecho RP (x=12.25, ancho 2.75).
Fila 4 (y=4): Ctrl, Win, Alt izquierdos (1.25 cada uno, sin uso), espacio (x=3.75, ancho 6.25) RT o LT, AltGr RT (x=10, ancho 1.25), resto sin uso hasta x=15.

## Rutas (METRICS §3.1)

- Directo: `[tecla]`. Con Shift: `[Shift de la mano opuesta a la tecla, tecla]`. Con AltGr: `[AltGr, tecla]`.
- Acentos: ruta de la tecla muerta y después ruta de la letra base, según la descomposición NFD de un grafema con una sola marca: agudo `´`, diéresis Shift+`´`, circunflejo AltGr+`{`, grave AltGr+`}`. Bases admitidas: a e i o u y sus mayúsculas; `y`/`Y` solo con agudo. `ñ`/`Ñ` son tecla directa, no composición.
- Los signos sueltos ´ ¨ ^ y acento grave: ruta muerta y después espacio.
- Todo lo demás es inaccesible: interrumpe ventanas y cuenta en la cobertura.

## Cálculo: solo desde los conteos

Fórmulas de `docs/norma/METRICS.md` §3 y expansión de §3.1. Todo entero exacto. Clases de ventanas: internas a una ruta × C(g); una unión × C(g,h); dos uniones × C(g,h,j) con la ruta central de longitud 1. Está vetado leer el texto para obtener métricas.

## Valores esperados (calculados a mano; espacio RT)

| Texto | G | A | B | T | Esperado |
|---|---|---|---|---|---|
| `de` | 2 | 2 | 1 | 0 | SFB 1, ALT 0 |
| `ee` | 2 | 2 | 1 | 0 | SKB 1, SFB 0 |
| `Ab` | 2 | 3 | 2 | 1 | ALT 1, misma mano 1, SFB 0 |
| `á` | 1 | 2 | 1 | 0 | ALT 1 |
| `Él` | 2 | 4 | 3 | 2 | ruta ´, Shift derecho, e, l: SFB 1, ALT 2 |
| `a b` | 3 | 3 | 2 | 1 | ALT 2; con espacio LT, ALT 0 |
| `eoe` | 3 | 3 | 2 | 1 | SFS d1 posición igual 1; ALT 2 |
| `doe` | 3 | 3 | 2 | 1 | SFS d1 posición distinta 1 |
| `sdf` / `fds` | 3 | 3 | 2 | 1 | rolls de 2: 2 hacia dentro / 2 hacia fuera |
| `sfd` | 3 | 3 | 2 | 1 | redirect 1; un roll de 2 dentro y uno fuera |
| `a«b` | 2 | 2 | 0 | 0 | cobertura 2 de 3; ALT indefinido (null) |
| `¨` | 1 | 3 | 2 | 1 | Shift izquierdo, ´, espacio: ALT 1, misma mano 1 |

## Entregables en `prototipo/`

1. `volcar.rs`, ejemplo de Cargo (`[[example]] name = "volcar"`, ruta `prototipo/volcar.rs`): recibe un archivo y escribe n1, n2, n3 en JSON (listas `[grafemas, conteo]`, más N) usando `import::analyze` con la regla LF → Boundary.
2. `evaluar.py` (Python estándar): `evaluar(conteos, pulgar)` devuelve un dict con exactamente estas claves: `N, G, A, B, T, sfb, skb, alt, misma_mano, sfs1_igual, sfs1_distinto, roll_dentro2, roll_fuera2, redirect` (enteros), `por_tecla` {id: activaciones}, `por_dedo` {LP..RT: activaciones}, `sfb_pares` {"id1 id2": conteo}, `inaccesibles` {grafema: conteo}. El id de tecla es su carácter base; `shift_i`, `shift_d`, `altgr`, `espacio`. Como programa: `evaluar.py CORPUS` crea ambas variantes en un temporal, llama a `volcar` y escribe `prototipo/salida/resultado.json` = {variante: {"RT": {...}, "LT": {...}}} (`salida/` va en .gitignore).
3. `probar.py`: comprueba la tabla anterior a través de `volcar` real. Los ejemplos de texto se escriben a archivo temporal.
4. `teclas.json`: geometría, dedo, y leyendas base/shift/altgr de cada tecla, incluidas las sin uso; `evaluar.py` y la página leen de ahí.
