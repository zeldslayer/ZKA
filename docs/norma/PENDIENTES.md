# Pendientes explícitos y límites del diseño

No son nuevas rondas obligatorias ni autorizaciones de implementación. Deben resolverse cuando la versión correspondiente lo necesite, documentando decisiones y solicitando aprobación si alteran los acuerdos.

| Pendiente | Momento de resolución | Criterio |
|---|---|---|
| TP-026: formatos exactos, codificaciones aceptadas, límites de recursos, esquemas y precisión numérica | V1 | Contratos versionados y pruebas de ida/vuelta, Unicode y archivos grandes |
| TP-025: umbral de advertencia de representatividad | V1 | Advertencia transparente, sin prohibir corpus pequeño no vacío |
| Elegibilidad de ámbitos y cobertura con perfiles agregados | V2 | No inventar ventanas; si información insuficiente, informar no disponible |
| TP-023: repeticiones de posición en modelo de retorno y definición exacta de LSB/scissor (signos, pares, umbrales, intensidad, pulgares) | V2 | Casos de referencia y reglas explícitas; calibración, no afirmaciones fisiológicas |
| TP-017: escalas, pesos, perfiles de coste inicial y penalización de desviación de carga | V2/V3 | Comparaciones y sensibilidad; no valores universalmente válidos |
| TP-024/TP-020: temperatura, enfriamiento, movimientos, diversidad con duplicados, tolerancias y presupuestos | V3 | Pruebas pequeñas, referencia completa y benchmarks reproducibles |
| TP-030: resolución de estados, rutas, simultaneidad y hold; precedencia de capas/modificadores | V4 | Casos límite, reglas deterministas, sin inventar tiempos ni orden |
| Utilidad de skipgrams largos, n-gramas >3 y detalle secuencial | V3–V5 | Ablación, generalización, coste computacional y, si existen, datos empíricos |
| TP-027: dependencias concretas, seguridad de Windows 10/runtime, distribución portable | Antes de primera entrega | Prueba en entorno limpio y revisión de licencias/compatibilidad; no se ha probado aún |
| TP-028: requisitos cuantitativos y hardware mínimo | Durante cada versión | Mediciones, no cifras arbitrarias; equipo de referencia no equivale a mínimo |
| Nombre final y licencia del producto | Antes de publicación | Elección explícita; nombre de trabajo TP-013 |

No se han ejecutado benchmarks, validaciones empíricas, pruebas de empaquetado ni pruebas de aplicación; todavía no existe código de implementación. Se han creado únicamente documentos de diseño. Las decisiones técnicas revisables están en DECISIONES-TECNICAS.md; los nombres de módulos y el orden de tareas son orientativos. No hay garantía de rendimiento, óptimo global, comodidad o compatibilidad de firmware.

## Pendientes de las enmiendas aprobadas

| Pendiente | Momento | Criterio |
|---|---|---|
| D-104/D-105: TP-001/TP-002/TP-012/TP-016: medir K=32,64,128,256, RAM, disco, tiempo y tamaños de partición/pliegue; contrato de huella base y caché | V1 | Elegir default con mediciones; comprobar límites, tamaños, duplicados y suma exacta |
| D-100/TP-022/TP-007: corpus público, licencia, commit, configuración y precisión del oráculo | V1/V2 | Fixtures offline y discrepancias trazables; no declarar concordancia aún |
| D-094/TP-018: resolver modificador cuando ambas manos válidas (izquierda, derecha o coste) y semántica de rutas | V2 | Política reproducible; verificar conflictos y restauración del estado |
| D-094: exactitud y utilidad de SFS superiores bajo rutas variables y filtros | V2/V3 | Comparar con expansión completa; aproximación experimental no normativa |
| D-096/D-104: TP-005/TP-009/TP-021, mínimos de particiones, concentración, cuantiles y réplicas sin denominador | V2 | Validar estabilidad y registrar limitaciones, sin afirmar equivalencia |
| D-097: concordancia con ambas políticas de pulgares | V2 | include aprobado como predeterminado; exclude para comparación específica, no reabrir sin evidencia |
| D-099: verificar community.* contra código/commit del oráculo; casos 1+2 y mano derecha | V2 | Registrar equivalencias y divergencias; no cambiar métricas canónicas |
| D-100/TP-029: evaluar libdof como intercambio adicional | V2 | Comprobar digitación, pérdidas, licencia y utilidad, sin dependencia obligatoria |
| D-101: seleccionar GUI mediante TP-008 y ADR 0025 | V2 | Pruebas comparables, portabilidad, mantenimiento, DPI, fluidez y tamaño |
| D-102/TP-031/TP-006/TP-010: estrategia de exploración inviable, política de empates, tolerancias y sensibilidad | V3 | Factibilidad final, tau-b, reproducibilidad y ensayos de referencia |
| D-098/TP-019: atribuir activaciones compartidas de modificadores mantenidos sin duplicarlas | V4 | Definir ámbitos y denominadores con casos de referencia |

Las decisiones de diseño de D-094–D-103 están aprobadas. Los puntos técnicos anteriores no son enmiendas pendientes de aprobación; si una validación requiere cambiar un acuerdo, se registra otra decisión. D-103 recuperó históricos D-020/D-022/D-043; no queda pendiente su restauración.

| Pendiente adicional | Momento | Criterio |
|---|---|---|
| D-107: TP-011, calibrar márgenes prácticos por métrica | V2/V3 | No establecer valores por defecto sin evidencia y unidades explícitas |
| D-107: escenarios de pulgar compartido válidos | V2 | Cobertura y métricas recalculadas; comprobar restricciones de digitación |

Las decisiones D-104–D-108 están aprobadas. Las elecciones técnicas provisionales se rigen por DECISIONES-TECNICAS.md.
