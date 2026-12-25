# Arquitectura técnica — v1.2

## Decisiones de plataforma

Rust como núcleo y CLI, SQLite y archivos locales. La tecnología GUI se rige por TP-008 (D-101 modifica D-060); la GUI desde V2 se decide mediante dos prototipos desechables y ADR 0025. V1 no requiere GUI. Monolito modular; sin microservicios, servidor remoto ni Python obligatorio. Windows 10 x64 inicial, portable. Versiones de dependencias y runtime según TP-027. Mantener núcleo independiente de Windows para futuras plataformas.

## Límites y dependencias

| Módulo | Responsabilidad | Dependencias de dominio |
|---|---|---|
| Corpus | Extracción abstracta, transformación, segmentos y grafemas | Ninguna geometría |
| Statistics | Conteos, índices, mezcla ponderada, disponibilidad | Corpus |
| Keyboard | Geometría, posiciones, digitación, reposos | Ningún corpus |
| Layout | Asignaciones, estados, acciones, rutas y grupos | Keyboard |
| Ergonomics | Reglas, escalas y perfiles de coste | Keyboard, Layout |
| Evaluator | Resolver rutas y calcular métricas y cobertura | Statistics, Layout, Ergonomics |
| Optimizer | Búsqueda de candidatas y factibilidad | Evaluator, restricciones |
| Experiments | Comparar perfiles, corpus, algoritmos y resultados | Evaluator, Optimizer |

La capa de aplicación coordina operaciones, versiones, tareas y persistencia. Adaptadores de entrada (GUI/CLI) y salida (SQLite/archivos/importadores/exportadores) no definen fórmulas. El núcleo matemático no requiere base de datos, ventana ni red. Rust valida entradas y es fuente de verdad; el adaptador de presentación mantiene borradores y visualizaciones. TypeScript y SVG interactivo dependen de TP-008 y TP-015. No duplicar fórmulas en GUI.

## Datos y persistencia

- Identificadores internos compactos con diccionario reversible de grafemas; reconciliar diccionarios al combinar perfiles. Identidad estable de posiciones y recursos, sin depender de caracteres asignados. Coordenadas y dimensiones relativas en u.
- Contadores enteros exactos (representación TP-003); tasas derivadas con precisión documentada. Índices densos o dispersos según densidad y memoria. Evitar materializar todas las combinaciones teóricas.
- Lectura incremental con decodificación, NFC y segmentación correctas en límites de bloques; conservar contexto de ventanas hasta el mayor alcance requerido; reiniciar en límites documentales. No presuponer que un sufijo fijo de bytes basta para normalización Unicode. Almacenamiento temporal en disco si es necesario; limpieza segura de temporales.
- SQLite para metadatos, relaciones, proyectos y ejecuciones; JSON versionado para geometrías y configuración; formato estadístico compacto si benchmark lo justifica. Cada perfil registra versión del esquema, política de procesamiento, versión Unicode, denominadores, familias calculadas y procedencia autorizada. Versiones inmutables de entradas para ejecuciones guardadas; migraciones y exportaciones deberán conservar interpretación.
- Importadores externos no ejecutan contenido; validar tamaño, codificación, esquema, rutas de paquetes y recursos antes de importar. KLE es intercambio geométrico/visual, no representación completa de estados. Advertir pérdida de información. No almacenar texto original por defecto. Copia de seguridad coherente de SQLite y archivos asociados; no prometer que copiar una base abierta constituye respaldo válido.

## Ejecución y optimización

Gestor central de tareas de cálculo fuera de la interacción GUI: progreso, estado, presupuesto, cancelación cooperativa, límites CPU/RAM, checkpoints y resultados parciales; usar versiones inmutables para impedir cambios concurrentes. Paralelización por CPU (TP-004); DEBERÍA comparar 1, 12 y 24 hilos (TP-014) en equipo de referencia. Simulated Annealing + Hill Climbing; intercambios y movimientos compatibles con restricciones estructurales; para umbrales métricos, exploración temporal de inviables solo bajo política controlada D-102, conservar mejor factible y candidatas diversas. Evaluación incremental para métricas cuyas dependencias estén identificadas; comprobar frente a evaluación completa, incluso tras múltiples cambios. Evaluación secuencial como refinamiento posterior si las entradas están disponibles. No garantizar mínimo global.

Registrar semillas por búsqueda, parámetros, presupuestos, criterios de terminación, entradas y versiones, política de rutas y método de evaluación. Modo determinista con orden/reducción y presupuesto controlados; modo rápido no promete identidad de resultados. Checkpoint conserva suficiente estado para reanudar, incluido estado aleatorio; compatibilidad entre versiones debe declararse. Tiempo consumido y evaluaciones realizadas no equivalen a probabilidad de alcanzar el óptimo.

## Despliegue

Paquete ZIP portable: CLI desde V1, ejecutable GUI desde V2, runtime necesario, recursos, datos junto al ejecutable por defecto (ubicación alternativa configurable), exportaciones y documentación. Verificar distribución de WebView2 Fixed Version Runtime o alternativa compatible, licencias y tamaño, en Windows 10 sin instalación previa, red o privilegios de administrador. Requisito aún no probado. Considerar permisos de escritura de carpeta y errores claros. Actualizaciones manuales iniciales, preservar datos y compatibilidad de formatos. No incluir telemetría.

## Datos particionados y rutas (D-094/D-095/D-104/D-105)

V1 DEBE conservar K perfiles parciales, K entero positivo configurable al crear el corpus e inmutable para ese perfil (TP-001). DEBE conservar índices de particiones vacías en el contrato de intercambio, sin exigir estructuras densas para ellas. El agregado DEBE ser la suma entera exacta; PUEDE ser caché derivada (TP-016). DEBERÍA usar estructuras compactas/dispersas cuando reduzcan coste. DEBE medir RAM, disco, exportación/importación y tiempo para los valores de K de TP-001; no asignar K matrices densas por defecto sin evidencia.

La identidad documental (Document Fingerprint) DEBE calcularse sobre la serialización canónica de la normalización base: NFC, CRLF/CR→LF, retirada de BOM inicial de codificación, y límites de segmento del extractor. Las transformaciones opcionales del perfil (incluido Boundary) NO DEBEN entrar al hash. Para entradas de codificación inválida, usar texto aceptado por decisión explícita registrada. El esquema versionado único de hash y serialización se rige por TP-002; DEBE distinguir orden, longitudes y límites, también para documentos de un segmento. La asignación k deriva del fingerprint y K, no del perfil de procesamiento. Mismo esquema, normalización base, segmentación y K implica igual partición; huellas distintas pueden compartir partición. Cambiar extractor, esquema o K puede modificar asignaciones. NO DEBE interpretarse una colisión de partición como duplicado, ni deduplicar automáticamente. Corpus independientes y duplicados parciales pueden causar fugas. Los hashes individuales NO DEBEN exportarse por defecto al compartir estadísticas; PUEDE existir exportación explícita autorizada. No garantizan anonimato.

Cada partición DEBE registrar documentos, grafemas, familias y denominadores. Registrar K, esquema, número de documentos y documentos únicos por huella (conteo agregado calculado localmente), particiones ocupadas según grafemas procesados y tamaños. Los pliegues de validación se obtienen por f=k mod F (TP-012), 1≤F≤K; DEBEN sumar exactamente al agregado. Registrar F y tamaños reales por pliegue, incluidos vacíos, y desigualdad modular si F no divide K. Para validación cruzada DEBE haber al menos dos pliegues no vacíos con entrenamiento y validación elegibles; no confundir pliegues con unidades de bootstrap. Las particiones pueden fusionarse, no dividirse sin reimportar. Los perfiles y metadatos pueden ser sensibles.

V2 representa rutas fijas de activaciones, mantenimiento, liberaciones y composición que parten y terminan en base. Evaluar ventanas físicas por expansión estadística exacta hasta orden 3 cuando las entradas bastan; contrastar con expansión secuencial como referencia. V4 añade estados persistentes sin retirar esta modalidad. No duplicar reglas en GUI.

## Selección gráfica (D-101, TP-008)

Comparar Tauri + React con WebView2 Fixed Version empaquetado frente a un candidato Rust (egui, iced o Slint), seleccionado para un único prototipo alternativo. Mismas tareas: 60–110 teclas, intercambio/selección por arrastre, capas y modificadores, tabla de 100 000 filas con orden/filtro, zoom/rotación/split, DPI Windows, RAM/fluidez, progreso de tareas, tamaño ZIP y ejecución Windows 10 x64 limpio sin red, WebView2 previo ni administrador. Registrar esfuerzo de implementación y mantenimiento, resultados y elección en ADR 0025 (reservado; todavía no existe decisión final). No asumir tamaño del runtime ni éxito portable.
