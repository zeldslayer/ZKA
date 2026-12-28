# Investigación: contrato de conteos, ventanas y disponibilidad

Fecha: 2026-12-04. Ticket: [Contrato de conteos, ventanas y disponibilidad](../tickets/03.md). Selección candidata bajo Q3; no es código de producción ni confirmación de TP-003/026.

## Fuentes primarias

- Paquete normativo `diseno-teclado-v1.2.zip`: SPEC F03–F05, F18; METRICS §1–2; ACCEPTANCE V1 y T-095.1; ARCHITECTURE § de almacenamiento/procesamiento; ACUERDOS D-020/021/064–067/069/073/079/083–085/095/104; GLOSSARY (grafema, skipgram textual, límite, estadística no disponible); DECISIONES-TECNICAS TP-003/026. Q7, Q8 y Q10–12 en el registro Wayfinder.
- Rust, [`u64`](https://doc.rust-lang.org/std/primitive.u64.html): MAX, checked_add, checked_sub y operaciones comprobadas.
- SQLite, [Datatypes](https://sqlite.org/datatype3.html): INTEGER con signo de 64 bits; afinidad numérica puede convertir a REAL.
- [RFC 8259 §6](https://www.rfc-editor.org/rfc/rfc8259.html#section-6): interoperabilidad exacta de enteros JSON con consumidores binary64 hasta 2^53−1.

## Contrato derivado de acuerdos vigentes

Entrada: secuencias de grafemas extendidos ya procesados según extracción, NFC y Q11. Los límites de documento/segmento/Boundary reinician el contexto; cortes técnicos de lectura no lo reinician. Preserve conserva; Remove concatena y se renormaliza/resegmenta por Q11; Boundary excluye sin crear adyacencia. No repetir filtros en este módulo.

Familia identificada por tipo y orden n≥1 o distancia d≥1 (número de grafemas intermedios); ordinarias n=1,2,3 y d=1,2,3 configurable; órdenes superiores experimentales. Claves ordenadas de IDs reversibles de grafemas (D-064); los skipgrams solo conservan extremos, no elementos intermedios. El mismo par en n2 y s1 son familias distintas. No derivar órdenes superiores ni skipgrams ausentes de marginales. Reconciliar diccionarios al agregar.

Por segmento de L grafemas: N=L; T_n=max(0,L−n+1); T_d=max(0,L−d−1). Ventanas solapadas. Sumar N, T y C entre segmentos/documentos/particiones con aritmética comprobada. Suma de C por familia calculada = T. C≥0, C≤T≤N (familias ordinarias y superiores definidas aquí). En n1, T=N. No crear ventanas al agregar. Recuento de grafemas únicos es cardinalidad de claves unigrama positivas, no suma de cardinalidades de particiones.

### Disponibilidad independiente de la representación dispersa

| Familia | N | T | C para patrón consultado | C/N | 100C/T |
|---|---:|---:|---:|---|---|
| Calculada, presente | >0 | >0 | >0 | valor | valor |
| Calculada, ausente | >0 | >0 | 0 | 0 | 0 |
| Calculada, sin ventanas | >0 | 0 | 0 | 0 | indefinido |
| Calculada, corpus vacío | 0 | 0 | 0 | indefinido | indefinido |
| No calculada | cualquiera conocido | desconocido | desconocido | no disponible | no disponible |

En familia desconocida no sustituir C por cero aunque T pueda deducirse en un caso particular; un denominador derivable por separado no demuestra disponibilidad de conteos. La ausencia de clave en un mapa disperso solo significa cero si hay garantía de familia completa. Familia calculada vacía y familia ausente deben sobrevivir ida/vuelta. Estado candidato interno por familia: Calculada(T, mapa completo) / NoCalculada; consulta de tasas devuelve valor exacto o razón tipada (familia no calculada, denominador cero). Errores de cálculo, cancelación o importación incompleta no se presentan como familia calculada. Contratos de perfiles, trabajo parcial y UX se resuelven en tickets pertinentes.

## Elecciones técnicas candidatas

- `u64` para N, C y T, rango 0..2^64−1, `checked_add`/`checked_sub` y conversión comprobada para tamaños/IDs. No wrapping ni saturación para conteos. Para T_n/T_d calcular solo tras comprobar alcance o usar resta saturada exclusivamente para la fórmula max(0,...); validar d+2 y n antes de dimensionar historial, rechazar parámetros fuera de límites de recursos explícitos. El límite configurable de recursos sigue TP-026.
- Al desbordar, error tipado y ninguna publicación de perfil como completo; no exige aquí diseño transaccional definitivo. Las operaciones agregadas deben ser exactas, incluida reconciliación de claves y suma de parciales. No inferir que un total seguro implica seguridad de cualquier operación intermedia.
- Razones derivadas a partir de enteros exactos; conservar C,T,N, no porcentaje redondeado. Para presentación de perfil original es posible calcular cociente y resto de numerador escalado en u128 (100*C*10^8 cabe para todo u64), y redondear una vez. Convención de desempate, notación y ordenamiento visible pendientes de intercambio/CLI; no convertir primero a f64 si se requiere exactitud a ocho decimales para valores extremos. Comparar dos razones no negativas mediante productos cruzados u128 para C/T; tratar indefinidos aparte. La aritmética de mezclas ponderadas no se resuelve aquí.
- Referencia sencilla: enumerar ventanas por segmento. Candidato incremental: historial de hasta max(n−1,d+1) grafemas anteriores, emitir cada ventana al recibir su extremo final, reiniciar únicamente en límites semánticos. El experimento utiliza una cola que contiene también el grafema actual (capacidad max(n,d+2)). Memoria del historial no es memoria total del perfil ni del procesamiento Unicode. No afirmar rendimiento.
- En SQLite no almacenar u64 fuera del rango i64 como INTEGER/REAL; comparar BLOB de 8 bytes BE, texto decimal canónico u otra representación exacta en persistencia. JSON: candidato cadena decimal para enteros exactos uniformemente; validar en intercambio. Evitar coerciones y redondeo de importadores, preservar estados, no decidir esquema todavía.

## Experimento y límites

Ejecutar `python comprobar_conteos.py` (stdlib, sin red). [Script](comprobar_conteos.py), [vectores](vectores_conteos.json), [salida](resultado_conteos.txt). Contrasta banana con valores manuales de METRICS; otros casos con expectativas parciales explícitas, igualdad de referencia y rolling e invariantes. 10 fixtures, 10923 configuraciones exhaustivas de secuencias binarias 0–7 y cortes, 21846 comparaciones (cortes técnicos vs semánticos); 5 estados de disponibilidad; 4 errores aritméticos y 2 operaciones límite correctas. Python Fraction muestra que 1/MAX es positivo y float(MAX)==float(MAX−1). Vectores JSON del experimento no definen formato de intercambio. No se prueba Unicode ni filtros (entradas ya segmentadas), Rust, índices desbordados de verdad, transacciones, persistencia, integración, concurrencia ni coste; las operaciones de Python simulan restricciones u64, no son operaciones Rust. Investigación directa, sin subagente ni rama remota. No hay nuevas aprobaciones humanas. TP-003 sigue provisional hasta pruebas Rust de límites/precisión/coste; TP-026 sigue provisional. Ticket de investigación cerrado, no requisito de producto validado.
