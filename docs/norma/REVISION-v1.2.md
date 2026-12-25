# Revisión de integración v1.2

D-104–D-108: aprobadas explícitamente por el usuario con las modificaciones de la revisión crítica. 108 acuerdos aprobados, cero enmiendas propuestas. La aprobación global de la especificación y autorización de implementación siguen siendo independientes. v1.1 preservada sin cambios.

## Archivos modificados o añadidos

- ACCEPTANCE.md
- ACUERDOS.md
- ARCHITECTURE.md
- DECISIONES-TECNICAS.md
- GLOSSARY.md
- METRICS.md
- PENDIENTES.md
- README.md
- ROADMAP.md
- SPEC.md
- docs/adr/0026-particiones-de-documentos.md
- docs/concordancia.md
- REVISION-v1.2.md

## Verificaciones documentales realizadas

- D-001–D-108: secuencia íntegra, sin duplicados. Diff del prefijo de ACUERDOS contra v1.1: 6 líneas de anotación añadidas, cero líneas eliminadas o sustituidas; nuevas entradas al final. Cada D citado existe.
- 31 entradas TP, todas con referencia fuera del registro; no hay TP inexistentes. Se añadieron TP-012 a TP-031 como inventario de detalles revisables preexistentes o aprobados en esta ronda, no nuevos acuerdos de diseño. Todas tienen estado Provisional; los requisitos firmes (Rust, offline, etc.) no se reabren.
- 17 identificadores T originales de v1.2 presentes; 24 casos v1.2 en total. T-104.3 se divide en metadatos V1 y remuestreo V2; cinco documentos no implican exactamente cinco particiones ocupadas. T-105.4 no exige que huellas diferentes tengan índices diferentes. T-107.2 distingue dirección y equivalencia. T-108.4 comprueba denominador nulo. T-099.2 ya no incluye una tarea futura.
- METRICS §3 contiene tres filas de carga y ninguna fila Hand Balance sin calificar. 25 ADR existentes, 0025 reservado; 0026 documenta la decisión sin fijar K definitivo.
- Validación cruzada con pliegues separados antes de optimizar; no se sustituye una validación independiente cuando se afirma generalización fuera del corpus. Se distingue ocupación positiva tras procesamiento y recuento agregado de huellas; las huellas individuales no salen por defecto.
- Auditoría léxica inicial: clasificación por aparición en líneas de Markdown, excluyendo este informe para evitar autorreferencia. Historial preservado (D-106 revisada) es categoría separada; usos contextuales incluyen distribuciones candidatas, estado de aprobación, términos de glosario, referencias de archivo y pruebas de trazabilidad. No se trata una coincidencia léxica como evidencia automática de elección provisional. Revisión centrada en documentos vigentes, no reescritura histórica.

| Categoría | Apariciones |
|---|---:|
| TP | 38 |
| historial | 43 |
| pendiente | 8 |
| uso contextual | 24 |

## Límites y decisiones de integración

- TP-001 (256) y TP-012 (10) son valores iniciales revisables; no se ha medido almacenamiento. TP-021 mantiene referencia exploratoria inicial y exige calibrar mínimos y concentración, no estima independencia estadística.
- TP-002 requiere contrato exacto de serialización; no hay implementación de hash. Se registra que extractores distintos y corpus independientes pueden producir fugas.
- El registro TP no constituye confirmación de rendimiento, equivalencia ergonómica, compatibilidad o concordancia externa. No se han ejecutado pruebas del software, benchmarks, fixtures, ni prototipos. No se ha escrito código de la aplicación.
- Se conserva la distinción entre requisitos aprobados y elecciones técnicas provisionales. No hay preguntas `[Confirmar]` explícitas en la fuente v1.2; los pendientes se resolverán por versión. El informe usa la auditoría inicial, no impone un control léxico perpetuo.

## Detalle de la auditoría léxica

| Archivo y línea | Apariciones | Clasificación |
|---|---:|---|
| ACCEPTANCE.md:99 | 1 | uso contextual |
| ACCEPTANCE.md:102 | 1 | uso contextual |
| ACCEPTANCE.md:127 | 1 | uso contextual |
| ACCEPTANCE.md:134 | 2 | uso contextual |
| ACUERDOS.md:7 | 1 | historial |
| ACUERDOS.md:15 | 1 | historial |
| ACUERDOS.md:44 | 1 | historial |
| ACUERDOS.md:52 | 1 | historial |
| ACUERDOS.md:66 | 1 | historial |
| ACUERDOS.md:80 | 1 | historial |
| ACUERDOS.md:81 | 1 | historial |
| ACUERDOS.md:111 | 1 | historial |
| ACUERDOS.md:123 | 1 | historial |
| ACUERDOS.md:153 | 1 | historial |
| ACUERDOS.md:156 | 1 | historial |
| ACUERDOS.md:159 | 1 | historial |
| ACUERDOS.md:161 | 1 | historial |
| ACUERDOS.md:172 | 1 | historial |
| ACUERDOS.md:173 | 1 | historial |
| ACUERDOS.md:174 | 1 | historial |
| ACUERDOS.md:177 | 1 | historial |
| ACUERDOS.md:180 | 1 | historial |
| ACUERDOS.md:183 | 1 | historial |
| ACUERDOS.md:185 | 1 | historial |
| ACUERDOS.md:187 | 1 | historial |
| ACUERDOS.md:188 | 1 | historial |
| ACUERDOS.md:189 | 1 | historial |
| ACUERDOS.md:190 | 1 | historial |
| ACUERDOS.md:191 | 1 | historial |
| ACUERDOS.md:192 | 1 | historial |
| ACUERDOS.md:198 | 1 | historial |
| ACUERDOS.md:199 | 1 | historial |
| ACUERDOS.md:201 | 1 | historial |
| ACUERDOS.md:203 | 1 | historial |
| ACUERDOS.md:205 | 1 | historial |
| ACUERDOS.md:207 | 1 | historial |
| ARCHITECTURE.md:17 | 1 | uso contextual |
| ARCHITECTURE.md:32 | 1 | TP |
| ARCHITECTURE.md:52 | 1 | uso contextual |
| DECISIONES-TECNICAS.md:3 | 1 | uso contextual |
| DECISIONES-TECNICAS.md:7 | 1 | uso contextual |
| DECISIONES-TECNICAS.md:13 | 1 | TP |
| DECISIONES-TECNICAS.md:14 | 1 | TP |
| DECISIONES-TECNICAS.md:15 | 1 | TP |
| DECISIONES-TECNICAS.md:16 | 1 | TP |
| DECISIONES-TECNICAS.md:17 | 1 | TP |
| DECISIONES-TECNICAS.md:18 | 1 | TP |
| DECISIONES-TECNICAS.md:19 | 1 | TP |
| DECISIONES-TECNICAS.md:20 | 1 | TP |
| DECISIONES-TECNICAS.md:21 | 1 | TP |
| DECISIONES-TECNICAS.md:22 | 1 | TP |
| DECISIONES-TECNICAS.md:23 | 1 | TP |
| DECISIONES-TECNICAS.md:24 | 1 | TP |
| DECISIONES-TECNICAS.md:25 | 2 | TP |
| DECISIONES-TECNICAS.md:26 | 1 | TP |
| DECISIONES-TECNICAS.md:27 | 1 | TP |
| DECISIONES-TECNICAS.md:28 | 1 | TP |
| DECISIONES-TECNICAS.md:29 | 1 | TP |
| DECISIONES-TECNICAS.md:30 | 1 | TP |
| DECISIONES-TECNICAS.md:31 | 1 | TP |
| DECISIONES-TECNICAS.md:32 | 1 | TP |
| DECISIONES-TECNICAS.md:33 | 1 | TP |
| DECISIONES-TECNICAS.md:34 | 1 | TP |
| DECISIONES-TECNICAS.md:35 | 1 | TP |
| DECISIONES-TECNICAS.md:36 | 1 | TP |
| DECISIONES-TECNICAS.md:37 | 1 | TP |
| DECISIONES-TECNICAS.md:38 | 1 | TP |
| DECISIONES-TECNICAS.md:39 | 1 | TP |
| DECISIONES-TECNICAS.md:40 | 1 | TP |
| DECISIONES-TECNICAS.md:41 | 1 | TP |
| DECISIONES-TECNICAS.md:42 | 1 | TP |
| DECISIONES-TECNICAS.md:43 | 1 | TP |
| GLOSSARY.md:45 | 1 | uso contextual |
| GLOSSARY.md:189 | 2 | uso contextual |
| GLOSSARY.md:255 | 2 | uso contextual |
| GLOSSARY.md:257 | 2 | uso contextual |
| GLOSSARY.md:288 | 2 | uso contextual |
| METRICS.md:86 | 1 | TP |
| METRICS.md:88 | 1 | TP |
| METRICS.md:92 | 1 | TP |
| METRICS.md:94 | 1 | TP |
| PENDIENTES.md:1 | 1 | pendiente |
| PENDIENTES.md:5 | 1 | pendiente |
| PENDIENTES.md:21 | 1 | pendiente |
| PENDIENTES.md:23 | 1 | pendiente |
| PENDIENTES.md:37 | 2 | pendiente |
| PENDIENTES.md:39 | 1 | pendiente |
| PENDIENTES.md:44 | 1 | pendiente |
| README.md:3 | 1 | uso contextual |
| README.md:5 | 1 | uso contextual |
| REVISION-v1.1.md:12 | 1 | historial |
| REVISION-v1.1.md:28 | 3 | historial |
| REVISION-v1.1.md:29 | 3 | historial |
| SPEC.md:3 | 1 | TP |
| SPEC.md:29 | 1 | uso contextual |
| SPEC.md:30 | 1 | uso contextual |
| SPEC.md:56 | 2 | uso contextual |
| docs/adr/0008-evaluacion-estadistica-y-secuencial.md:3 | 1 | historial |
| docs/adr/0014-optimizacion-escalonada.md:3 | 2 | historial |
| docs/adr/0019-motor-rust-e-interfaz-tauri.md:5 | 1 | historial |
