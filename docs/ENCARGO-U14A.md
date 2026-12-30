# Encargo U14-A: distancias, estiramientos laterales, tijeras y filas

Decisiones: Q166 a Q175 (`APROBACIONES.md`). Norma: `METRICS.md` §4, D-077 y D-078. Permiso para tocar el código aceptado que haga falta **sin cambiar ninguna cifra que ya se da**.

Los valores de este documento son el oráculo. Si el código no los alcanza o parecen erróneos, se para y se informa.

## 1. Modelo

Todo en `u`. Cada tecla se mide en su **centro**, también las anchas y la barra (Q169). Las coordenadas de una mano son las del teclado giradas por el ángulo de esa mano, con `x` positiva hacia el meñique e `y` positiva hacia el pulgar, como `Keyboard::local`. No se redondea nada al calcular. Los umbrales se comparan con una tolerancia de 1e-9.

`h_f` es el reposo del dedo; `p`, la tecla que pulsa.

**Recorrido.** Cada pulsación va y vuelve: `2·d(p, h_f)`. En cada pareja de pulsaciones seguidas del mismo dedo se suma `d(p1,p2) − d(p1,h_f) − d(h_f,p2)`. Con la misma tecla, `d(p1,p2)` es 0: repetirla no suma nada (Q167). Las parejas son las mismas de SFB: lo que no se escribe, un corte o el final de un documento devuelven el dedo a su reposo. Shift, AltGr, capas y Bloq Mayús cuentan como cualquier pulsación.

Se da:

- recorrido total y sin pulgares (Q169), dividido por G, los grafemas escritos: «u por carácter»;
- recorrido de cada dedo, en u por carácter;
- alcance medio: `Σ d(p,h_f) / A`, en u por pulsación.

**Dedos contiguos:** misma mano, rangos que difieren en 1, sin pulgares. Solo ellos dan LSB y tijeras.

**LSB (Q170).** Separación añadida: `(x_ext − x_int) − (h_ext − h_int)`, con el dedo exterior menos el interior, en la `x` de la mano. Es LSB si llega al umbral: 1 u por defecto. El orden de las pulsaciones no importa. Juntarse, valor negativo, nunca es LSB.

**Tijeras (Q171).** `Δ` es la diferencia entre las `y` de las dos teclas, cada una medida desde el reposo de su dedo. Una fila: `0,75 ≤ |Δ| < 1,75`. Dos o más: `|Δ| ≥ 1,75`. El margen es para la columna interior de Corne, Sofle y ErgoDox, algo más baja. De cada clase se da también la parte «con el medio o el anular abajo»: el dedo de abajo es el de mayor `y` relativa.

Una pareja puede ser LSB y tijera. Denominador de las cinco: B, el de SFB.

**Filas (Q175).** De cada pulsación sin pulgar, la `y` de la tecla desde el reposo de su dedo, redondeada al entero más próximo: dos o más arriba (≤ −2), una arriba, reposo, una abajo, dos o más abajo (≥ 2). Más los pulgares aparte. Denominador: A. Las seis suman 100 %.

## 2. Sin reposo (Q168, Q173)

Si algún dedo con pulsaciones no tiene reposo, recorrido, alcance, LSB, tijeras y filas son **no disponibles**, y el análisis dice qué dedos faltan. Las demás métricas no cambian. Un dedo que no pulsa nada no importa.

Aviso, en ventana y consola: «El medio izquierdo no tiene reposo: márcalo en una de sus teclas. Sin él no hay recorrido, LSB, tijeras ni filas.» Con varios dedos, en una sola frase bien concordada.

**Editor:** un reposo solo se mueve. `Edit::SetRest` pierde el campo `rest`: siempre pone. La casilla marcada queda bloqueada, con su ayuda «Para moverlo, márcalo en otra tecla de ese dedo». Vale para las dos de los pulgares. Cambiar el dedo de una tecla o dejar de compartirla puede seguir dejando un dedo sin reposo: para eso está el aviso.

## 3. Interfaz del núcleo

- `Metric` gana LSB, tijera de una fila, de dos o más, y cada una con el medio o el anular abajo. Pasan por `metric()` y `per_thousand()`.
- `Analysis`: recorrido (total, sin pulgares, por dedo), alcance medio, filas, dedos sin reposo y parejas de una de esas métricas. Nombres a elegir, con la norma como guía.
- Parejas que más pesan: las diez teclas ordenadas `(primera, segunda)` con más sucesos, de LSB y de tijeras de dos filas; empates, por orden de teclas. Con su parte de B.
- `Options` gana el umbral de LSB: de 0,25 a 3 u, en centésimas exactas; por defecto, 1. Fuera de eso, error.
- Un módulo propio (`evaluation/reach.rs` o parecido) recibe teclas, dedos, pulsaciones y parejas y da todo esto; `measure` solo junta las parejas. Nada de geometría en `windows.rs`.
- Con mezclas todo sale por tasas, igual que hoy. Con conteos, los sucesos son enteros exactos.
- Mismas entradas, mismos bits: sumas en orden fijo.

## 4. Consola

`zka analyze` (texto y HTML) gana, tras lo que ya hay: las cinco métricas junto a SFB, una sección «Recorrido», una «Filas» y una «Parejas que más pesan», con el nombre de cada tecla (su letra base o su función; si no tiene, su id). Opción `--lsb 1.25`, con punto o coma. El umbral usado se escribe en el nombre o la explicación. Todo en español e inglés. Lo que ya salía no cambia.

## 5. Ventana

- **Lista corta:** tras Redirects, «LSB», «Tijeras de 2 filas» y «Recorrido» en «u/car.». La diferencia «vs. al abrir» del recorrido va en `u`, no en `pp`.
- **«Métricas completas»:** lo mismo que la consola.
- **«Opciones»:** «LSB desde», con el valor en `u`, paso 0,25. Se comporta como las demás opciones.
- No disponible se dice como hoy, nunca 0.
- El aviso de reposo, donde van los demás avisos.
- El panel no pierde filas a 1280×720 más allá de lo que obliguen las tres nuevas, y sigue sin cortar textos ni cifras.

## 6. Valores esperados

ISO de España (60), dedos y reposos de fábrica, Shift contrario. Recorrido total sin dividir; tolerancia 1e-6. `B` es 1 en todos.

| Texto | Recorrido | LSB | Tijera | Medio o anular abajo |
|---|---|---|---|---|
| `de` | 2,0615528 | no | no | – |
| `ee` | 2,0615528 | no | no | – |
| `rt` | 3,2807764 | no | no | – |
| `be` | 5,6671039 | sí | dos | no |
| `eb` | 5,6671039 | sí | dos | no |
| `cw` | 4,2976208 | no | dos | sí |
| `ex` | 4,2976208 | no | dos | sí |
| `te` | 4,5615528 | sí | no | – |
| `gd` | 2 | sí | no | – |
| `sc` | 2,2360680 | no | una | sí |
| `rd` | 2,0615528 | no | una | sí |
| `fe` | 2,0615528 | no | una | no |
| `aq` | 2,0615528 | no | no | – |
| `fj` | 0 | no | no | – |

- Con umbral 1,25, `te` y `gd` dejan de ser LSB y `be` sigue.
- En cuadrícula 4x12, Corne y Sofle, `be`, `te`, `gd` y `ni` son LSB, y `be`, `cw` y `ex`, tijeras de dos filas. En ISO `ni` no es LSB (0,25).
- Filas de `de be` en ISO: d, reposo; e, una arriba (dos veces); b, una abajo; espacio, pulgar. De 5: 20 %, 40 %, 20 %, 20 %.
- `1`: dos arriba, desde la fila de la `a`.
- `a b` sin que se pueda escribir lo de en medio no une nada.
- Todas las recetas de fábrica: ningún dedo con teclas que escriban se queda sin reposo. Si alguna falla, se informa sin arreglarla.

## Lo que no puede cambiar

- Lo que ya escribe `zka`, byte a byte, salvo las filas y secciones nuevas.
- Formatos de archivo. Sin red, sin dependencias nuevas, ninguna cifra calculada en la interfaz.
- Con 1,9 millones de tríos, el análisis no tarda más de un 10 % más.

## Comprobación

La de `CLAUDE.md` en la raíz y en `ventana/`; en `ventana/ui`, `npm run build` y `npm test`. Un commit por punto.
