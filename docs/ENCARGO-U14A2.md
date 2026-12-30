# Encargo U14-A2: la barra con los dos pulgares y tres ventanas mejor ordenadas

Decisiones: Q177 a Q184 (`APROBACIONES.md`). Norma: `METRICS.md` §3.2 y D-107, que Q180 amplía: una tecla compartida ya no tiene un pulgar fijo. Permiso para tocar el código aceptado que haga falta.

Los valores de este documento son el oráculo. Si el código no los alcanza o parecen erróneos, se para y se informa.

## 1. Regla

`shared_thumb` significa desde ahora **«la pulsan los dos pulgares, mitad y mitad»**. El formato de archivo no cambia y los teclados guardados con ella pasan a esta regla.

Si alguna tecla compartida, con dedo de pulgar, tiene pulsaciones, se mide dos veces: con **todas** las compartidas en el pulgar izquierdo y con todas en el derecho. Lo que se da es la **media de los dos escenarios**. Es escribir la mitad del texto con cada pulgar; dos espacios seguidos los pulsa el mismo.

- La media se hace en los sucesos y en sus denominadores, no en los porcentajes ya redondeados. Vale para carga, manos, todas las métricas (también SFS a más distancia y `community.*`), recorrido, alcance, filas, parejas que más pesan y mapa de calor.
- Con conteos es exacta: los sucesos son enteros o mitades de entero, sin pasar por decimales binarios. «Veces» y «Pulsaciones» escriben la mitad: `23,5`. Un entero sigue escrito como hoy.
- El pulgar asignado de una compartida deja de importar: `LT` o `RT` dan los mismos bits.
- Vale con los pulgares incluidos y excluidos. Excluidos solo quita lo que ya quitaba.
- **Sin reposo** (Q168): faltan los dedos que lo necesiten en cualquiera de los dos escenarios.
- **Si un pulgar no puede escribir todo lo que escribe el otro** (por ejemplo, la barra con AltGr): se usa solo el que escribe más grafemas del texto; si empatan sin cubrir lo mismo, el asignado. Un aviso lo dice: «Con el pulgar derecho no se puede escribir todo: las teclas compartidas van solo con el izquierdo.»
- Una tecla sin compartir, y por tanto todo teclado sin `shared_thumb`, da exactamente lo de hoy.

## 2. Núcleo

- `Analysis::other_thumb` y `is_comparable` desaparecen. En su lugar, los dos escenarios, izquierdo y derecho, y si se han repartido o solo vale uno. Nombres a elegir.
- La media, en un solo sitio y pequeño. Nada de condiciones «si es compartida» repartidas por cada métrica.
- Coste: el análisis de 1,9 millones de tríos no tarda más de un 10 % más que hoy, que ya mide dos escenarios.

## 3. Consola e informe

- La sección «Con el pulgar contrario» pasa a llamarse «Según el pulgar», con tres columnas: «Los dos», «Izquierdo», «Derecho». Las mismas filas. Inglés: «By thumb», «Both», «Left», «Right». Si solo vale uno, no hay columna «Los dos» y la nota dice por qué.
- El aviso de teclas compartidas: «Los dos pulgares se reparten a medias las teclas que comparten (A03): si usas siempre el mismo, asígnasela.»
- «Supuestos»: donde dice un dedo fijo por tecla se añade, solo si hay reparto, que las compartidas van a medias. Lo mismo en los límites del HTML.
- `keyboard finger ARCHIVO A03 LT+RT` (o `RT+LT`) da la tecla a los dos. `--shared-thumb` sigue valiendo y significa lo mismo. Dar la tecla a `LT` o a `RT` solo **deja de compartirla** y retira el reposo del otro, como en la ventana. `show` escribe siempre `LT+RT`. Ayuda en los dos idiomas.

## 4. Dedo de la tecla en la ventana (Q180)

- En la lista «Dedo», tras «Pulgar derecho (RT)»: «Los dos pulgares (mitad y mitad)». Se ofrece en cualquier tecla, como los demás dedos.
- Desaparece la casilla «La comparten los pulgares».
- Al elegirla, los reposos se tratan como hoy al marcar la casilla. Las dos casillas «Reposan» siguen igual.
- Color de la vista por dedos, exportaciones y deshacer, como hoy.

## 5. Ventana «Opciones del análisis» (Q181)

El botón «Opciones» abre un diálogo con un índice a la izquierda y las opciones a la derecha. Las categorías y opciones salen de una sola lista de datos: añadir una opción es añadir una entrada.

- **Qué se cuenta:** Ámbito, Pulgares.
- **Cómo se teclea:** Shift preferido, Bloq Mayús, Teclado numérico.
- **Umbrales:** LSB desde.

Cada opción lleva su nombre, sus valores, una explicación de dos o tres frases (qué cambia en las cifras y cuándo conviene) y «De fábrica: …». Los cambios se aplican al momento, como hoy. Lo distinto de lo de fábrica lleva una marca con texto, no solo color. Abajo, «Restaurar» (todo a lo de fábrica; apagado si no hay nada que restaurar) y «Cerrar». El botón de la ventana dice cuántas hay cambiadas: «Opciones (1)». El numérico, sin teclas numéricas, sale apagado con su motivo escrito y no cuenta como cambiado.

## 6. Panel de métricas (Q182, Q184)

- En la línea del título «Métricas»: a la derecha, «Opciones» y «Ver todas». El nombre del texto pasa a la fila de «Valor» y «vs. al abrir», recortado con puntos si no cabe y entero en su ayuda. Desaparecen la fila de «Opciones» y el botón de abajo.
- A 1280×720, con un proyecto abierto y sin avisos, todo el panel se ve sin desplazarse, también con la letra Segoe UI. «Calculando…» sigue anunciándose sin mover nada.
- Sin proyecto abierto, «Opciones» sigue estando; «Ver todas», como hoy.
- **Diferencias:** igual que al abrir, `–` tenue, con «sin cambio» para lectores de pantalla. Distinta, en negrita. Una diferencia que se redondea a cero no es «sin cambio»: sigue como hoy. Si no se puede comparar, `n/d` con su ayuda, no un guion. Sin verde ni rojo.

## 7. «Ver todas» (Q183)

El mismo índice que la ventana de opciones, en un componente común. Todo el contenido sigue en una sola lista que se desplaza; el índice lleva a cada parte y marca en cuál se está. Con teclado también.

Orden: Métricas; Carga; Recorrido; Filas; Parejas; Según el pulgar; Shift; Mayúsculas; Cobertura (con lo que no se puede escribir); Avisos; Datos del análisis. Una sección que no exista no sale en el índice. Ninguna sección ni fila de hoy se pierde. El orden se decide por un identificador de sección, no por su título. La consola y el informe **no** cambian de orden.

## 8. Valores esperados

ISO de España (60), dedos y reposos de fábrica. Media de los dos pulgares.

**`a b`** (3 pulsaciones, 2 parejas, 1 trío)

| Cifra | Izquierdo | Derecho | Los dos |
|---|---|---|---|
| Mano izquierda | 3 de 3 | 2 de 3 | 2,5 de 3 = 83,33 % |
| Pulgar izquierdo / derecho | 1 / 0 | 0 / 1 | 0,5 / 0,5 = 16,67 % cada uno |
| ALT | 0 | 2 | 1 de 2 = 50 % |
| Roll de dos hacia dentro, con pulgar | 1 | 0 | 0,5 = 25 % |
| Roll de dos hacia fuera, con pulgar | 1 | 0 | 0,5 = 25 % |
| Redirect, y con pulgar | 1 | 0 | 0,5 de 1 = 50 % |
| Alternación completa | 0 | 1 | 0,5 = 50 % |
| Recorrido total | | | 3,6055513 |

**` @`** (espacio, AltGr, 2)

| Cifra | Izquierdo | Derecho | Los dos |
|---|---|---|---|
| SFB | 0 | 1 | 0,5 de 2 = 25 % |
| ALT | 2 | 1 | 1,5 de 2 = 75 % |
| Pulgar derecho | 1 de 3 | 2 de 3 | 1,5 de 3 = 50 % |
| Alternación completa / dos y cambio | 1 / 0 | 0 / 1 | 0,5 / 0,5 |

- `a  b` (dos espacios): SKB 1 de 3 en los dos y en la media.
- `a b` con el reposo del pulgar derecho en AltGr (A04): recorrido del pulgar derecho, 3,75; total, 7,3555513.
- Barra dada solo a `RT`: `a b` da ALT 100 % y mano izquierda 66,67 %, lo de antes.
- Sin compartir (Corne, Sofle, ErgoDox, Ferris, 4x12): la salida de la consola no cambia ni un byte.

## Lo que no puede cambiar

- Formatos de archivo. Sin red, sin dependencias nuevas, ninguna cifra calculada en la interfaz.
- Lo que escribe la consola, salvo lo de §1 y §3.
- El panel no se ensancha ni corta textos a 1000×650, 1280×720 ni 1920×1080, en claro y oscuro.

## Comprobación

La de `CLAUDE.md` en la raíz y en `ventana/`; en `ventana/ui`, `npm run build` y `npm test`. Un commit por punto.
