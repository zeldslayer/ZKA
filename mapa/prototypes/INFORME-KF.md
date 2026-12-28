# Calibración exploratoria K/F — revisión 10

Estado: prototipo desechable para discusión; no software de producción ni confirmación de TP-001/012/021. Base normativa: ACUERDOS D-104/D-105/D-096, ARCHITECTURE §Datos particionados, METRICS §7, ACCEPTANCE T-104.1–7, ADR 0026 y registro TP. La prueba mantiene K inmutable por corpus, f=k mod F y no crea adyacencias entre documentos. Las pruebas V2 de bootstrap no se ejecutan aquí.

## Método

`python prototypes/calibrar_particiones.py /ruta/diseno-teclado-v1.2.zip` (requiere Python y regex; reutiliza `persistencia.py`). Semilla 20261204. Siete corpus sintéticos independientes y un corpus de 38 archivos Markdown del ZIP normativo original (literalidad Q10; no representativo del idioma y con dependencia temática). Cada archivo se trata como un segmento; NFC por segmento, CR/LF→LF, huella KLS-FP/1 antes de transformaciones opcionales. No se aplican filtros opcionales. Los corpus sintéticos no se mezclan: 1 documento, 5 copias idénticas, 5 distintos, 1000 distintos de 100 grafemas, 100 distintos con uno que aporta el 70%, un documento y dos vacíos, y solo dos vacíos. Se calculan seis familias mediante el contador previo. K=32/64/128/256; F=1,2,4,5,8,10,16,K. No se optimiza ningún layout.

Se mide en Linux/Python/SQLite una sola pasada por configuración: agrupación, escritura, lectura, exportación JSON e importación (ms con tracemalloc activo); tamaño archivo SQLite y exportación sin compresión; picos incrementales de asignaciones Python por fase, no RSS total ni memoria de SQLite/Rust. El SQLite experimental reutiliza diccionario de etiquetas ficticias de persistencia.py; comprueba roundtrip de identificadores/contadores/manifiesto, NO etiquetas reales en SQLite. El JSON experimental usa vocabulario real, cadenas decimales para conteos y denominadores, enumera K índices incluidos vacíos, mantiene F=10 y recuentos únicos por partición, no huellas individuales. No representa el contrato final de intercambio. No se midió tiempo de extracción, segmentación o cálculo previo de conteos. Resultados de disco sin WAL, caché ni contribuciones individuales persistidas; escrituras transaccionales del prototipo previo. Para escenarios grandes, la memoria de entrada y resultados preexistentes no se incluye en el pico incremental. No se usó subagente ni repositorio Git: tracker Markdown local y artefactos ZIP.

## Resultados

| Corpus | Documentos / únicos | Grafemas | M con K=32/64/128/256 | K_balance con K=256 |
|---|---:|---:|---|---:|
| uno | 1 / 1 | 200 | 1 / 1 / 1 / 1 | 1.00 |
| cinco_identicos | 5 / 1 | 1000 | 1 / 1 / 1 / 1 | 1.00 |
| cinco_distintos | 5 / 5 | 1000 | 5 / 5 / 5 / 5 | 5.00 |
| mil_distintos | 1000 / 1000 | 100000 | 32 / 64 / 128 / 250 | 203.42 |
| concentrado_70 | 100 / 100 | 33000 | 31 / 53 / 78 / 92 | 2.04 |
| vacios | 3 / 2 | 200 | 1 / 1 / 1 / 1 | 1.00 |
| solo_vacios | 2 / 1 | 0 | 0 / 0 / 0 / 0 | indefinido |
| documentacion_v1.2 | 38 / 38 | 134577 | 22 / 27 / 30 / 34 | 9.16 |

| Corpus | K | SQLite MiB | JSON MiB | Pico incremental Python máximo por fase MiB | Agrupación ms | Escritura ms | Lectura ms | Exportación ms | Importación ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| mil_distintos | 32 | 4.656 | 4.016 | 57.15 | 157.86 | 295.21 | 252.49 | 2501.14 | 652.51 |
| mil_distintos | 64 | 5.516 | 4.548 | 66.64 | 124.23 | 284.03 | 134.37 | 2762.52 | 723.92 |
| mil_distintos | 128 | 6.570 | 4.893 | 71.90 | 109.58 | 299.18 | 150.28 | 2801.26 | 794.03 |
| mil_distintos | 256 | 7.949 | 5.135 | 75.73 | 123.44 | 318.05 | 206.34 | 3057.28 | 822.53 |
| concentrado_70 | 32 | 1.301 | 0.948 | 14.20 | 8.73 | 83.89 | 28.34 | 602.52 | 152.06 |
| concentrado_70 | 64 | 1.754 | 0.974 | 15.08 | 7.11 | 82.72 | 30.82 | 550.24 | 176.22 |
| concentrado_70 | 128 | 2.328 | 1.003 | 15.02 | 4.68 | 88.95 | 35.32 | 643.05 | 171.29 |
| concentrado_70 | 256 | 2.637 | 1.032 | 15.41 | 3.45 | 88.34 | 34.09 | 627.55 | 176.42 |
| documentacion_v1.2 | 32 | 1.348 | 1.052 | 15.44 | 5.14 | 78.8 | 29.0 | 562.91 | 188.61 |
| documentacion_v1.2 | 64 | 1.441 | 1.098 | 16.14 | 5.11 | 87.9 | 34.06 | 748.29 | 201.77 |
| documentacion_v1.2 | 128 | 1.500 | 1.133 | 16.59 | 4.34 | 87.64 | 34.18 | 690.85 | 202.29 |
| documentacion_v1.2 | 256 | 1.586 | 1.195 | 17.35 | 2.39 | 85.34 | 33.95 | 705.0 | 204.84 |

| Corpus (K=256) | F | Pliegues positivos | Mayor cuota % | Balance descriptivo de pliegues |
|---|---:|---:|---:|---:|
| cinco_distintos | 8 | 4 | 40.00 | 3.57 |
| cinco_distintos | 10 | 5 | 20.00 | 5.00 |
| cinco_distintos | 16 | 5 | 20.00 | 5.00 |
| mil_distintos | 8 | 8 | 14.60 | 7.93 |
| mil_distintos | 10 | 10 | 11.00 | 9.96 |
| mil_distintos | 16 | 16 | 8.70 | 15.62 |
| concentrado_70 | 8 | 8 | 73.33 | 1.82 |
| concentrado_70 | 10 | 10 | 73.64 | 1.82 |
| concentrado_70 | 16 | 16 | 70.91 | 1.96 |
| documentacion_v1.2 | 8 | 8 | 37.02 | 4.34 |
| documentacion_v1.2 | 10 | 9 | 31.40 | 4.77 |
| documentacion_v1.2 | 16 | 16 | 33.67 | 5.98 |

## Comprobaciones y límites

32 configuraciones: agregado idéntico a suma de particiones y a inversión del orden de los documentos (mismo diccionario previamente construido); 32 roundtrips SQLite y 32 JSON; 256 fusiones con suma de las seis familias exacta, 64 rechazos de F=0 y F=K+1. M cuenta solo particiones con grafemas positivos; las vacías con documentos se distinguen de las que no los contienen. No demuestra estabilidad de la serialización del diccionario frente a distinto orden de importación; sí asignación de huellas/particiones estable. Elegibilidad por tamaño únicamente: >=2 pliegues positivos y entrenamiento/validación con texto positivo; elegibilidad métrica, cobertura y requisitos de V3 quedan pendientes. No se ejecutó remuestreo ni se estimó independencia. Las pruebas T-104.1–5 están aproximadas por el prototipo, no superadas en el producto.

K=256 preserva más granularidad con coste variable: en 1000 documentos, M=250, K_balance≈203.42, SQLite 7.95 MiB frente a 4.66 MiB en K=32 (+70.7% aprox.); en documentación v1.2, M=34, balance≈9.16 y SQLite 1.59 MiB frente a 1.35 MiB (+17.7% aprox.). En el corpus concentrado, M=92 pero balance≈2.04. Un documento o copias exactas siguen M=1; solo vacíos M=0 y balance indefinido. No se concluye independencia ni representatividad. F=10 no divide ninguno de los cuatro K; a K=256 hay seis pliegues con capacidad 26 y cuatro con 25. F=8/16 dividen K pero en documentación real F=8/16 muestran mayor cuota máxima que F=10 a K=256; no son universalmente superiores. Para F que divide K, (hash mod K) mod F equivale a hash mod F, por lo que cambiar K no altera asignación de pliegue en esos casos, sin necesidad de asumir independencia.

## Propuestas para discusión humana

**Q22 — Defaults candidatos:** mantener K=256 y F=10 como valores iniciales configurables (F en 1..K); K solo al crear un corpus y F modificable sin reprocesar el texto. Mostrar F=8/16 como alternativas cuando proceda sin proclamarlas superiores. No confirmar TP-001/012 hasta mediciones de Rust y Windows, corpus reales diversos y grandes, memoria RSS, tiempo completo, exportación final y evaluación de elegibilidad. Mantener el registro TP vigente intacto.

**Q23 — Diagnóstico sin ajustes silenciosos:** mostrar M, K_balance (indefinido si no hay grafemas), documentos y únicos cuando disponibles, tamaño de particiones y pliegues, pliegues positivos y desigualdad modular. No cambiar K o F automáticamente ni buscar repartos favorables después de optimizar. F=1 válido como configuración, no habilita validación cruzada. Si faltan dos pliegues elegibles, impedir la validación cruzada, no el análisis del corpus. Si M<2, incertidumbre por bootstrap no disponible; 2–5 exploratorio conforme T-104.6, umbrales restantes según TP-021 en V2. Reportar concentración y no equiparar M/balance con independencia. No introducir validación cruzada como sustituto de evaluación independiente cuando se afirma generalización.

Las dos propuestas son pendientes; el ticket no se cierra hasta aprobación del usuario. Prototipo no autoriza implementación.
