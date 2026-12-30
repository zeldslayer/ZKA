# Encargo U13-D: colores, reposo, letra, carga por capa y acceso a otros teclados

Decisiones: Q151 a Q164 (`APROBACIONES.md`). Unidad autorizada en Q159, con permiso para tocar el código aceptado que haga falta **sin cambiar ninguna cifra**.

Los valores de este documento son el oráculo. Si el código no los alcanza o parecen erróneos, se para y se informa.

## 1. Nombre del dedo (Q151)

`Finger::Lm` y `Rm`: «Medio izquierdo» y «Medio derecho» (`presentation/names.rs`); en inglés no cambia. En la leyenda, «Medios». Se cambia también en `docs/USO.md`, comentarios y nombres del código. No debe quedar «corazón» fuera de los documentos históricos (`ENCARGO-*`, `APROBACIONES.md`, `U*.md`).

## 2. Carga por capa y nivel (Q155)

En `Analysis`, dos funciones nuevas: `key_in(id, Slot) -> Option<Amount>` y `key_share_in(id, Slot) -> Option<Fraction>`, con el **mismo denominador** que `key_share`: todas las pulsaciones.

Cada pulsación pertenece a un solo sitio (capa y nivel):

- la tecla que escribe, al suyo; Enter, al que lo lleva;
- las que se mantienen para llegar a él (Shift, AltGr, tecla de capa), al sitio de la tecla que escribe;
- la tecla muerta, con lo que se mantiene para ella, a su propio sitio; la base, al suyo;
- con Bloq Mayús, la mayúscula de una racha se ve en Shift: la tecla que la escribe cuenta en el nivel con Shift de su misma capa (Normal → Shift, AltGr → Shift+AltGr), y las pulsaciones de Bloq Mayús, en ese mismo sitio. La tecla muerta de una racha sigue en el suyo.

**Invariante:** para cada tecla, la suma por todos los sitios es exactamente `key(id)`, con cualquier opción y también en `other_thumb`. Se prueba con todos los teclados de fábrica y con un teclado con capas.

Valores a mano, ISO de España (60), opciones por defecto salvo lo dicho:

| Texto | Normal | Shift |
|---|---|---|
| `aA1!` y salto de línea (7 pulsaciones) | C01 1, E01 1, C13 1 | C01 1, E01 1, B11 2 |
| `áÁ` (5) | C11 2, C01 1 | B11 1, C01 1 |
| `AB` con Bloq Mayús (4) | nada | C00 2, C01 1, B05 1 |
| `ÁÉ` con Bloq Mayús (6) | C11 2 | C00 2, C01 1, D03 1 |

`B11` es el Shift derecho, `C00` Bloq Mayús, `C11` el acento, `C13` Enter, `B05` la b, `D03` la e. Si algún id no es ese en el teclado, se usa el real y se dice.

En la ventana: `Session::view(layer, level, scope)` con `LoadScope::{All, Visible}`, `All` por defecto. Con `Visible`, el porcentaje de cada tecla es `key_share_in` del sitio a la vista; el color y la escala, frente a la mayor **de lo que se ve**. Si no hay ninguna pulsación ahí, todas dicen `0 %` y no hay escala. `View` trae además `visible_share`: la suma de lo que se ve, escrita, para la leyenda; `None` con `All`.

En la barra, con «Carga» elegida: «Todo» o «Solo lo que se ve». La leyenda dice «Color por carga, en % de las pulsaciones» o «Solo base, Shift: 17,34 % de las pulsaciones», y si es cero, «Solo base, AltGr: ninguna pulsación». La imagen y el SVG exportados llevan lo mismo que se ve: `LoadSvg` y `svg_load` ganan el nivel opcional, y con él el dibujo lleva esa frase bajo la escala. Sin él, el dibujo no cambia salvo la raya del punto 4.

## 3. Azul del tema oscuro (Q161)

`esquema.carga.oscuro`, de menos a más:
`#22262c #20344b #214166 #234e81 #245b9b #266ab6 #2979d1 #2b87ec #3d98fe`

El claro no cambia. Prueba: la luminancia sube en cada paso; la letra elegida por `letterOn` tiene contraste de 4,5 o más en los nueve pasos y en 100 puntos entre ellos.

## 4. Marca de reposo (Q156, Q162)

`KeyView` trae `rests`: los códigos de los dedos que reposan en ella.

- **Raya** bajo la letra, una por dedo: con dos (la barra compartida), una a cada lado del centro. Del color de la letra de la tecla. En las dos vistas y en el dibujo previo de «Nuevo teclado».
- En unidades del dibujo (60 por tecla): 20 de ancho y 4 de alto, a 13 del borde inferior; en el mapa de calor, 3 de alto y a 10 del borde, y la letra y el porcentaje suben lo justo para que nada se toque, en todas las teclas igual. En teclas giradas gira con ellas; con dos rayas en una tecla de una unidad caben las dos.
- **Vista por dedos:** las teclas de reposo llevan los colores de ahora y las demás, estos:

| | Meñique | Anular | Medio | Índice izq. | Índice der. | Pulgar |
|---|---|---|---|---|---|---|
| Claro | `#ec9993` | `#e5bc76` | `#bce4a1` | `#6dcfeb` | `#bfe6f2` | `#b2b2ba` |
| Oscuro | `#7f485d` | `#5b492a` | `#4c6b33` | `#164974` | `#3f6488` | `#34343a` |

- «Sin dedo» no cambia. La leyenda enseña los colores de las demás teclas y añade una muestra con la raya, «Reposo». Las barras de «Carga por dedo» siguen con los de ahora.
- Lector de pantalla: «reposo» en el nombre de la tecla.
- **SVG del núcleo** (`keyboard/svg.rs`): con dedos, raya y colores claros de la tabla; con carga, raya; sin dedos ni carga, no cambia ni un byte. Constantes de color en Rust y TypeScript iguales, con la prueba que ya las compara.

## 5. Pulgar compartido

Hecho en la rama: desmarcar «La comparten los dos pulgares». Falta que al volver a marcarla quede como estaba: si el pulgar de la tecla reposa en ella y el otro no reposa en ninguna, reposa también. La prueba de `edit.rs` pasa a esperar `(true, ["LT","RT"])` al final.

## 6. Cursivas (Q157)

El dibujo no cambia. En el panel, junto al nivel: «En cursiva: sale sola de su letra, no la has puesto tú.» para la mayúscula implícita y «En cursiva: es un rótulo, no escribe nada.» para el rótulo.

## 7. Letra (Q163)

- Menú «Apariencia» en la cabecera común, con «Letra»: «Noto Sans» (por defecto) y «Segoe UI (la de Windows)».
- Noto: `"Noto Sans Variable", "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif`. Segoe: la lista de ahora con `"Noto Sans Variable"` antes de `system-ui`.
- `@fontsource-variable/noto-sans`, versión fija, peso variable, recta y cursiva, todos sus subconjuntos con `unicode-range`. Servida desde el programa: nada de `data:` ni de red, y la CSP no se abre. OFL-1.1: su licencia entra en `LICENCIAS-VENTANA.txt`.
- La elección se guarda en `preferencias.json`, en la carpeta del programa. «Olvidar lo último usado» no la borra. Si el archivo falta, está roto o trae otra cosa, vale Noto y no hay error.
- Se aplica antes del primer dibujo, sin parpadeo. Las etiquetas siguen cabiendo en sus teclas con las dos.
- La imagen y el SVG exportados siguen con `sans-serif`: límite declarado.

## 8. Llegar a otros teclados (Q152, Q164)

- Botón «＋ Nuevo teclado», el primero de la barra y destacado. Sale de «Abrir», que queda para archivos.
- El nombre del teclado es un botón, con «cambiar ▾». Abre el mismo diálogo con título «Cambiar de teclado», la frase «Sustituye al que está abierto: lo que hayas cambiado en él no pasa al nuevo.» y el botón «Cambiar». Con cambios sin guardar se pregunta antes, como hoy.
- Lo marcado sale de `Session::current_choice() -> Option<Choice>`: la forma y el tamaño cuya geometría es la del teclado (sin mirar `shared_thumb`, dedos ni letras), y entre sus distribuciones la que más sitios comparte con él; si empatan, la primera del catálogo. Si ninguna forma coincide (importado de KLE), `None`: se abre con lo de siempre y sin decir que sea el actual.
- **Prueba:** todas las recetas del catálogo, recién creadas, dan su propia elección o una que construye el mismo teclado; también tras intercambiar dos teclas, quitar un dedo y dejar de compartir la barra.

## Lo que no puede cambiar

- Ninguna cifra: lo que escribe `zka` es idéntico byte a byte salvo «medio» por «corazón» y el SVG con dedos.
- El formato de los archivos de teclado y de proyecto.
- Sin red, sin telemetría, sin dependencias GPL. Ninguna regla ni cifra calculada en la interfaz.

## Comprobación

La de `CLAUDE.md` en la raíz y en `ventana/`; en `ventana/ui`, `npm run build` y `npm test`. Un commit por punto.
