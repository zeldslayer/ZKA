# ZKA — cierre técnico U1 y puerta de aceptación (r52)

**Estado:** checkpoint privado restaurado y verificado según la consola del usuario. U1 apta para propuesta de aceptación, no aceptada aún; U2 no autorizada. Complementa, no reemplaza retrospectivamente, la [revisión formal r51](U1-REVISION-ACEPTACION.md).

## Evidencia observada

Fuente: salida aportada por el usuario de `verificar-cierre-u1.ps1`. Ejecución en su host Windows, no en el agente. La receta r51 comprueba los hashes de Cargo.toml, Cargo.lock, rust-toolchain.toml, src y tests; empaqueta el vendor y configuración offline; restaura en otra carpeta y ejecuta Cargo con `--frozen`, `CARGO_HOME` y target nuevos. La consola informa ambas comprobaciones PASS. No se ha recibido ni inspeccionado el ZIP privado; su SHA-256 se transcribe de la consola, no se ha recalculado aquí.

| Comprobación | Esperado | Observado |
|---|---|---|
| Versión Unicode NFC, unicode-normalization 0.1.26 | Registrar | 18.0.0 |
| Versión Unicode EGC, unicode-segmentation 1.14.0 | Registrar | 18.0.0 |
| Toolchain | Registrar | rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0c 2026-11-05) |
| Target | x86_64-pc-windows-msvc | x86_64-pc-windows-msvc |
| Restauración debug | 16/16, salida 0 | 16/16, salida 0 |
| Restauración release | 16/16, salida 0 | 16/16, salida 0 |
| Código, tests y lock originales | Sin cambios | PASS |
| Recompilación con home y target nuevos | PASS | PASS |

16 pruebas distintas, 32 ejecuciones satisfactorias de restauración. No son 32 pruebas independientes ni un benchmark. Ambas pruebas integrales pasan, incluida la concordancia sintética de 12 casos (24 mapas de unigramas/bigramas), no Gutenberg.

## Identificadores de recuperación

- Archivo privado local: `C:\Users\Zeldslayer\ZKA-cierre-U1-6959e87c\ZKA-U1-desarrollo-privado.zip`.
- SHA-256 comunicado del ZIP: `0E2039A6A5E3F4F79ED344B70D55DD94579F84904E26926A7448567EC46F2AD6`.
- SHA-256 comunicado de Cargo.lock: `1943CF68081F99159F15F65993EA9ED9FBA8CA5CF3FD8E31C36F2DC04E358108`.
- Referencia de fuentes/historial r51: `zka-u1-0.0.14-dev-integral.zip`, commit `955be528a0b8922827b3395c1ecba51580047242`; conservar ese paquete y su bundle Git junto con el ZIP privado, que no incluye el historial Git. Cargo manifest: `zka-core 0.0.2-dev`.
- No subir vendor ni corpus. Se recomienda conservar una segunda copia local segura y el hash.

## Dictamen

Los dos pendientes operativos de r51 (registro Unicode efectivo y restauración privada offline) tienen evidencia positiva. Q40 queda respaldada para este checkpoint de desarrollo, no para distribución portable. Q38/Q41 siguen vigentes: ninguna prueba obligatoria fallida o pendiente puede darse por aprobada. Las limitaciones de r51 no se eliminan:

- Desbordamiento real de acumuladores: revisión estática/matemática de `checked_add` y propagación de error; no prueba dinámica de la rama. Sí hay pruebas dinámicas de razones y distancias extremas en debug/release. Verificar desbordamientos alcanzables de agregación/incremento cuando corresponda en unidades posteriores.
- Aridad válida de patrones como precondición; CLI experimental solo unigramas, ramas de error de E/S y Unicode inválido del SO no ejercitadas.
- T-100.1 completa (Gutenberg, hashes originales/segmentos y perfil equivalente), T-101.1 (Windows limpio sin herramientas de desarrollo) y los TP de V1 no quedan aprobados por este checkpoint. Registrar Unicode no equivale a confirmar TP-026.

## Decisiones propuestas, pendientes de respuesta

**Q45 — Aceptación U1.** ¿Aceptas cerrar U1 con las pruebas y evidencia de reproducibilidad observadas, y los límites explícitos de r51/r52, sin relajar las pruebas obligatorias de V1? Se recomienda sí.

**Q46 — Autorización U2, condicionada a Q45 afirmativa.** ¿Autorizas exclusivamente la primera implementación de U2 (extracción e importación incremental conforme a F01–F03, Q10–Q12, equivalencia con U1, TDD y Q42 intacta)? Preparar el contrato detallado y acordar las interfaces públicas de prueba antes del primer ciclo. No autoriza U3–U9, refactorización, corrección de errores, optimización, cambio normativo ni publicación. Esta propuesta no constituye aprobación ni autoriza todavía código U2.

No hay cambios de código ni nueva ejecución Rust/PowerShell por el agente. El estado actual es cierre técnico observado, aceptación formal pendiente.
