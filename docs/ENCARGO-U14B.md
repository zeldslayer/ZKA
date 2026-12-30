# Encargo U14-B: el esfuerzo

Decisiones: Q186 a Q195 (`APROBACIONES.md`). Norma: `METRICS.md` §4 y §6, D-028, D-107, TP-017; Q189 sustituye la severidad de 0 a 3. Permiso para tocar el código aceptado que haga falta **sin cambiar ninguna cifra que ya se da**.

Los valores de §8 son el oráculo. Si el código no los alcanza o parecen erróneos, se para y se informa.

## 1. Modelo

El esfuerzo es un modelo con pesos elegidos, no una medida. Nunca se dice «mejor», «cómodo» ni «lesión».

**Tecla.** `x` e `y`, desde el reposo de su dedo y en su mano, como en U14-A. `v = |y| · sube` si está hacia arriba (`y < 0`) o `|y| · baja` si hacia abajo; `l = |x| · lado`. Con el peso `f` del dedo:

| Fórmula | Id | Esfuerzo |
|---|---|---|
| Suma | `sum` | `f · (1 + v + l)` |
| Línea recta (por defecto) | `straight` | `f · (1 + √(v² + l²))` |
| Logarítmica | `log` | `f · (1 + log₂(1 + √(v² + l²)))` |

Cada pulsación cuesta el esfuerzo de su tecla. Shift, AltGr, capas, teclas muertas y Bloq Mayús son pulsaciones como las demás. Mantenerlas no cuesta (V4).

**Parejas.** Las mismas parejas de pulsaciones seguidas de SFB. Se suma un castigo:

- **Mismo dedo**, teclas distintas (también un pulgar): tabla `same_finger`. La misma tecla repetida: 0.
- **Dedos contiguos** de una mano, sin pulgares: tablas `pinky_ring`, `ring_middle`, `middle_index`. Y si la pareja es LSB con el umbral de las opciones, además `lsb`.
- Lo demás: 0.

Cada tabla tiene tres valores según las filas que separan las dos teclas, con la `y` de cada una desde el reposo de su dedo y los márgenes de las tijeras: misma (`|Δ| < 0,75`), una (`< 1,75`), dos o más.

**Cifras**, todas por grafema escrito (G):

- total = teclas + parejas; cada parte por separado;
- teclas, por dedo (es el «Finger Effort» de D-107); parejas, por clase (las cinco);
- esfuerzo de una tecla suelta, sin contar cuánto se usa;
- las diez parejas ordenadas de teclas con más castigo acumulado; empates, por orden de teclas.

Con teclas compartidas, la media de los dos pulgares, como todo. Sin un reposo que haga falta, no disponible. Sin las parejas del texto, solo hay la parte de las teclas; el total, no disponible. Mezclas, por tasas. Mismas entradas, mismos bits.

**Carga objetivo (Q190).** Un perfil puede llevar diez porcentajes que suman 100. Entonces se da la desviación de cada dedo (carga − objetivo, en pp) y la total (la mitad de la suma de sus valores absolutos). No entra en el esfuerzo. Los de fábrica no llevan.

## 2. Perfiles

Pesos de 0 a 10 en centésimas exactas. De fábrica, no modificables:

| Id | Nombre | Índice | Medio | Anular | Meñique | Pulgar | Sube, baja, lado |
|---|---|---|---|---|---|---|---|
| `balanced` | Equilibrado | 1 | 1,1 | 1,3 | 1,6 | 1 | 1, 1, 2 |
| `light` | Suave | 1 | 1 | 1,1 | 1,2 | 1 | 1, 1, 2 |
| `strength` | Fuerza | 1 | 1 | 1,4 | 2,8 | 1 | 1, 1, 2 |
| `distance` | Solo distancia | 1 | 1 | 1 | 1 | 1 | 1, 1, 1 |

Todos, `straight`. Los tres primeros: mismo dedo 2,5, 3 y 4; meñique y anular 0,5, 1 y 1,5; anular y medio 0,1, 0,2 y 0,3; medio e índice 0, 0 y 0; LSB 1. «Solo distancia», todo 0 en las parejas.

Cada uno dice de dónde sale. Equilibrado: factores y tabla del modelo de Colemak-DH, a juicio de su autor; el LSB y el pulgar, de ZKA. Suave: de ZKA; sigue el orden de velocidad medido (índice y medio, más rápidos que anular y meñique). Fuerza: inverso del reparto de la fuerza de agarre medida (Li, 2002), que probablemente exagera el meñique. Solo distancia: sin juicio sobre dedos ni parejas.

**Archivo** (Q195): JSON, `"format": "ZKA-EFFORT", "version": 1`, con nombre, de qué perfil de fábrica se copió, fórmula, diez dedos, tres movimientos, cinco castigos y objetivo opcional. Validado como los teclados: tipos, límites, claves desconocidas y tamaño, con el sitio del error. Escritura segura, como los teclados. Uno por archivo en `datos/perfiles`, junto al programa; la ventana y la consola leen la misma carpeta. La variable `ZKA_DATA` cambia `datos` (pruebas). El nombre: 1 a 60 caracteres, sin repetir ninguno, tampoco los de fábrica; el del archivo se deriva de él y vale en Windows. Un archivo dañado se avisa y no impide usar los demás.

## 3. Núcleo

- Un módulo propio (`evaluation/effort.rs` o parecido) y pequeño. La geometría sale de `reach.rs`, sin repetirla.
- `Options` gana el perfil. El análisis da lo de §1. Los perfiles y su archivo, en su propio módulo, sin depender de la consola ni de la ventana.
- Con 1,9 millones de tríos, no más de un 5 % más de tiempo.

## 4. Consola e informe

- `keyboard analyze … --effort PERFIL`: id de fábrica, nombre de uno propio o ruta de un `.json`. Por defecto, `balanced`.
- Tras «Recorrido», sección «Esfuerzo»: perfil y fórmula; total, teclas, parejas; por clase de pareja; por dedo; las diez parejas que más pesan; y «Según el perfil», el total con los cuatro de fábrica y el elegido si es propio. Con una frase: es un modelo con pesos elegidos; solo se comparan cifras del mismo perfil. Si hay objetivo, sección «Carga objetivo».
- «Según el pulgar» gana una fila, «Esfuerzo».
- Grupo `zka effort`: `list`, `show PERFIL`, `copy PERFIL NOMBRE`, `set NOMBRE CLAVE VALOR`, `rename NOMBRE NUEVO`, `reset NOMBRE`, `delete NOMBRE --yes`. `set` admite fórmula, cada dedo, `up`, `down`, `side`, cada casilla de las tablas, `lsb` y el objetivo (los diez a la vez, o quitarlo). `reset` devuelve los pesos del perfil de fábrica del que se copió. Punto o coma. En un perfil de fábrica, `set`, `rename`, `reset` y `delete` se niegan y dicen cómo copiarlo.
- El informe HTML dice en «Límites» que el esfuerzo es un modelo; donde decía que no se mide, se corrige: no se mide la comodidad.
- Todo en español e inglés. Lo que ya salía no cambia.

## 5. Panel y opciones de la ventana

- **Lista corta:** «Esfuerzo» tras «Recorrido», en «/car.»; su ayuda dice el perfil y que es un modelo. El panel sigue cabiendo entero a 1280×720.
- **«Ver todas»:** «Esfuerzo» en el índice, tras «Recorrido», y «Carga objetivo» si la hay.
- **«Opciones»:** categoría «Esfuerzo», con el perfil (de fábrica y tuyos, en dos grupos), su explicación y un botón «Ver y editar perfiles…».
- «vs. al abrir» compara siempre con el mismo perfil.

## 6. Vista «Esfuerzo» del teclado

Tercera opción junto a «Dedo» y «Carga». Cada tecla lleva el esfuerzo de pulsarla, con dos decimales, y el azul de «Carga», de lo menor a lo mayor de las teclas que escriben (las demás no pasan del máximo: si no, Ctrl y Enter se llevan toda la escala); la escala lo dice. No depende del texto ni de la capa: funciona sin proyecto. Una tecla sin dedo o cuyo dedo no tiene reposo va sin cifra y se dice. La que comparten los pulgares, la media. La imagen y el SVG exportados llevan lo que se ve.

## 7. Ventana «Perfil de esfuerzo»

Con el componente de índice de U14-A2. A la izquierda, los perfiles, de fábrica y tuyos. A la derecha, el elegido, por partes: fórmula, dedos (izquierda y derecha, en espejo), movimientos, parejas, LSB y carga objetivo. **Cada parte explica qué cambia al subir o bajar su valor.** La fórmula se ve escrita con sus palabras y con un ejemplo calculado por el núcleo con el teclado abierto.

- De fábrica: se ve, no se edita, y dice de dónde sale. Botones «Copiar» y «Usar».
- Tuyo: se edita; «Guardar», «Restaurar» (pide confirmación), «Renombrar», «Copiar», «Borrar» (pide confirmación) y «Usar».
- «Mismos valores en las dos manos», marcado si coinciden: al cambiar un dedo cambia su pareja.
- Un valor que no vale se dice junto a su casilla y no deja guardar. Se admite punto o coma.
- Cerrar o cambiar de perfil con cambios sin guardar pregunta antes.
- Guardar el perfil en uso recalcula. Borrarlo vuelve a «Equilibrado» y lo avisa.
- El perfil elegido se recuerda en `preferencias.json`. Si ya no está, «Equilibrado» y aviso.

## 8. Valores esperados

ISO de España (60), dedos y reposos de fábrica, barra compartida. Tolerancia 1e-4.

**Esfuerzo de una tecla**

| | `f` | `g` | `e` | `a` | `p` | `b` | `z` |
|---|---|---|---|---|---|---|---|
| `balanced` | 1 | 3 | 2,3298 | 1,6 | 3,3889 | 4,1623 | 3,8627 |
| `light` | 1 | 3 | 2,1180 | 1,2 | 2,5416 | 4,1623 | 2,8971 |
| `strength` | 1 | 3 | 2,1180 | 2,8 | 5,9305 | 4,1623 | 6,7598 |
| `distance` | 1 | 2 | 2,0308 | 1 | 2,0308 | 2,8028 | 2,1180 |
| `balanced` con `sum` | 1 | 3 | 2,75 | 1,6 | 4 | 5 | 4,8 |
| `balanced` con `log` | 1 | 2,5850 | 2,2910 | 1,6 | 3,3324 | 3,0574 | 3,6345 |

**Textos con `balanced`**, sin dividir entre los grafemas

| Texto | Teclas | Parejas | Clase |
|---|---|---|---|
| `ee` | 4,6597 | 0 | – |
| `de` | 3,4298 | 3 | mismo dedo |
| `as` | 2,9 | 0,5 | meñique y anular |
| `sx` | 4,4385 | 3 | mismo dedo |
| `be` | 6,4921 | 1 | LSB |
| `te` | 5,1326 | 1 | LSB |
| `a b` | 6,7623 | 0 | – |
| `á` | 6,4 | 0 | – |
| `A` | 10,9666 | 0 | – |

- `be` con `--lsb 2`: parejas 0.
- `distance` en cualquier texto: teclas = pulsaciones por carácter × (1 + alcance medio), y parejas 0.
- Con los diez dedos a 0 y las tablas a 0, el total es 0 observado, no «indefinido».

## Lo que no puede cambiar

- Lo que ya escribe `zka`, byte a byte, salvo lo de §4. Formatos de teclado y de proyecto. Sin red, sin dependencias nuevas, ninguna cifra calculada en la interfaz.
- El panel no se ensancha ni corta textos a 1000×650, 1280×720 ni 1920×1080, en claro y oscuro.

## Comprobación

La de `CLAUDE.md` en la raíz y en `ventana/`; en `ventana/ui`, `npm run build` y `npm test`. Un commit por punto.

## Tras la revisión: correcciones

Cada una con su prueba (en la interfaz, donde haya lógica que probar; el resto se mira con Playwright).

1. **Renombrar y Copiar** con cambios sin guardar preguntan al confirmar el nombre, no solo al abrir el cuadro. Mientras el cuadro está abierto, los pesos no se editan.
2. **Archivo suelto con nombre de fábrica** (`--effort ruta.json`, id o nombre, en los dos idiomas y sin mirar mayúsculas): se rechaza al leerlo, como en la carpeta. Lo de fábrica se reconoce por su procedencia, nunca por el nombre.
3. **El perfil en uso cambia o desaparece por fuera.** La ventana lo vuelve a leer al abrir «Opciones» o «Perfil de esfuerzo» y al recuperar el foco. Si cambió, recalcula. Si no está o no vale, pasa a «Equilibrado» y avisa. La ventana de perfiles nunca se abre vacía.
4. **Dos programas a la vez.** Leer, cambiar y escribir un perfil va entero bajo un cerrojo del sistema (`File::lock` sobre un archivo de la carpeta; no hay cerrojos huérfanos). Con eso, diez `set` simultáneos dejan los diez cambios. Si el archivo cambió desde que se abrió la ficha, «Guardar» no lo pisa: lo dice y ofrece «Volver a cargar», «Guardar de todos modos» y «Cancelar».
5. **Errores de la ventana de perfiles, dentro de ella:** el del nombre, junto a su casilla; los demás, al pie. Ninguno queda detrás del diálogo.
6. **Esc repetido:** `Dialogo` atiende también `close` y sigue abierto si el programa no lo cerró. Vale para todos los diálogos.
7. **Panel a 1280×720:** toda diferencia cabe en una línea; la que no llega al último decimal se escribe `<0,01` con su signo delante y se lee entera en voz alta. Sin desplazarse con cualquier cambio, y con 8 px de sobra.
8. **Perfil recordado que ya no está:** se avisa una vez y la preferencia pasa a «Equilibrado».
9. **«Restaurar»** conserva lo que haya en la carga objetivo a la vista, también sin guardar.
10. **El ejemplo de la fórmula** sale siempre que haya alguna tecla con esfuerzo.
11. **El foco** no se pierde: tras «Copiar» y «Renombrar», al título del perfil; tras «Usar» y «Guardar», se queda en su botón o pasa a «Cerrar» si se apaga; tras «Borrar», al índice.
12. **`LEEME-VENTANA.txt`:** borrar `datos` borra también los perfiles propios; dice qué carpeta copiar para guardarlos.
13. **Mensajes:** el de un archivo que ya existe, en claro; todo en inglés con `--lang en`; `set`, `rename`, `reset` y `delete` avisan del archivo dañado que corresponde a ese nombre.
14. **Nombre largo sin espacios** en el índice: se parte, sin desplazarse a lo ancho.
15. **Renombrar** no pisa un archivo que ya esté en el destino, aunque esté dañado, salvo que sea él mismo.
16. **Textos.** Esfuerzo: «el peso del dedo, que crece con lo que la tecla se aparta de su reposo». Parejas: «dos teclas distintas seguidas» y «los pulgares no cuentan como contiguos». Línea recta: «mide la distancia en diagonal, con lo que pese cada dirección». LSB: el umbral está en «Opciones». Lo mismo en `USO.md` y en inglés.
17. Los mensajes de error de una casilla van en letra normal, no en negrita.
