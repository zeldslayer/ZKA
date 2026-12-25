# Acuerdos de diseño — rondas 1 a 9

Actualización: ronda 10 añadida al final (v1.1).

Fecha: 2026-11-30. Sin implementación de código.

Regla D-103 (v1.1): registro append-only; conservar texto de acuerdos aprobados, agregar anotaciones y nuevos acuerdos. Excepción de reparación histórica: se restauran literalmente D-020, D-022 y D-043 desde los ZIP de rondas 3/6; no se cambia su efecto vigente. Las propuestas no aprobadas no sustituyen acuerdos.

- D-001: Geometría física y distribución lógica independientes; geometrías personalizables.
- D-002: Estadísticas textuales independientes de acciones de escritura.
- D-003: Evaluación multicriterio configurable.
- D-004: Optimización de asignaciones sobre una geometría fija.
- D-005: Propósito general, con experimentación rigurosa.
- D-006: Funcionamiento local sin dependencia de servicios externos.
- Categorías geométricas: row-staggered, ortholinear, column-staggered. KLE es referencia propuesta para geometrías; integración acordada en ronda 2.
- Métricas aportadas: SFB, SFS (dSFB como sinónimo no canónico), LSB, alt-fingering, alternation, roll inward/outward, redirect, hand balance, scissor. Definiciones conceptuales aceptadas en ronda 2; fórmulas fundamentales consolidadas en rondas 8 y 9; véase METRICS.md. Alternation significa cambio de mano; la definición aportada originalmente describe same hand. Corrección confirmada en ronda 2.

## Referencias de diseño

- https://www.keyboard-layout-editor.com/
- https://github.com/ijprest/kle-serial
- https://layouts.wiki/reference/metrics/same-finger/
- https://github.com/fxkuehl/kuehlmak
- https://docs.keeb.supply/basics/small-keyboards/layouts/

## Ronda 2 — acuerdos aprobados

- D-007: Biblioteca de geometrías, importación y exportación KLE en la medida en que su formato lo permita y editor propio. Modelo interno independiente de KLE.
- D-008: Mapas de digitación independientes y personalizables, diez dedos, posiciones de reposo y dedo predeterminado por posición. Referencia: digitación simétrica. La selección dinámica de dedos se admite según D-016.
- D-009: SFB excluye repeticiones de posición; SKB las representa por separado. SFS distingue repetición de posición y cambio de posición.
- D-010: Patrones de distintas longitudes con resultados separados; dirección de rolls por orden anatómico. Alternation significa cambio de mano.
- D-011: Reglas ergonómicas predeterminadas con costes de transición ajustables, conservando métricas independientes.
- D-012: Unicode, NFC por defecto, grafemas como unidades estadísticas; distinguir acentos, mayúsculas, minúsculas, signos. Permitir asignación directa de caracteres como é a una tecla.
- D-013: Perfiles configurables de procesamiento; conservar texto por defecto salvo normalización acordada.
  - Aclaración: «conservar texto» se refiere al contenido procesado (sin eliminar caracteres); la retención de texto la rige D-054.
- D-014: Extracción independiente del análisis. Inicial: texto manual, TXT, Markdown y código fuente; alta prioridad: DOCX, PDF textual y HTML; posterior: EPUB, CSV, JSON y OCR.
- D-015: No crear n-gramas que crucen límites entre documentos; agregar estadísticas individuales.

Referencia adicional: https://kennetchaz.github.io/symmetric-typing/index.html

## Ronda 3 — acuerdos aprobados

- D-016: Modelo compatible con digitación fija y adaptativa; implementar primero la fija. La adaptativa puede sobreestimar la comodidad.
- D-017: Acciones abstractas. Inicial: caracteres directos, modificadores (incluido AltGr), capas, teclas muertas; alta prioridad: Mod-Tap, Layer-Tap, One-Shot Modifiers/Layers; posterior: combos, Tap Dance, macros. Considerar Shift mantenido y Bloq Mayús como estado persistente. Las reglas exactas de resolución siguen pendientes.
  - Modificado por D-094: rutas sin contexto desde V2.
- D-018: Independencia de firmware y sistema operativo. Se generan distribuciones abstractas; adaptar, compilar e instalar en firmware o sistema operativo queda fuera del alcance. No se requieren integraciones específicas.
- D-019: Evaluación estadística y secuencial; retención local opcional de texto procesado. Declarar aproximaciones y métricas no calculables. Considerar Shift mantenido y Bloq Mayús para secuencias de mayúsculas.
  - Complementado por D-094 y D-096.
- D-020: N-gramas de orden 1 a 5 y skipgrams con 1 a 3 elementos intermedios por defecto; límites configurables. Diferenciar unidades textuales de pulsaciones. La utilidad y ponderación de distancias de skipgrams se evaluarán experimentalmente, sin asumir un máximo óptimo.
  - Sustituido parcialmente por D-065: solo cambia el máximo ordinario de n-gramas.
- D-021: Conteos absolutos exactos y denominadores propios; frecuencias relativas derivadas, visualización configurable de hasta ocho decimales.
- D-022: Corpus compuesto por tamaño o por pesos explícitos; conservar perfiles originales. Convención exacta de mezcla pendiente.
  - Modificado por D-067 y D-073.
- D-023: Cobertura por ocurrencias y grafemas únicos. Evaluación de distribuciones incompletas con advertencia; optimización exige cobertura del conjunto requerido por defecto, exclusión explícita permitida. No unir secuencias a través de caracteres inaccesibles.
- D-024: Restricciones obligatorias y preferencias penalizables, asignaciones bloqueadas, posiciones/capas permitidas, salidas requeridas, posiciones reservadas y relaciones entre posiciones.
  - Complementado por D-102.

## Ronda 4 — acuerdos aprobados

- D-025: Distinguir activación (Key Down), liberación (Key Up), mantenimiento (Hold), pulsación breve (Tap), combinaciones y estado de escritura. Contar activaciones físicas como pulsaciones; evaluar mantenimiento y combinaciones por separado, sin inferir tiempos reales del texto. Evaluar experimentalmente si el detalle adicional mejora las distribuciones antes de priorizarlo.
- D-026: Admitir rutas predeterminadas, de mínimas pulsaciones y de mínimo coste ergonómico; implementar primero rutas predeterminadas reproducibles. Identificar la política usada en cada evaluación.
- D-027: Coordenadas continuas, rotación, dimensiones relativas en u necesarias para representar geometrías, referencia local por mano y posible Z futura. Análisis inicial 2D; exclusivamente unidades de teclado, sin conversión a mm ni dimensiones físicas absolutas o características de switches.
- D-028: Separar distancia, carga, esfuerzo por dedo/posición, transición y mantenimiento. Coeficientes independientes para los diez dedos, incluyendo penalización configurable del meñique. Sin pretensión de validación fisiológica de coeficientes iniciales.
- D-029: Distancia estimada desde el reposo y variante con correcciones de transiciones del mismo dedo; primero SFB y posteriormente SFS. No presentarla como distancia medida.
- D-030: Identidad inequívoca por mano y dedo; rango anatómico local de 0 (meñique) a 4 (pulgar), no identificador global. Rolls estrictos por orden anatómico, patrones de pulgares separados, distintas longitudes y métricas solapables.
- D-031: LSB y scissor definidos mediante reglas geométricas configurables, referencia local de cada mano y pares de dedos, intensidad y matriz de transiciones editable. Umbrales concretos pendientes de calibración.
- D-032: Conteos y denominadores explícitos (eventos elegibles, pulsaciones, grafemas), KPG y costes preferentemente por grafema para comparar el mismo texto. Explorar denominadores y enfoques adicionales.
- D-033: Perfil objetivo de carga por dedo y por mano, asimetría y límites máximos opcionales.
- D-034: Función objetivo de costes normalizados ponderados, escalas fijas durante la búsqueda y métricas originales visibles; Pareto como extensión posterior.

## Ronda 5 — acuerdos aprobados

- D-035: Simulated Annealing con Hill Climbing de refinamiento como búsqueda inicial; búsqueda exhaustiva en problemas pequeños para verificación. Evaluador independiente de algoritmo; no prometer óptimo global para búsquedas heurísticas.
- D-036: Generar desde cero, optimizar distribución existente y optimizar subconjuntos seleccionados, con un motor común.
- D-037: Grupos de asignaciones y relaciones configurables. Mayúsculas/minúsculas vinculadas si son salidas de una misma asignación con modificador; independientes cuando tienen asignaciones propias, incluidas capas. Grafemas acentuados pueden ocupar posiciones independientes, compartir posición por capas o componerse; no imponer vínculo por relación lingüística. Orden de números, pares de paréntesis y conservación de Z/X/C/V opcionales.
- D-038: Optimización independiente o conjunta de capas; inicialmente fijar cantidad de capas y acciones/posiciones de activación; optimizar estas últimas como extensión avanzada.
- D-039: Admitir asignaciones duplicadas y posiciones vacías; inicialmente conservar duplicados definidos por el usuario, creación/eliminación automática posterior.
- D-040: Evaluación incremental cuando sea matemáticamente válida; precalcular costes e indexar patrones afectados. Evaluación completa de referencia para comprobar equivalencia.
- D-041: Búsquedas independientes paralelas en CPU, límites configurables, cancelación, pausa y reanudación con puntos de guardado. GPU no requerida; evaluar su utilidad posteriormente.
- D-042: Optimización escalonada por fidelidad, con diversidad de candidatos y refinamiento avanzado opcional; comprobar concordancia entre niveles y permitir omitir etapas.
- D-043: Conservar varias distribuciones de bajo coste y diversidad de asignaciones. Definición y umbral de distancia entre layouts pendientes.
  - Modificado por D-091.
- D-044: Registrar entradas, configuración, algoritmo, parámetros, semillas, presupuestos, versiones y resultados de cada ejecución; modo determinista para experimentos y modo de máximo rendimiento. Reproducibilidad exacta depende de condiciones controladas.
- D-045: Corpus de optimización y validación independientes opcionales, separación preferente por documentos completos y prevención de fugas; permitir evaluación cruzada.
  - Complementado por D-095 y D-096.
- D-046: Validación matemática, estadística y empírica diferenciadas; experimentos de ablación e importación opcional de datos empíricos, sin captura biométrica ni registro de escritura inicial. No inferir comodidad real, velocidad ni prevención de lesiones exclusivamente del coste calculado.
  - Complementado por D-100.

## Ronda 6 — acuerdos aprobados

- D-047: Aplicación de escritorio con interfaz gráfica y CLI complementaria; motor independiente de ambas interfaces.
  - Modificado por D-101: GUI desde V2.
- D-048: Windows 10 x64 como plataforma mínima inicial (D-068); mantener portabilidad para posibles versiones futuras, sin exigir soporte inicial de Linux o macOS.
- D-049: Interfaz modular con navegación directa entre espacios de trabajo.
- D-050: Biblioteca local de recursos reutilizables y proyectos que los referencian.
- D-051: Versiones inmutables de recursos usados en evaluaciones y optimizaciones guardadas; edición libre de borradores.
- D-052: Persistencia híbrida: SQLite para organización y metadatos, JSON versionado para intercambio, representaciones compactas para estadísticas grandes si se justifican por pruebas.
- D-053: Formatos abiertos y documentados: JSON propio, KLE con advertencia de pérdidas, CSV/TSV, SVG/PNG, HTML/PDF y paquete de proyecto portable según recurso. Sin formatos específicos de firmware.
- D-054: Por defecto conservar estadísticas y metadatos autorizados; texto procesado y documentos originales opcionales. Advertir limitaciones de evaluación y riesgo de divulgación por n-gramas.
- D-055: Explorador estadístico con filtros, búsqueda, exportación y precisión configurable; sin truncar patrones infrecuentes por defecto.
  - Modificado por D-101: GUI estadística desde V2.
- D-056: Editor visual de geometría y asignaciones, capas personalizadas, Shift y AltGr incluso en formatos clásicos como ISO español, edición y superposiciones. Distinguir modificadores de capas, admitir estados combinados.
- D-057: Comparación de múltiples distribuciones con métricas originales, desglose de patrones y advertencias si las condiciones no son equivalentes.
- D-058: Versiones acumulativas: V1 analizador, V2 evaluador básico, V3 optimizador, V4 escritura avanzada, V5 experimentación avanzada. Diseñar extensibilidad desde el inicio sin implementar todo simultáneamente.
  - Modificado por D-094 y D-101: alcance y secuencia de entregas.

## Ronda 7 — acuerdos aprobados

- D-059: Rust como lenguaje base del motor. Python no será dependencia obligatoria.
- D-060: Tauri, React y TypeScript para GUI; lógica matemática en Rust. Sin servidor externo.
  - Modificado por D-101: tecnología gráfica provisional; Rust sigue aprobado.
- D-061: Monolito modular; dominio independiente de GUI, CLI, persistencia e importación.
- D-062: Rust como fuente de verdad de reglas y validaciones del dominio; TypeScript para presentación y borradores visuales.
  - Modificado por D-101: TypeScript condicionado a elección de GUI; Rust fuente de verdad.
- D-063: Gestor de tareas de cálculo, progreso, límites de recursos, cancelación, pausa, recuperación y protección de versiones utilizadas.
- D-064: Identificadores numéricos internos y diccionario reversible de grafemas; reconciliación de identificadores entre corpus.
- D-065: Estructuras densas o dispersas según su utilidad; cálculo ordinario limitado a unigramas, bigramas y trigramas. Revisar experimentalmente utilidad de órdenes superiores; no presumir que son reconstruibles a partir de órdenes menores. Skipgrams de mayor separación se cuentan directamente sin exigir n-gramas completos. Sustituye el máximo ordinario de D-020.
- D-066: Procesamiento incremental de documentos, preservando contexto Unicode y estadístico entre bloques, nunca entre documentos; almacenamiento temporal en disco si es necesario.
- D-067: Suma de conteos para corpus homogéneos cuando se desee que cada ocurrencia tenga igual peso; mezcla ponderada explícita para corpus de distinta naturaleza o idioma, según la proporción de grafemas que cada uno representa. Sin secuencias artificiales entre documentos o corpus. Conservar conteos originales; los valores ponderados son derivados.
- D-068: Windows 10 x64 como plataforma mínima inicial. Equipo de pruebas del usuario: Ryzen 9 3900X (12 núcleos, 24 hilos), 64 GB RAM. No confundir equipo de benchmark con requisitos mínimos de hardware; medir rendimiento y memoria antes de fijar objetivos numéricos.
- D-069: TDD, pruebas unitarias, propiedades, integración, referencia y rendimiento. Formalizar cada métrica antes de implementarla.
  - Complementado por D-106 (lenguaje normativo y registro técnico).
- D-070: Distribución portable desde la primera versión, ejecución sin instalación obligatoria; sin cuentas, telemetría ni dependencia de servicios remotos. Actualizaciones manuales inicialmente. Empaquetado de WebView2 y prueba sin privilegios administrativos pendientes; tratar documentos importados como datos.
- D-071: Interfaz español/inglés, corpus Unicode sin restricción de idioma, identificadores de código en inglés, glosario bilingüe, especificación y documentación técnica preferentemente en español; errores traducibles.

## Ronda 8 — acuerdos aprobados

- D-072: Portabilidad completa de aplicación y datos; almacenamiento predeterminado junto al ejecutable y ubicación alternativa configurable. Comprobar ejecución sin instalaciones previas.
- D-073: Mezcla ponderada por grafema: R(g) = suma_i w_i C_i(g)/N_i, con pesos no negativos normalizados a suma 1. Conservar conteos originales, tasas por grafema y frecuencias relativas por orden/distancia. Para una familia de ventanas con T_i ocurrencias, F(g) = 100 R(g)/(suma_i w_i T_i/N_i), si el denominador es positivo. La suma directa equivale a pesos proporcionales a N_i. No unir documentos ni corpus. No redondear a la precisión de visualización. Políticas complementarias en D-084 y D-086.
- D-074: Evaluación completa como referencia; ámbitos Full, Text y Alphabetic, sin generar nuevas transiciones por filtrado; patrones con pulgares consultables por separado.
  - Complementado por D-108 (denominadores de carga).
  - Complementado por D-097 y D-098.
- D-075: SFB: mismo dedo, distinta posición consecutiva; SKB: misma posición consecutiva independientemente del dedo; SFS: mismo dedo con elementos intermedios, distinguiendo posiciones iguales y diferentes; ALT y Same Hand: cambio o repetición de mano. Conteos y ventanas elegibles explícitos; métricas solapables.
  - Complementado por D-094 y D-097.
- D-076: Clasificación de trigramas por secuencia de manos y rangos anatómicos; Weak Redirect sin índice ni pulgar; rolls de longitud superior a tres mediante evaluación secuencial opcional.
  - Complementado por D-099.
- D-077: Reach Distance como suma de distancias euclidianas desde reposo; Estimated Finger Travel con retorno al reposo y correcciones por transiciones consecutivas del mismo dedo, en unidades u. SFS y variantes direccionales se estudiarán posteriormente.
- D-078: LSB y Scissors como heurísticas de desplazamiento relativo respecto al reposo en coordenadas locales de cada mano, umbrales por pares de dedos y matriz editable; sin afirmar validación biomecánica.
- D-079: Skipgrams por distancia, inicialmente hasta tres elementos intermedios; costes configurables por distancia y experimentación para justificar ampliaciones. Conteos originales intactos.
  - Complementado por D-094: exactitud según información disponible.
- D-080: Organizar costes en familias y ponderaciones individuales; escalas fijas y advertencias sobre redundancias; no activar automáticamente todas las métricas.
- D-081: Perfiles ergonómicos predeterminados editables y documentados; calibración numérica durante validación, no valores fisiológicos establecidos.
- D-082: Assignment Distance y Frequency-weighted Distance como medidas de diferencia entre distribuciones, opcionalmente restricciones o costes; no equivalen a tiempo de aprendizaje.

## Ronda 9 — acuerdos aprobados

- D-083: Preserve conserva; Remove elimina y concatena; Boundary elimina e interrumpe continuidad. Por defecto conservar; usar límites si se excluye sin reconstruir texto. No cruzar documentos ni segmentos.
- D-084: Distinguir cero observado, estadística desconocida y denominador cero; impedir combinaciones incompatibles para métricas solicitadas. Corpus vacío no admite peso positivo; advertir sobre muestras pequeñas muy ponderadas.
- D-085: NFC, conservar mayúsculas, acentos, espacios, tabulaciones; normalizar CRLF y CR a LF, retirar BOM inicial; espacios no separables y ligaduras conservables o transformables; identificar invisibles y advertir codificación inválida sin sustitución silenciosa. Registrar transformaciones.
- D-086: Métricas no lineales sobre tasas físicas agregadas por defecto; mostrar resultados por corpus y permitir penalización individual ponderada.
- D-087: Mostrar cobertura; inaccesibles interrumpen continuidad; denominadores parciales explícitos; no comparar puntuaciones incompletas con completas directamente. Comparación sobre conjunto común explícito; optimizador exige cobertura requerida.
- D-088: Key Down cuenta activación, Key Up actualiza estado; Hold se mide inicialmente mediante acciones durante mantenimiento; Chord conserva simultaneidad sin orden inventado; impedir uso simultáneo incompatible del mismo dedo. Estado inicial y retorno definidos por política.
- D-089: Transformaciones explícitas de métricas, escalas positivas fijas durante ejecución, pesos configurables y contribuciones visibles. No normalizar con extremos cambiantes de candidatos.
  - Complementado por D-102.
- D-090: Validar restricciones antes de buscar; explicar incompatibilidades demostradas; distinguir imposibilidad probada, búsqueda sin solución encontrada y solución válida.
- D-091: Distancia inicial de Hamming normalizada entre asignaciones compatibles; variante ponderada por frecuencia, considerando conjuntos de rutas para duplicados. Diversidad mínima configurable; conservar el mejor candidato absoluto.
- D-092: Criterios funcionales por versiones acumulativas V1–V5; portabilidad Windows en todas; benchmarks para objetivos cuantitativos (véase ACCEPTANCE.md).
  - Modificado por D-094–D-102: criterios de aceptación ampliados.
- D-093: Éxito fundamental: flujo completo corpus → perfil → geometría/digitación → prioridades/restricciones → candidatas → comparación/validación → exportación. Extensiones experimentales no bloquean el producto fundamental.

## Pendientes de validación y detalle técnico

- Calibración de pesos, escalas, umbrales LSB/scissor, costes y utilidad de skipgrams; política exacta de simultaneidad, resolución de acciones y rutas avanzadas, definición detallada de distancia con duplicados.
- Benchmarks, objetivos cuantitativos y requisitos mínimos de hardware; prueba real de portabilidad Windows 10/WebView2; formatos versionados y dependencias concretas.
- La documentación v1.0 consolida los acuerdos, pero requiere revisión final del usuario antes de implementar. No hay código de aplicación ni resultados de pruebas.

## Ronda 10 — acuerdos aprobados

Aprobación explícita del usuario: D-094 a D-103, incluidas las modificaciones de la revisión crítica.

- D-094: **Rutas sin contexto en V2.** V2 admite rutas fijas de una o más activaciones que parten y terminan en estado base, incluyendo Shift, AltGr, Shift+AltGr y teclas muertas válidas. Registrar mantenimiento/liberación y política de resolución; preferir modificador de mano opuesta y excluir rutas con conflictos de dedos. Unigramas, bigramas, trigramas físicos y SFS d1 son exactos bajo elegibilidad definida; SFS superiores solo exactos si la información basta, o por expansión secuencial; aproximación por extremos únicamente experimental y etiquetada. V4 añade rutas con estado sin eliminar modalidad rápida.
  - Estado: Aprobado. Documentos afectados: SPEC, METRICS, ROADMAP, ACCEPTANCE, GLOSSARY, PENDIENTES, ARCHITECTURE.
- D-095: **Particiones de documentos.** V1 conserva perfiles parciales por partición determinista de documentos completos, K configurable al crear (10 provisional), hash SHA-256 con serialización inequívoca de segmentos, metadatos por partición y suma exacta; registrar tamaño, documentos, denominadores y advertencias de duplicados y privacidad.
  - Estado: Aprobado. Documentos afectados: SPEC, METRICS, ARCHITECTURE, ROADMAP, ACCEPTANCE, GLOSSARY, PENDIENTES.
  - Modificado por D-104 y D-105.
- D-096: **Intervalos pareados de incertidumbre.** Comparar diferencias mediante bootstrap pareado por particiones, 1000 réplicas por defecto, percentiles 95 %, semilla y pesos de corpus fijos. Etiquetar intervalo con cero como diferencia no concluyente, no equivalencia; declarar réplicas inválidas, tamaño efectivo y alcance exploratorio. Validación independiente en V3.
  - Estado: Aprobado. Documentos afectados: SPEC, METRICS, ROADMAP, ACCEPTANCE, GLOSSARY, PENDIENTES.
  - Modificado por D-104 y D-107.
- D-097: **Política de pulgares.** Incluir pulgares por defecto en ritmo y equilibrio; ofrecer exclusión como Boundary, Full Hand Balance, Non-thumb Hand Balance y Thumb Load; conservar pulgares en SFB/SKB/SFS/Finger Load dentro del ámbito elegido. Registrar política y desglosar patrones con pulgar.
  - Estado: Aprobado. Documentos afectados: SPEC, METRICS, ACCEPTANCE, GLOSSARY, PENDIENTES.
  - Modificado por D-107 y D-108.
- D-098: **Ámbitos Text y Alphabetic.** Text comprende activaciones de rutas textuales, Full añade controles independientes y Alphabetic selecciona grafemas por propiedad Unicode Alphabetic de su primer punto de código, con ruta completa y límites en exclusiones. Registrar versión Unicode; atribución de controles mantenidos en V4 sin duplicar activaciones.
  - Estado: Aprobado. Documentos afectados: SPEC, METRICS, ACCEPTANCE, GLOSSARY, PENDIENTES.
- D-099: **Vista comunitaria de trigramas.** Añadir métricas descriptivas community.* independientes de las canónicas; cubrir 2+1 y 1+2 manos, dirección anatómica y equivalencias verificadas contra versión/commit del oráculo. No incluir automáticamente en objetivo.
  - Estado: Aprobado. Documentos afectados: METRICS, SPEC, ACCEPTANCE, GLOSSARY, PENDIENTES.
- D-100: **Concordancia externa y diferenciación.** Pruebas de concordancia offline con fixtures de corpus público y QWERTY ANSI, Oxeylyzer como referencia externa inicial no infalible, registrar versión/commit y perfil. Conteos exactos; tolerancia absoluta y relativa para métricas; discrepancias explicadas. Evaluar libdof opcionalmente, no dependencia obligatoria.
  - Estado: Aprobado. Documentos afectados: SPEC, ACCEPTANCE, ROADMAP, PENDIENTES, docs/concordancia.md.
- D-101: **V1 CLI; GUI por prototipos.** V1 entrega núcleo, CLI, persistencia, CSV/TSV, JSON e HTML estático portable; GUI desde V2. D-060 queda provisional; D-062 condicionada. Comparar dos prototipos desechables Tauri/React con runtime y una GUI Rust antes de elegir mediante ADR 0025, con pruebas de portabilidad, edición, tablas, DPI y tareas.
  - Estado: Aprobado. Documentos afectados: SPEC, ARCHITECTURE, ROADMAP, ACCEPTANCE, PENDIENTES, docs/adr.
- D-102: **Umbrales y sensibilidad.** V3 admite límites métricos duros o blandos; explorar temporalmente inviables solo bajo política controlada y nunca publicarlos como factibles; distinguir búsqueda fallida de imposibilidad. Reevaluar candidatas diversas con perturbaciones de pesos configurables (±20 %, 200 aleatorias por defecto), conservar ceros, empates explícitos y Kendall tau-b respecto al ranking inicial.
  - Estado: Aprobado. Documentos afectados: SPEC, METRICS, ROADMAP, ACCEPTANCE, GLOSSARY, PENDIENTES.
- D-103: **Registro append-only y trazabilidad.** Preservar literal de acuerdos, anotar modificaciones por nuevos D; restaurar históricos D-020/D-022/D-043 y aclarar D-013. Requisitos citan acuerdos; pruebas citan requisitos/acuerdos. Propuestas no sustituyen requisitos vigentes.
  - Estado: Aprobado. Documentos afectados: ACUERDOS, SPEC, ACCEPTANCE, README.
  - Modificado por D-106 (complementa la trazabilidad; no altera el registro append-only).

## Ronda 11 — aprobada (v1.2)

- D-104: **Particiones finas y pliegues por fusión.** K configurable e inmutable por corpus; 256 provisional (TP-001); pliegues por módulo F (TP-012), bootstrap por particiones no vacías, diagnósticos de concentración y almacenamiento disperso según coste; medir K=32,64,128,256.
  - Estado: Aprobado. Documentos afectados: ARCHITECTURE, METRICS, SPEC, ACCEPTANCE, PENDIENTES, ROADMAP, GLOSSARY, DECISIONES-TECNICAS.
- D-105: **Hash sobre normalización base.** Identidad y partición se calculan antes de transformaciones opcionales sobre normalización base y segmentos de extractor, con esquema versionado TP-002; distinguir fingerprint, partición y perfil; no exportar hashes individuales por defecto.
  - Estado: Aprobado. Documentos afectados: ARCHITECTURE, SPEC, ACCEPTANCE, GLOSSARY, PENDIENTES.
- D-106: **Registro técnico y lenguaje normativo.** Centralizar elecciones técnicas revisables en TP con estados, criterio y versión; usar DEBE/NO DEBE/DEBERÍA/NO DEBERÍA/PUEDE en texto nuevo normativo; auditar documentos vigentes sin reclasificar automáticamente imperativos históricos ni acuerdos firmes.
  - Estado: Aprobado. Documentos afectados: DECISIONES-TECNICAS, README, SPEC, ARCHITECTURE, METRICS, ACCEPTANCE, PENDIENTES, docs/concordancia.md.
- D-107: **Equivalencia práctica y pulgar compartido.** Margen previo opcional por métrica, equivalencia por intervalo de remuestreo del 95 % separada de dirección y con advertencia exploratoria; marcar barra compartida de presets y comparar escenarios fijos válidos, incluyendo ALT, Same Hand, Full Hand Balance, SFB/SFS y Finger Effort.
  - Estado: Aprobado. Documentos afectados: METRICS, SPEC, ACCEPTANCE, GLOSSARY, DECISIONES-TECNICAS, PENDIENTES.
- D-108: **Correcciones de coherencia.** Distinguir Full Hand Balance, Non-thumb Hand Balance y Thumb Load con denominadores explícitos; corregir T-099.2, cabecera y añadir ADR 0026 sobre particiones sin fijar K definitivo.
  - Estado: Aprobado. Documentos afectados: METRICS, ACCEPTANCE, PENDIENTES, README, docs/adr/0026-particiones-de-documentos.md.
