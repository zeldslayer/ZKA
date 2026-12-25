# Registro de decisiones técnicas — v1.2 (D-106)

Este registro es la fuente única del estado de elecciones técnicas revisables. Los acuerdos aprobados prevalecen; no se reabren por incluir parámetros configurables en este registro. Una entrada Provisional no equivale a requisito obligatorio. Confirmada significa criterio satisfecho y decisión registrada; Descartada exige razón y alternativa cuando corresponda. Cambiar un acuerdo aprobado requiere acuerdo nuevo; conservar historial de cambios del estado TP. Ninguna elección de esta tabla ha sido confirmada por benchmarks en esta fase.

## Lenguaje normativo

En texto normativo nuevo o modificado, DEBE = obligatorio para aceptación; NO DEBE = prohibido; DEBERÍA = recomendado, desviación justificada por escrito; NO DEBERÍA = desaconsejado, excepción justificada; PUEDE = opcional. Convención basada en RFC 2119 y RFC 8174, aplicada a términos en mayúsculas. El texto histórico se interpreta por acuerdos vigentes, no se convierte automáticamente en obligación por estar en imperativo. Las pruebas y requisitos citan acuerdos; los parámetros revisables citan TP. Un default configurable puede ser aprobado como política y seguir sujeto a calibración explícita sin volver provisional el requisito subyacente.

## Inventario

| ID | Elección | Estado | Resolución | Criterio | Origen |
|---|---|---|---|---|---|
| TP-001 | K=256 por defecto, comparar 32/64/128/256 | Provisional | V1 | Medir disco, RAM, tiempo, ocupación y concentración; justificar default | D-104/ARCHITECTURE |
| TP-002 | SHA-256 de serialización base canónica, primeros 8 bytes u64 big-endian módulo K, esquema versionado | Provisional | V1 | Contrato interoperable, casos de normalización, segmentación y colisión | D-095/D-105 |
| TP-003 | Contadores de 64 bits con desbordamiento comprobado | Provisional | V1 | Pruebas límites, precisión y coste | ARCHITECTURE |
| TP-004 | Rayon para paralelismo | Provisional | V3 | Comparar rendimiento y reproducibilidad | ARCHITECTURE |
| TP-005 | Réplica bootstrap indefinida implica intervalo no disponible | Provisional | V2 | Validar denominadores nulos y efecto de política conservadora | D-096/METRICS |
| TP-006 | Reparto de crédito de empate y tolerancia de empate | Provisional | V3 | Pruebas empates y τ-b, reproducibilidad | D-102/METRICS |
| TP-007 | Concordancia: rtol inicial 1e-9 y atol por unidad/precisión | Provisional | V1/V2 | Calibrar con precisión de fixture, casos cero y cercanos a cero | D-100/docs/concordancia |
| TP-008 | Tauri+React+TypeScript vs una GUI Rust | Provisional | V2 | Dos prototipos comparables; ADR 0025; portabilidad offline obligatoria | D-101 |
| TP-009 | Bootstrap R=1000, percentiles 2,5/97,5; convención de cuantiles | Provisional | V2 | Validar estabilidad y método; nivel de informe 95 % se conserva | D-096 |
| TP-010 | 200 perturbaciones aleatorias ±20 % por defecto y factores individuales 0,8/1,2 | Provisional | V3 | Validar utilidad, coste y reproducibilidad; configurables | D-102 |
| TP-011 | Márgenes prácticos por métrica, sin default hasta calibración | Provisional | V2/V3 | Unidades y justificación previa; no afirmar equivalencia fisiológica | D-107 |
| TP-012 | F=10 por defecto, entero entre 1 y K | Provisional | V1 | Evaluar ocupación y tamaños de entrenamiento/validación; permitir configuración | D-104 |
| TP-013 | Nombre de trabajo Keyboard Layout Studio | Provisional | Antes de publicar | Elección de nombre y licencia explícita | SPEC/PENDIENTES |
| TP-014 | Benchmark de paralelismo con 1,12,24 hilos | Provisional | V3 | Medir rendimiento y memoria en equipo de referencia | ARCHITECTURE |
| TP-015 | SVG interactivo si compatible con GUI elegida | Provisional | V2 | Prototipo de geometrías y editor | ARCHITECTURE/D-056 |
| TP-016 | Agregado como caché derivada y representación dispersa/densa | Provisional | V1 | Medir almacenamiento/tiempo, igualdad entera y coherencia | ARCHITECTURE/D-065/D-104 |
| TP-017 | Pesos, escalas, carga objetivo y perfiles ergonómicos iniciales | Provisional | V2/V3 | Calibración, comparación y sensibilidad | D-081/METRICS |
| TP-018 | Resolución de modificador si ambas manos válidas | Provisional | V2 | Política reproducible, conflictos y restauración | D-094 |
| TP-019 | Atribución de modificadores mantenidos a ámbitos | Provisional | V4 | No duplicar activaciones; casos límite | D-098 |
| TP-020 | Distancia de asignaciones duplicadas | Provisional | V3 | Definir conjuntos de rutas y pruebas de diversidad | D-091 |
| TP-021 | Umbral de etiqueta exploratorio y concentración; hasta 10 como referencia inicial, 2–5 exploratorio | Provisional | V2 | Estudiar estabilidad, tamaños y dependencia; M<2 no disponible | D-096/D-104 |
| TP-022 | Corpus, commit, perfil y fixtures externos; equivalencias community.* | Provisional | V1/V2 | Licencia, versiones y comparación documentada | D-099/D-100 |
| TP-023 | Convención de signos, pares y umbrales de LSB/scissors; tratamiento SKB | Provisional | V2 | Casos de referencia y perfiles explícitos | D-077/D-078 |
| TP-024 | Parámetros SA/HC, presupuesto y tolerancia incremental | Provisional | V3 | Problemas exhaustivos pequeños y benchmarks | D-035/D-040/D-041 |
| TP-025 | Umbral de advertencia de representatividad | Provisional | V1 | Advertencia transparente, no bloquear corpus válido | D-084 |
| TP-026 | Esquemas de intercambio y precisión de tasas, codificaciones y límites de recursos | Provisional | V1 | Pruebas ida/vuelta, Unicode, archivos grandes, errores claros | D-052/D-066/D-085 |
| TP-027 | Dependencias, versiones y empaquetado runtime | Provisional | Antes de entrega correspondiente | Prueba Windows 10 limpio offline y licencias | D-070/D-072/D-101 |
| TP-028 | Parámetros de referencia de rendimiento y hardware mínimo | Provisional | Cada versión | Mediciones, no promesas arbitrarias | D-068 |
| TP-029 | libdof como formato adicional opcional | Provisional | V2 | Verificar utilidad, licencia y pérdidas | D-100 |
| TP-030 | Política de estados simultáneos, hold, restauración y selección de rutas | Provisional | V4 | Pruebas de elegibilidad y conflictos sin tiempos inventados | D-088 |
| TP-031 | Política de exploración temporal inviable y recuperación | Provisional | V3 | Factibilidad final y casos con regiones desconectadas | D-102 |
