# Encargo U13-B: estadística e importar textos en la ventana

Decisiones: Q130, Q132 a Q137 y Q141. Fuera: crear mezclas, importar tablas ajenas, renombrar, borrar (Q136); variantes de teclado (U13-C).

## Piezas

| Pieza | Qué esconde | Quién la usa |
|---|---|---|
| `zka_core::explore` | Una familia de un corpus, un compuesto o una tabla externa: filtrar, ordenar, comparar, con sus cifras exactas | Consola y ventana |
| `zka_core::presentation` | Además: tabla en CSV y TSV, informe HTML, avisos y frases de la estadística y de la importación | Consola y ventana |
| `zka_core::files` | Escribir un archivo entero o nada, sin pisar un proyecto; carpetas como listas de `.txt`; línea de un fallo | Consola y ventana |
| `ventana/editor` | El explorador y la importación: sesión, hilos, progreso, cancelar. No sabe de Tauri | Ventana y pruebas |
| `ventana/app`, `ventana/ui` | La pestaña «Estadística» y el diálogo de importar | El propietario |

## Paso 1. Lo común (Q141)

Se mueve de la consola, sin reescribir: `source.rs`, `query.rs` (menos leer argumentos), `cmd/stats.rs`, `cmd/compare.rs`, `cmd/export.rs`, `cmd/report.rs`, `output.rs`, `input.rs` y la lectura de archivos de `cmd/import.rs`. En la consola quedan argumentos, impresión, códigos de salida y frases que citan opciones.

- **Nada de lo que escribe `zka` cambia:** quien revisa lo compara byte a byte con el de `main`, salvo los colores del SVG (Q130).
- Los errores públicos tienen tipo; la consola les pone código y frase.
- `ventana/editor/src/files.rs` y la copia de la orden de dedos desaparecen: usan lo común.

**Hecho** (839681c): 575 pruebas; 5.940 órdenes y 1.578 archivos idénticos a los del `zka` anterior, con dos comparaciones escritas aparte (`u13_igual.py`, `u13b_igual.py`).

## Paso 2. `ventana/editor`

**Explorador**
- Pide: texto (y otro para comparar), familia (n1, n2, n3 y los pares separados que tenga), búsqueda, columna y sentido, decimales de 0 a 8. Calcula en su hilo; solo cuenta la última petición. Da el total y las filas que se le pidan por rango, nunca todas.
- **Búsqueda:** los grafemas escritos, seguidos, dentro del patrón. Del largo de la familia es ese patrón, y si no se observó sale con su cero, o «no disponible» en una tabla incompleta. El espacio se puede escribir como espacio o `␠`. También `U+0020` como en la consola. Opción de solo invisibles.
- **Columnas:** patrón, conteo, %, por 100 grafemas; al comparar, % en A, % en B y diferencia B−A en puntos, que se ordena por tamaño como en la consola.
- Avisa si las reglas de los dos textos no son las mismas, si es una tabla externa (con su cobertura) y si la diferencia es aproximada.
- **Exportar:** lo que se ve (familia, búsqueda, orden y decimales) o todo, en CSV, TSV o HTML. El CSV usa el separador de listas y el decimal de Windows; si no se pueden combinar, `;` y su decimal, y se dice. Comparaciones: solo lo que ya sabe exportar la consola; si no sabe, no se ofrece.

**Importar**
- Crear un proyecto nuevo, o usar el abierto. Archivos o una carpeta (sus `.txt`, sin subcarpetas). Corpus nuevo, o añadir a uno, que crea otra versión.
- Hay que elegir «un archivo, un documento» o «una línea, un documento»: sin respuesta no se importa. Se explica la diferencia en una frase.
- Avanzado, con los valores de la consola: codificación, sustituir lo no válido, familias, quitar o cortar en ciertos grafemas, particiones, huellas.
- En otro hilo, con progreso por bytes y cancelar en menos de un segundo. **Cancelar o fallar deja el proyecto byte a byte como estaba**; si era nuevo, no queda archivo. Un fallo dice archivo y línea.
- Al acabar: documentos, grafemas y los mismos avisos que la consola, y el texto nuevo elegido en las dos pestañas.
- Un proyecto de una versión anterior no se actualiza sin preguntar: después, un `zka` anterior no lo abre.
- Sin importar, el proyecto sigue sin tocarse, ni sus fechas.
- Mientras se importa se puede seguir editando y consultando. Cerrar la ventana pregunta y cancela.

**Imagen por carga (Q137):** `Session::svg` con la vista por carga: azul claro del encargo U13-A, porcentaje en cada tecla y escala con sus valores, dentro del dibujo. Sin cifras al día no se exporta: se espera o se dice.

**Hecho** (b276ff9): 581 pruebas en la raíz y 92 en `ventana`; la consola, idéntica. Con comparaciones escritas aparte (`u13b_series.py`, `u13b_cancelar.py`): 188 tablas y 59 exportaciones iguales a las de `zka`, 47 importaciones con el mismo perfil y 28 fallidas que no tocan el proyecto. Con 519.000 tríos, ordenar y buscar tardan menos de 50 ms. Cancelar tarda menos de 40 ms y, como matar el proceso, deja el proyecto byte a byte igual.

- `store` gana `import.rs`, una publicación de la que se puede desistir (Q133, Q141). No cambia el formato.

## Paso 3. La ventana

- Pestañas «Teclado» y «Estadística»; el proyecto y el texto elegido, comunes y siempre a la vista. Cambiar de pestaña no pierde nada, tampoco un borrador.
- Tabla con filas virtuales, cabeceras que ordenan, selección que se puede copiar, invisibles visibles (`␠`, `U+…`). 500.000 filas sin tirones.
- «Importar textos…» en las dos pestañas y donde hoy se dice cómo abrir un proyecto.
- Mismas reglas que U13-A: cola única, textos en un archivo por idioma, teclado, tema, avisos propios.

## Valores esperados

Los da el `zka` de `main`: `stats show`, `stats compare` y `stats export` con las mismas peticiones, al azar; y tras importar con la ventana y con `corpus import` o `corpus add`, `stats export`, `profile show` y `corpus list` iguales. Exportar desde la ventana da el mismo archivo que la consola con las opciones equivalentes.
