# ZKA — aceptación formal U1 (r53)

**Resolución vigente:** U1 cerrada y aceptada; U2 autorizada, aún sin implementación. El usuario respondió «45. si» y «46. si» a las propuestas de [r52](U1-CIERRE-TECNICO.md). No volver a pedir esas aprobaciones. No confundir aceptación de U1 con aceptación de V1.

## Evidencia aceptada

- U1.1–U1.10: 16 pruebas distintas, 16/16 debug y 16/16 release. Restauración del ZIP privado y recompilación con Cargo home y target nuevos, nuevamente 16/16 en cada perfil. Registros aportados por el usuario; no se ejecutó Rust en el agente. Concordancia sintética: doce casos, 24 mapas, 233 entradas; no Gutenberg.
- NFC y EGC Unicode 18.0.0 según el vendor local; `unicode-normalization = 0.1.26`, `unicode-segmentation = 1.14.0`; Rust/Cargo 1.100.1, Windows x64 MSVC. Esto no confirma TP-026 ni conformidad completa.
- Base de fuentes: `zka-u1-0.0.14-dev-integral.zip`, commit `955be528a0b8922827b3395c1ecba51580047242`, manifest `zka-core 0.0.2-dev`. Cargo.lock real SHA-256 `1943CF68081F99159F15F65993EA9ED9FBA8CA5CF3FD8E31C36F2DC04E358108`.
- Paquete privado restaurado: `C:\Users\Zeldslayer\ZKA-cierre-U1-6959e87c\ZKA-U1-desarrollo-privado.zip`, SHA-256 comunicado `0E2039A6A5E3F4F79ED344B70D55DD94579F84904E26926A7448567EC46F2AD6`. Mantener local y no subir vendor ni corpus. El ZIP privado no incluye historial Git; conservar junto al bundle de fuentes. No inspeccionado aquí.

## Límites que continúan vigentes

Se aceptan los límites detallados en [r51](U1-REVISION-ACEPTACION.md) y [r52](U1-CIERRE-TECNICO.md). Desbordamiento real de acumuladores revisado estática/matemáticamente, no ejecutado; validar sumas alcanzables en fases posteriores. Aridad correcta como precondición de pattern_statistics; CLI experimental solo unigramas, E/S fallida y Unicode inválido de SO no ejercitados. T-100.1 completa (Gutenberg, hash de original/segmentos, equivalencia de perfil), T-101.1 Windows limpio, calibración de TP y todos los criterios V1 restantes no se consideran aprobados. No se relaja Q38.

## Puerta U2

Q46 solo autoriza primera implementación U2. Véase [arranque U2](ARRANQUE-U2.md). Q42 exige aprobación previa de correcciones, optimizaciones y refactorizaciones, aun equivalentes, y de los demás cambios protegidos. No se altera el código, no se ejecuta nueva prueba, no se confirma TP ni se autoriza U3–U9. La siguiente acción es confirmar interfaces públicas U2 y preparar un único RED.
