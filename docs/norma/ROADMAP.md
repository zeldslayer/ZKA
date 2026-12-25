# Hoja de ruta de desarrollo

Entregas acumulativas. No son estimaciones de tiempo ni compromisos de rendimiento. Preparar pruebas y contratos de cada módulo antes de implementar; preservar separación de conceptos desde V1 sin construir anticipadamente simulación avanzada.

| Versión | Entregable | Dependencias y orden sugerido |
|---|---|---|
| V1 | Analizador de corpus | Núcleo y CLI → Unicode y segmentos → conteos/skipgrams → mezcla → persistencia → particiones finas, normalización base, pliegues y medición TP-001/002/012 → concordancia de conteos → exportación CSV/TSV/JSON/HTML estático (CLI, sin GUI obligatoria) → paquete portable |
| V2 | Evaluador con rutas sin contexto | Geometrías y KLE → mapas de digitación → prototipos GUI y ADR 0025 → editor y explorador estadístico → rutas sin contexto Shift/AltGr/teclas muertas → fórmulas y concordancia → cobertura/ámbitos/pulgares → comparador e intervalos pareados por particiones, equivalencia práctica y escenarios de pulgar compartido (D-104/D-107) |
| V3 | Optimizador básico (MVP completo) | Factibilidad, grupos y umbrales → búsqueda exhaustiva pequeña de referencia → SA + HC → evaluación incremental → paralelismo y checkpoints → diversidad/reproducibilidad → validación independiente y, opcionalmente, validación cruzada por pliegues fusionados disjuntos con intervalos → sensibilidad y exportación |
| V4 | Escritura avanzada | Estados, Shift/AltGr/Caps Lock, capas y teclas muertas → rutas deterministas → evaluación secuencial → optimización de capas; Mod-Tap/Layer-Tap y one-shot según prioridad |
| V5 | Experimentación avanzada | Digitación adaptativa, combos/Tap Dance/macros, refinamiento por niveles, Pareto, ablaciones, datos empíricos importados |

DOCX, PDF textual y HTML tienen prioridad alta como ampliación del analizador; OCR, EPUB, CSV/JSON como fuentes posteriores. Los formatos de intercambio no dependen de que esos formatos sean admitidos como fuente textual. Todas las versiones son portables y offline. V3 satisface las tres funciones originales para el modelo básico; V2/V3 admiten modificadores sin contexto y composición fija; V4 amplía la fidelidad con estados persistentes, capas y rutas dependientes de contexto. No presentar V3 como evaluador exacto de cualquier teclado programable. V5 no bloquea éxito fundamental.

Primera unidad de trabajo futura: especificar contratos de corpus/estadísticas y casos de prueba V1, después iniciar implementación solo con aprobación del usuario. Mantener registro de nuevas decisiones; no reabrir acuerdos sin evidencia o cambio de requisitos.
