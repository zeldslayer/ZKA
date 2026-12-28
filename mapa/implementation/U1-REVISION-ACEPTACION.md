# ZKA — revisión formal de aceptación U1 (r51)

**Estado propuesto:** U1.10 verificada; candidata a aceptación de U1, no cerrada. No autoriza U2 ni acepta V1. Revisión documental de la evidencia, no ejecución independiente de Rust/PowerShell.

## Evidencia y versión

- Fuente: consola aportada por el usuario después de `aplicar-u1-10-verificacion.ps1`. Debug: compilación incremental 0,42 s, salida Cargo 0, 16/16 nombres. Release: 0,62 s, salida 0, 16/16 nombres. Los dos casos nuevos y las catorce regresiones pasaron en ambos perfiles. El script comunicó `PASS: Cargo.lock, fourteen prior tests and all product source unchanged` y `PASS: U1.10 integrated verification in debug and release`.
- 16 pruebas distintas de integración, 32 ejecuciones satisfactorias en esta entrega, no 32 pruebas independientes; no se cuentan binarios con cero tests. No es benchmark.
- Referencia: `zka-u1-0.0.14-dev-integral.zip`, commit `955be528a0b8922827b3395c1ecba51580047242`, Cargo manifest `zka-core 0.0.2-dev` (la numeración de entrega no cambia la versión del manifiesto). SHA-256 `tests/integral.rs`: `CA3F7E5AB25C0B7FDD2DA0A6520ED79CA03E9D98223FA5316E9678FB562A0475`.
- Cargo.lock real esperado: `1943CF68081F99159F15F65993EA9ED9FBA8CA5CF3FD8E31C36F2DC04E358108`, conservado según la consola; bytes no incluidos en el ZIP recibido.
- Auditoría de esta revisión: CRC de los ZIP r50, 0.0.13 y 0.0.14 correcto; bytes de todos los archivos contenidos iguales a sus copias extraídas. Clonación real del bundle 0.0.14 y comparación de cada archivo rastreado con el ZIP, HEAD coincide. Todos los archivos src, tests anteriores, Cargo.toml y rust-toolchain.toml coinciden byte a byte con 0.0.13. Leídos SPEC, ACCEPTANCE, METRICS §1, GLOSSARY, contrato U1 y resoluciones Q37–Q44. No hay ejecución Rust ni PowerShell en el agente ni auditoría por revisor independiente.

## Matriz de aceptación limitada a Q43/Q44

| Contrato | Evidencia ejecutada | Estado |
|---|---|---|
| F02: CRLF/CR, NFC, EGC, caso/acentos, controles, límites | unicode, limites, transformaciones, integral; CLI Unicode | PASS de los casos previstos |
| Q11: Preserve/Remove/Boundary una vez; NFC y EGC tras Remove | transformaciones, integral | PASS |
| F03: n=1,2,3 y d=1,2,3 configurables, ventanas solapadas sin cruzar segmentos/documentos | unigramas, bigramas, trigramas, skipgrams, integral; d4 y distancias extremas | PASS |
| F04: N/T, C, porcentaje y tasa por grafema exactos, desconocido/cero/indefinido | disponibilidad, razones_extremas, integral | PASS |
| Aritmética comprobada U1.8 | distancias usize::MAX y razones u64::MAX en ambos perfiles; revisión de 8 incrementos checked_add y propagación Err | PASS de pruebas; Err(Overflow) de acumulación no ejecutado |
| CLI experimental (no CLI V1) | banana, Unicode/controles, vacío, cinco invocaciones inválidas; stdout/stderr y códigos correspondientes | PASS de casos previstos |
| Integración Corpus/Statistics | integrated_corpus_processing_preserves_all_family_maps_and_exact_rates: N=15, T1=15, T2=10, T3=6, S1=6, S2=3, S3=2; mapas completos, tasas, familia no solicitada | PASS |
| Concordancia sintética | reference_core_matches_twelve_audited_synthetic_oracle_cases: 12 fixtures, 24 mapas de n1/n2, 233 entradas | PASS; T-100.1 completa pendiente |
| Reproducibilidad de desarrollo Q40 | historial recuperado; lock protegido en host; dependencias y lock no en ZIP de fuentes compartido | Pendiente evidencia de restauración del paquete privado con lock/vendor |
| Versiones Unicode efectivas | versiones crate fijadas; r25 informa Unicode 18.0.0 en preprocesador externo, no evidencia directa del ZKA actual | Pendiente registro de ambas constantes desde vendor local |

## Límites explícitos, sin relajación de Q38

1. El contador real devuelve Err si falla checked_add; no entrega Counts parcial. La ruta de acumulación que excede u64 no se ejercitó dinámicamente y no es practicable con más de 2^64−1 ocurrencias residentes en memoria. Se propone aceptar la evidencia estática/matemática para U1, sin llamarla prueba dinámica, y verificar los desbordamientos alcanzables de suma/incremento en unidades posteriores. Si se exige inyección artificial en count, se necesita discutir seam Q44 y modificación Q42 antes de escribirla. Ninguna prueba obligatoria fallida puede darse por superada.
2. `pattern_statistics` documenta aridad correcta como precondición; no valida patrones malformados. Los datos públicos de Counts permiten construir snapshots sintéticos; no es validación de datos persistidos. No corregir ni ampliar sin aprobación cuando corresponda. Distancia cero excluida por NonZeroUsize.
3. CLI experimental solo expone unigramas; ramas de escritura fallida y Unicode inválido del SO inspeccionadas, no ejercitadas. `write_all` puede dejar stdout parcial ante error de E/S; se informa fallo, no se promete transacción sobre stdout. No es exportación atómica de V1. No se detectó fallo de una prueba ejecutada; no equivale a demostrar ausencia de defectos. No se optimiza ni refactoriza el código repetitivo de conteo por Q42.
4. T-100.1 solo sintéticos; Gutenberg 1342, verificación de hashes de original/segmentos y perfil equivalente siguen pendientes para V1. Las 12 entradas externas ya procesadas no prueban por sí mismas las reglas de transformación. BOM de codificación, entradas malformadas, equivalencia incremental, identidad/persistencia/particiones, composición, CLI final, formatos, benchmarks y Windows limpio T-101.1 quedan fuera de U1 o pendientes en las unidades V1 posteriores. No se confirma TP, incluida versión Unicode candidata, ni se exige anticipar V2.

## Recomendación y siguiente paso

Q38 exige pasar pruebas aplicables y registrar limitaciones; Q40 exige entrega recuperable y offline, Q41 evidencia trazable. Recomiendo cerrar U1 únicamente después de comprobar el checkpoint privado y de que el usuario acepte expresamente la revisión y los límites no dinámicos; U2 requiere otra autorización explícita. No hay una prueba ejecutada de U1 pendiente de corregir. No es una autorización tácita para cambiar requisitos.

Script preparado `verificar-cierre-u1.ps1`: comprueba huellas exactas, registra UNICODE_VERSION de ambas crates vendorizadas, copia únicamente Cargo.toml, Cargo.lock, toolchain, fuentes/pruebas verificadas y la configuración vendor y todo el vendor local (incluye paquetes adicionales ya presentes, por simplicidad y recuperación offline). Crea ZIP privado local en una carpeta nueva del usuario; restaura el ZIP y ejecuta `cargo test --frozen` para x86_64-pc-windows-msvc en debug y release con CARGO_HOME y target nuevos. No incluye corpus, caches, datos de usuario ni altera fuentes originales. Conserva el ZIP anterior y su bundle separadamente para historial. El script no prueba VM limpia ni es el paquete portable final. Necesita espacio para copias, ZIP y compilación; no borra directorios automáticamente. Solo enviar salida de consola, no vendor ni archivos privados. Si la versión no puede determinarse o falla una verificación, registrar el error antes de proceder.

La ejecución de este script no se ha efectuado aquí. La aceptación de U1 sigue pendiente; no comenzar U2 hasta autorización. No se altera la especificación ni se aplican correcciones/refactorizaciones/optimizaciones funcionales sujetas a Q42.
