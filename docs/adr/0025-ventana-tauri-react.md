# La ventana se hace con Tauri + React

**Estado:** propuesto, 2026-12-28. Falta la aprobación del propietario (Q115). Cierra TP-008 y TP-015 y confirma lo provisional del ADR 0019. Está fuera de `docs/norma/`, que se conserva como se entregó.

La ventana de ZKA se hace con Tauri 2, React y TypeScript, con el teclado en SVG. La descarga principal lleva dentro el motor WebView2 de versión fija, para que funcione al extraer el ZIP, sin instalar nada ni internet. Los dos prototipos cumplían; el propietario encontró Tauri más amigable, y mover teclas y leer bien pesan más que el tamaño (Q106).

## Alternativa descartada

**egui:** ZIP de 6,7 MB frente a 421 MB, arranque de 0,4 s frente a 1,2 s en el equipo del propietario, un solo lenguaje y ningún motor ajeno. Empate en fluidez. La memoria no decide a su favor: el propietario leyó 116 MB como máximo en Tauri, sumando subprocesos, y 170,7 MB en egui. Se vuelve a egui si la descarga completa deja de abrir en Windows 10 sin internet y no se puede arreglar.

## Consecuencias

- El motor se limita para que no se conecte por su cuenta, y se comprueba en cada entrega: sin limitar, lo hizo.
- El motor fijo no se actualiza solo: cada entrega lleva uno reciente de Microsoft, con su firma comprobada.
- El programa pone los permisos de la carpeta del motor al arrancar. No funciona desde una carpeta de red.
- Antes de repartir ZKA hay que incluir los avisos y términos que pide WebView2. Prohíbe ponerlo bajo una licencia que obligue a dar el código.
- Se mantienen dos lenguajes. Rust es la única fuente de cifras; TypeScript solo las presenta.
- Habrá una segunda descarga, ligera, que usa el motor de Windows. Está sin probar y no sustituye a la completa.

Evidencia y límites: `docs/U12.md`.
