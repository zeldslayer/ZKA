# Encargo U13-A: editor de teclados con métricas

Decisiones: Q117 a Q128 y ADR 0025. Fuera de esta entrega: importar textos y explorar la estadística (U13-B), editar la forma física (Q122), comparar dos teclados (U15).

## Piezas

| Pieza | Qué esconde | Quién la usa |
|---|---|---|
| `zka_core::presentation` | Cómo se nombra y se escribe cada cifra, en español e inglés: porcentajes, conteos, «no disponible», nombre y frase de cada métrica, dedos, causas y avisos | Consola y ventana |
| `ventana/editor` (crate `zka-editor`) | Sesión de edición: teclado abierto, historia, lo guardado, repetidos, cálculo aparte, archivos y recuperación. No sabe de Tauri | Ventana y pruebas |
| `ventana` (Tauri + React) | Dibujar y recoger gestos. Ninguna cifra ni regla | El propietario |

`ventana` tiene su propio espacio de trabajo de Cargo: compilar y probar `zka` no exige WebKit ni Node.

## Paso 1. `presentation`

Se mueve de la consola, sin reescribir: `Lang`, `number.rs`, `Writer`, `Section` y las funciones de `cmd/analyze.rs` que construyen secciones, nombres, causas y avisos. En la consola quedan los argumentos, los archivos, la impresión y el HTML.

- **Nada de lo que escribe `zka` cambia**, ni en pantalla, ni en el informe, ni en los códigos de salida. Quien revisa lo compara byte a byte con el binario de `main`.
- Las funciones públicas no reciben tipos de la consola (`Args`, `Project`, `Source`, `Failure`): reciben lo que necesitan de ellos.
- Las pruebas que ya hay no se tocan, salvo la ruta de un `use`.

## Paso 2. `zka-editor`

- **Abrir:** uno de los 8 de fábrica (`Preset::build`), un JSON de ZKA o un KLE. Un KLE llega sin dedos y se dice.
- **Editar:** intercambiar los cuatro niveles de la capa a la vista o solo el nivel visible (`swap_layer`, `swap_slot`); poner, vaciar o anular un nivel; dedo; función; capa nueva. Un cambio que el núcleo rechaza no deja rastro y se explica con las palabras de `presentation`.
- **Historia:** deshacer y rehacer sin límite; deshacer hasta lo guardado deja de marcarse como cambiado.
- **Repetidos (Q127):** por cada grafema que está en más de un sitio, los sitios y cuál se usa en las rutas. Un mismo grafema en dos niveles de una tecla también cuenta. La mayúscula implícita, no: va con su letra.
- **Cálculo:** abre un proyecto sin modificarlo, lista corpus y compuestos y calcula en otro hilo. Solo cuenta el último cambio: un resultado de una versión anterior se descarta. Mientras tanto, el estado dice que las cifras son de antes.
- **Diferencia:** frente a lo último guardado, con el mismo texto y las mismas opciones. Lo que en un lado es «no disponible» no tiene diferencia.
- **Guardar:** escritura atómica; si el archivo cambió desde que se abrió, se para y pregunta. Nunca sobre un proyecto ni otra base SQLite. Exporta KLE con lo que se pierde, y SVG; el PNG sale de ese SVG en la ventana.
- **Recuperación:** copia aparte mientras haya cambios sin guardar; se ofrece al volver a abrir y se borra al guardar o descartar.
- **Lo último usado:** rutas en la carpeta del programa; se pueden olvidar.

## Paso 3. La ventana

- Barra: abrir, guardar, guardar como, exportar, deshacer, rehacer, capa, nivel, «solo este nivel», colores, zoom.
- Teclado en el centro; tecla elegida debajo, con cuatro niveles, dedo y función; métricas al lado (Q126): cobertura, SFB, SKB, SFS a 1, alternancia, redirects, carga por dedo y por mano, y «Ver todas». Opciones en un menú: ámbito, pulgares, Shift y Bloq Mayús.
- **Repetidos, señal clara:** marco a rayas y etiqueta `2×` en cada tecla, la que cuenta marcada «en uso», y una frase encima del teclado. No depende del color.
- **Colores:** por dedo y por carga, los que elija el propietario (Q129), todos en un solo archivo y con nombre, para poder ofrecer más después. La letra tiene contraste de 4,5 o más.
- Arrastrar con Escape para cancelar; elegir una tecla y luego otra; todo se puede hacer con el teclado.
- Textos de la ventana en un solo archivo por idioma (Q123).
- El motor, limitado como en `prototipo/u12` (`OPCIONES`), y los permisos de su carpeta puestos al arrancar.

## Paso 4. Paquete y comprobación

- `ZKA Ventana.exe` y `zka.exe` en el ZIP completo, con el motor; otro sin él (Q125). Avisos de licencia de Rust, de npm y de WebView2. Se revisa MPL-2.0 en `scripts/licencias.py`.
- En GitHub, para los dos paquetes: usuario sin privilegios y sin internet, cero conexiones en un minuto. El completo, además, sin el motor del sistema.
- **Valores esperados:** los da `zka keyboard analyze` de `main` con el mismo teclado, texto y opciones; tras una serie al azar de cambios, el JSON que guarda la ventana y las mismas órdenes de `zka keyboard` dan el mismo teclado.
- Rendimiento: con el corpus de 1,9 millones de tríos distintos, arrastrar no espera al cálculo.
