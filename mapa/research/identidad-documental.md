# Investigación — Identidad documental y huella base

Fecha: 2026-12-04. Ticket [Identidad documental y huella base](../tickets/02.md). Fuentes locales: ACUERDOS D-095/D-104/D-105, ARCHITECTURE §Datos particionados y rutas, SPEC F06, ACCEPTANCE T-095.2–3/T-105.1–5, GLOSSARY, ADR 0026, TP-002 y Q10–Q12. No se modifica v1.2.

## Contrato candidato KLS-FP/1

La entrada a la serialización es una secuencia ordenada de segmentos de extractor ya decodificados y con normalización base (retirar un único BOM inicial de codificación cuando corresponda, CRLF/CR→LF y NFC por segmento). No se retira BOM nuevamente en cada segmento. No unir segmentos para normalizar, ni convertir divisiones de E/S en límites. Registrar decisión explícita de aceptar codificación inválida antes de formar identidad. El mismo contenido aceptado y segmentado tiene igual identidad aunque provenga de otra codificación, nombre, ruta o extractor. La procedencia y versiones se registran separadamente. Aplicar Preserve/Remove/Boundary solo después de la identidad.

Especificación binaria candidata (sin padding, terminador ni delimitador adicional):

| Campo | Bytes |
|---|---|
| Magic | 6 bytes ASCII `KLS-FP`, hex `4b4c532d4650` |
| Versión | 2 bytes u16 BE, `0001` |
| Número de segmentos N | 8 bytes u64 BE |
| Para cada segmento, en orden: longitud L | 8 bytes u64 BE, número de bytes UTF-8, no grafemas ni caracteres |
| Contenido | Exactamente L bytes UTF-8 de normalización base |

N y L admiten cero en el framing; distinguir cero segmentos, uno vacío y varios vacíos; esto no decide qué entradas vacías son admisibles como corpus (ticket de corpus). Mantener exactamente la secuencia entregada por el extractor según su contrato. No descartar segmentos vacíos silenciosamente. Ejemplo `["é"]`: `4b4c532d4650000100000000000000010000000000000002c3a9`. La decodificación del framing es inequívoca: leer número de segmentos, después longitud y exactamente esa cantidad de bytes, y exigir fin exacto; el contenido no puede confundirse con una longitud. Rechazar versión desconocida, truncamiento, datos extra, UTF-8 inválido, desbordamientos y recursos excedidos con diagnóstico; no reservar memoria usando longitudes no comprobadas. El framing no es un formato de exportación de originales.

SHA-256 sobre todos esos bytes, 32 bytes de resultado (hex minúscula de 64 caracteres para fixtures/diagnóstico explícito). `x = u64::from_be_bytes(digest[0..8])`, `k = x % K`, índice desde cero. K entero positivo representable, con límites de recursos más estrictos por decidir en TP-001/026; K=1 es válido para asignación, no suficiente para validación cruzada. No incluir K, F, ruta, codificación, extractor, timestamp, perfil, filtros, semilla ni conteos en los bytes de huella. Metadatos de compatibilidad: ID de esquema KLS-FP/1, algoritmo SHA-256, versión de normalización Unicode/contrato base, extractor y versión, K y regla de partición. La versión Unicode candidata sigue sin confirmarse. Cambiar semántica de normalización o framing exige nueva versión si puede cambiar bytes; no reinterpretar perfiles históricos; no inferir compatibilidad a partir de K. Comparar huellas con esquema/base compatible. Mantener K inmutable; cambiarlo puede exigir reimportación para redistribuir estadísticas, aun cuando se disponga de hashes. No prometer división de particiones existentes.

La reducción modular es reproducible; si los prefijos fueran uniformes, cada residuo tiene floor(2^64/K) o ceil(2^64/K) preimágenes, y para K potencia de dos la distribución teórica es exacta. Esto no garantiza ocupación equilibrada, independencia ni representatividad del corpus. No se necesita rechazo aleatorio ni salt para el objetivo aprobado. Conservar hash íntegro para igualdad operativa, nunca utilizar prefijo o índice como identificador. Igual SHA-256 no prueba identidad matemática absoluta; coincidencia es indicador de posible duplicado, conservar ocurrencias. Duplicados exactos mismo K/esquema/normalización/segmentación ⇒ mismo índice; distintos hashes pueden coincidir. Los originales pueden faltar y por ello no siempre se puede comprobar igualdad de texto. No deduplicar automáticamente.

## Alternativas y coste

- Concatenar segmentos o insertar separador textual ordinario: rechazado por ambigüedad o escape adicional (p.ej. `[ab,c]` y `[a,bc]`).
- JSON canónico: posible con contrato formal de canonización y escapes, pero complejidad innecesaria. Framing binario prefijado por longitud: sencillo, explícito y verificable.
- Delimitador imposible en UTF-8 válido: viable para streaming; preferir prefijos por claridad e interoperabilidad. No se ha probado coste de disco.
- Longitudes y número de segmentos deben conocerse antes de hashear su contenido. El extractor puede producir metadatos y spool local indexable de bytes normalizados, o dos pasadas sobre entrada estable (verificar estabilidad); no incluir encabezados estimados ni rellenar hash retrospectivamente. Actualizar SHA-256 incrementalmente con bytes exactos, sin cargar documento completo. La normalización incremental previa no está resuelta; limpieza temporal según investigación Unicode. Evaluar límites/disco/tiempo con persistencia y TP-028. No confundir hash incremental de bytes ya normalizados con normalización incremental.

## Privacidad y contratos posteriores

Los hashes sin sal posibilitan contrastar textos candidatos; no garantizan anonimato. Los índices y estadísticas también pueden ser sensibles. No exportar hashes individuales por defecto (D-105); exportación explícita solo autorizada. Conservar metadatos y conteos agregados. El contrato de persistencia debe determinar retención interna de huellas/ocurrencias y capacidad de incrementar o combinar perfiles importados sin hashes. No sumar únicos de corpus distintos sin demostrar disjunción; si no puede calcularse, no inventar el total ni igualarlo al número de documentos. Elección observable pendiente del ticket de corpus/composición/intercambio; no se decide aquí. Los metadatos agregados originales de cada corpus deben conservarse. Fugas por duplicados parciales y entre corpus independientes siguen posibles.

## Experimento reproducible

Ejecutar `python comprobar_huella.py` desde este directorio, con Python 3 y OpenSSL. [Script](comprobar_huella.py), [vectores JSON](vectores_huella.json), [salida](resultado_huella.txt). Python Unicode 15.1.0, no Unicode 17. 23 vectores (incluyen equivalencias NFC y LF, segmentos vacíos, orden, BOM interior, NUL, ZWJ); 585 secuencias de 0–3 segmentos sobre alfabeto sintético de 8 elementos, framing distinto y decodificación inversa; 29 truncamientos con cabecera válida o bytes extra rechazados. Hashlib completo, incremental en trozos de 3 bytes y OpenSSL coinciden. Verificaciones adicionales: codificaciones decodificadas equivalentes, K inválido y colisión de partición real doc-33/doc-34 en K=256, k=64. El ejemplo de filtro mantiene fija la entrada base; no ejecuta un motor real de transformaciones. OpenSSL y hashlib pueden compartir implementación criptográfica; es comprobación de interfaces, no certificación independiente del algoritmo. El framing general es inequívoco por construcción, no porque se hayan probado 585 casos. Los fixtures no certifican resistencia a colisiones SHA-256.

Pendiente: reproducir vectores en Rust, probar contra normalización y extractor reales, conformidad Unicode fijada, equivalencia de lectura incremental incluyendo límites, límites y errores de framing con recursos acotados, integración de filtros T-105.1, exportación/reimportación T-095.3/T-105.5, diagnóstico de codificación inválida. La definición técnica candidata queda seleccionada para implementación futura bajo Q3; TP-002 sigue Provisional hasta acreditar sus criterios en V1. No se fija K/F, no se confirma TP-026 ni se autoriza implementación.

## Fuentes primarias externas consultadas

- NIST, [política de funciones hash](https://csrc.nist.gov/Projects/Hash-Functions/NIST-Policy-on-Hash-Functions): SHA-256 como mínimo recomendado para interoperabilidad.
- NIST, [SHA-256](https://csrc.nist.gov/glossary/term/sha_256): referencia a FIPS 180-4.
- Rust, [u64](https://doc.rust-lang.org/std/primitive.u64.html): to_be_bytes/from_be_bytes.
- Unicode Consortium, [UAX #15](https://www.unicode.org/reports/tr15/): normalización y concatenación. Versión candidata del ticket previo: Unicode 17, UAX15 rev. 57.

Investigación directa, sin subagente independiente ni rama remota: tracker Markdown local. No se escribió código del producto.
