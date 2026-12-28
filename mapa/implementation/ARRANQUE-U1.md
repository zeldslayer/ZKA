# Arranque de U1 — núcleo estadístico de referencia

Estado: Q43 aprobada. Q44 aprobada expresamente («44. Sí»). La planificación V1 sigue cerrada. Esta nota no altera la base v1.2.

## Alcance

F02–F04 (porción del núcleo de referencia): textos Unicode ya decodificados, límites semánticos explícitos, CRLF/CR a LF, NFC y EGC, Preserve/Remove/Boundary según Q11; familias n=1,2,3 y skipgrams d=1,2,3 configurables, conteos y denominadores exactos, aritmética comprobada, disponibilidad y tasas derivadas; CLI experimental. La decodificación de archivos y lectura incremental corresponden a U2. Identidad persistida, composición, SQLite, interfaz gráfica y distribución portable quedan fuera de U1. El BOM de codificación se excluye una vez en la extracción; el núcleo no elimina U+FEFF interiores ni confunde un bloque de lectura con un límite.

## Q44 — interfaces públicas de prueba aprobadas

- `corpus::process`: recibe documentos con segmentos Unicode ya decodificados y reglas explícitas (Preserve por defecto). Devuelve segmentos de grafemas procesados, sin fusionar límites. Comprueba NFC, EGC, CRLF/CR, filtro de una pasada y resegmentación tras Remove. No comprueba decodificación de archivos ni conteos.
- `statistics::count`: recibe el resultado de Corpus y familias solicitadas. Devuelve N, mapas de conteos completos y T por familia, consultas de patrón y razones exactas con estados tipados; errores de parámetros/desbordamiento sin publicar un resultado completo. Comprueba matemáticas y disponibilidad, no importación ni persistencia. Las claves lógicas conservan grafemas ordenados; la representación interna puede evolucionar según Q42.
- CLI experimental: adaptador mínimo de las interfaces anteriores; pruebas posteriores de invocación y errores, sin definir aún la CLI de intercambio completa.

Probar exclusivamente el comportamiento observable mediante las interfaces públicas, no funciones privadas ni estructuras internas. Confirmación recibida antes de escribir pruebas. Nombres y tipos precisos se concretan al implementar, dentro de Q42 y los contratos aprobados.

## Primer ciclo (RED preparado; no ejecutado)

Caso de ACCEPTANCE/METRICS: entrada manual `banana`, Preserve, unigramas solicitados. Esperado N=6, T1=6 y mapa completo {a:3,b:1,n:2}. Se ha escrito un único test de comportamiento en tests/unigramas.rs; el esqueleto de statistics::count falla intencionalmente mediante todo!. Antes de escribir la implementación mínima se debe observar el fallo previsto en Windows. La entrada del test son segmentos de EGC ya procesados; no prueba Corpus::process. Añadir después una prueba por ciclo: NFC equivalente, límites, n2/n3, d1–d3, Q11 y disponibilidad. Conservar expectativas independientes del algoritmo. No pasar a optimizaciones ni refactorizaciones sin aprobación Q42. Un fallo de una funcionalidad ya implementada exige propuesta de corrección y aprobación previa; el rojo intencional de una función nueva es parte de su primera implementación autorizada, no permiso general de corregir defectos.

## Evidencia y restricciones

Repositorio inicial Rust privado, sin publicación. Toolchain candidata 1.100.1 x86_64-pc-windows-msvc, unicode-normalization 0.1.26 y unicode-segmentation 1.14.0, previamente comprobadas en el host del usuario. Deben verificarse sus versiones Unicode y fijar el Cargo.lock real de ZKA; no reutilizar el lock de un proyecto diferente como si fuera propio. El entorno actual no ofrece rustc/cargo; pruebas Rust pendientes de ejecutar en el equipo Windows. Existe un esqueleto de la interfaz de conteo y un test RED preparado; no hay aún implementación funcional ni resultados observados de TDD en esta entrega. Las pruebas externas de Oxeylyzer no son pruebas del producto. Q42 vigente; no se confirman TP.
