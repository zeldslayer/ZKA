# Encargo U12: dos prototipos de ventana

**Pregunta que contestan:** ¿con qué se hace la ventana de ZKA, Tauri + React o egui? Son desechables: van en `prototipos/`, rama `prototipo/u12`, y no se fusionan a `main`. Aquí no se decide el aspecto de la ventana definitiva, que es de U13. Decisiones: Q105 a Q109.

## Reparto

| Pieza | Qué es |
|---|---|
| `prototipos/comun` | Crate de Rust con todo lo que no es dibujar. Los dos prototipos lo usan; usa `zka-core` sin cambiarlo |
| `prototipos/tauri` | Ventana con React y SVG. Ya arranca con el motor incluido (`src/motor.rs`) |
| `prototipos/egui` | Ventana con eframe y `egui_extras` |

Sin fórmulas en las ventanas: posición, letras, métricas, filas ordenadas y progreso salen de `comun`. Se prueba `comun`; las ventanas no llevan pruebas unitarias.

## `comun`

- **Teclado:** ISO y ErgoDox de `Preset`, letras españolas y digitación tradicional. Los dos con una capa de demostración, `Números`, activada desde una tecla de pulgar en ErgoDox y desde AltGr derecha u otra tecla libre en ISO.
- **Vista:** capa y nivel (normal, Shift, AltGr, Shift+AltGr); por tecla, geometría, lo que escribe en ese nivel, dedo y carga.
- **Cambios:** intercambiar dos teclas de la capa a la vista (los cuatro niveles), deshacer, rehacer y volver al principio.
- **Resultados** tras cada cambio, de `zka_core::evaluation`: SFB en %, carga por dedo, alternancia y cobertura, y los milisegundos que ha tardado. Texto inventado, escrito en el código, de 150 palabras o más en español.
- **Tabla:** 100.000 filas inventadas y siempre iguales: patrón, apariciones, %, dedos. Buscar por texto y ordenar por cualquier columna, en los dos sentidos.
- **Tarea larga:** unos 10 segundos en otro hilo, con progreso y cancelar. Mientras corre se puede mover teclas y usar la tabla.
- **Medidas:** milisegundos hasta que se ve la ventana, memoria del programa y de sus procesos, y ruta del motor.

## La pantalla, igual en las dos

1. **Barra:** teclado, capa, nivel, zoom (50 a 300 %), giro de cada mitad (0 a 30°; en ISO, del teclado entero), deshacer, rehacer, volver al principio.
2. **Teclado:** colores por dedo o por carga; arrastrar una tecla sobre otra las intercambia, con la de destino resaltada, y Escape lo cancela. También sin arrastrar: elegir una y luego otra. Zoom con Ctrl + rueda; desplazar arrastrando el fondo.
3. **Resultados** al lado, con la diferencia frente al principio.
4. **Tabla** debajo, con búsqueda, orden y número de filas encontradas.
5. **Tarea:** iniciar, barra, cancelar.
6. **Pie:** medidas y botón «Copiar medidas», que da un texto corto con versión del motor, arranque, memoria, peor tiempo entre cuadros de los últimos 5 segundos, escala de Windows y tamaño de la ventana. Sin rutas ni nombres del equipo.

Todo en español y legible con la ventana a 1280 × 720 y a escala 150 %. Tema claro y oscuro según Windows. Ningún atajo ni mejora que tenga una y no la otra.

## Valores esperados

Los fija quien revisa, con el `zka` aceptado: `zka analyze` con el mismo teclado y el mismo texto da el SFB, las cargas y la cobertura de `comun`, antes y después de intercambiar dos teclas. Deshacer devuelve exactamente lo de antes. Los dos prototipos enseñan las mismas cifras.

## Comprobación en Windows, en GitHub

Motor del sistema retirado, usuario sin privilegios, sin salida a internet y carpeta con espacios, eñe y paréntesis. `--probar ARCHIVO` abre la ventana, espera a que se vea, escribe las medidas en JSON y cierra. Se anota: extraído, ZIP, arranque, memoria, líneas de código y tiempo de compilación.

No se puede comprobar ahí: comodidad, nitidez ni fluidez real. Eso lo juzga el propietario (Q108). El servidor de prueba es Windows Server 2022, no Windows 10.

## Averiguado con la prueba de arranque (2026-12-28)

- Con el motor oficial 159.0.4402.78 y el del sistema retirado, Tauri abre y todos sus procesos salen de la carpeta incluida. También con un usuario sin privilegios y sin internet: el programa pone solo los permisos de la carpeta. GitHub Actions, ejecución de la rama `prototipo/u12`, 2026-12-28.
- Ocupa **946 MB extraído y 436 MB en ZIP**, casi todo el motor: `msedge.dll` y `msedge_renderer.dll` suman 594 MB.
- Primer arranque, entre 4,0 y 5,6 s y unos 262 MB de memoria en el servidor de prueba.
- Condiciones de WebView2 (copia de scancode-licensedb; falta leer las del propio paquete): se puede incluir en el ZIP de un programa con función propia. Obliga a que quien lo reciba acepte unos términos que protejan a Microsoft, a avisar de SmartScreen si no se desactiva y de la recogida de datos, y a no ponerlo bajo una licencia que obligue a dar el código. No se puede repartir suelto.
- El motor puede enviar datos a Microsoft. «Sin telemetría» exige comprobarlo o decirlo.
