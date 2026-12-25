# Especificación funcional — v1.2

Estado: propuesta consolidada para revisión final. 108 decisiones aprobadas en once rondas; no autoriza todavía la implementación. Nombre de trabajo: Keyboard Layout Studio (TP-013). Fecha: 2026-11-30.

## 1. Objetivo y alcance

Herramienta local para obtener estadísticas de textos, evaluar distribuciones y buscar asignaciones de menor coste sobre geometrías fijas. El óptimo depende de las entradas y prioridades, no es una afirmación universal de comodidad, velocidad o prevención de lesiones. Usuarios de propósito general, con capacidades de experimentación reproducible. Windows 10 x64, paquete portable; interfaz español/inglés, corpus Unicode. No cuentas, telemetría, servidor remoto, diseño físico automatizado, programación de teclados ni generación/instalación de firmware. Linux/macOS no son requisitos iniciales.

## 2. Recursos y flujo

Biblioteca reutilizable de documentos, corpus/perfiles estadísticos, geometrías, mapas de digitación, layouts, perfiles ergonómicos y restricciones. Un proyecto relaciona recursos y resultados. Los recursos usados en evaluaciones guardadas son versiones inmutables; los borradores son editables. Cada ejecución referencia versiones y configuración concretas. Flujo: importar → procesar → explorar estadísticas → seleccionar geometría/digitación → editar distribución → evaluar/comparar → fijar objetivo y restricciones → optimizar → validar → exportar. Cada módulo puede usarse por separado.

## 3. Requisitos funcionales

| ID | Requisito | Versión | Acuerdos |
|---|---|---|---|
| F01 | Entrada manual, TXT, Markdown, código fuente; extractor separado; DOCX/PDF textual/HTML alta prioridad; EPUB/CSV/JSON/OCR posteriores. | V1 y ampliaciones | D-014 |
| F02 | NFC y grafemas extendidos Unicode, preservar caso, acentos, signos, espacios, tabulaciones; CRLF/CR→LF, BOM inicial excluido; avisar codificación inválida. Perfil versionado de transformaciones Preserve/Remove/Boundary. | V1 | D-012–013, D-083, D-085 |
| F03 | Contar unigramas, bigramas, trigramas y skipgrams por separación (1–3 por defecto, configurable); sin cruzar documentos ni segmentos, incluso en lectura incremental. Órdenes superiores experimentales. | V1 | D-015, D-020, D-065–066, D-079, D-083, D-100 |
| F04 | Conteos exactos, denominadores, tasas y porcentajes hasta 8 decimales; distinguir no disponible, cero y denominador nulo. Filtrar, buscar, ordenar, comparar y exportar sin eliminar raros por defecto. V1 CLI e informe HTML; GUI estadística V2 (D-101). | V1/V2 | D-021, D-055, D-073, D-084, D-101 |
| F05 | Suma directa y mezcla ponderada por proporción de grafemas; validar disponibilidad de familias y perfiles, pesos y corpus vacíos; advertir baja representatividad (TP-025). | V1 | D-022, D-067, D-073, D-084, D-086 |
| F06 | Conservar estadísticas por defecto; texto procesado y originales opcionales, advertir capacidad reducida y posible sensibilidad de n-gramas. DEBE conservar perfiles por particiones finas y permitir fusión en pliegues, con identidad sobre normalización base (D-104/D-105). | V1 | D-054, D-095, D-104, D-105 |
| F07 | Geometrías predefinidas ANSI, ISO, JIS, Corne, Sofle; editor e importación KLE; unidades u, dimensiones relativas, rotación, coordenadas continuas 2D y referencia local por mano. Row-staggered, ortholinear, column-staggered independientes de split/unibody. Los presets ANSI/ISO/JIS DEBEN marcar la barra espaciadora como shared_thumb; otras posiciones PUEDEN marcarse. | V2 | D-001, D-007, D-027, D-107 |
| F08 | Mapa de digitación con diez identidades, posiciones de reposo, dedo fijo predeterminado; admitir convencional, simétrica y personalizada. Alternativos/adaptativos después. | V2/V5 | D-008, D-016, D-030 |
| F09 | Editor de asignaciones directas Unicode, vacíos, duplicados; selección, intercambio, edición, arrastrar y soltar; capas y modificadores diferenciados, estados combinados, activación configurable en V4. Rutas sin contexto en V2 (D-094), con Shift, AltGr, combinaciones válidas y teclas muertas. | V2/V4 | D-012, D-017, D-037–039, D-056, D-094 |
| F10 | Evaluación de métricas básicas según METRICS.md; cobertura, conteos, denominadores y contribuciones, ámbitos Full/Text/Alphabetic sin nuevas adyacencias. Perfil editable de costes y cargas por mano/dedo, escalas fijas. Rutas sin contexto, SFS con exactitud declarada, políticas de pulgares, ámbitos y vista comunitaria (D-094/D-097–099). DEBE informar por separado las tres métricas de carga de D-108 y escenarios de pulgar compartido válidos (D-107). | V2 | D-003, D-009–011, D-023, D-028–034, D-074–081, D-087–089, D-094, D-097–099, D-100, D-107, D-108 |
| F11 | Comparación de dos o más layouts: mismos corpus y perfiles, heatmaps de frecuencia, dedos, esfuerzo, restricciones, desglose de patrones, advertir condiciones no comparables. Intervalos pareados de estabilidad por métrica (D-096/D-104). PUEDE configurarse un margen práctico previo; DEBE distinguirse dirección y relevancia práctica (D-107). | V2 | D-032, D-057, D-082, D-087, D-096, D-104, D-107 |
| F12 | Generación desde cero, refinamiento y optimización parcial sobre geometría fija; restricciones duras/blandas, bloqueos, posiciones/capas permitidas, grupos, salidas requeridas y relaciones. Umbrales duros/blandos y búsqueda controlada de factibilidad (D-102). | V3 | D-004, D-024, D-036–038, D-090, D-102 |
| F13 | Simulated Annealing + Hill Climbing, evaluación incremental verificada, reinicios CPU paralelos, límite de presupuesto, cancelación, pausa/reanudación, candidatos diversos, modo determinista. | V3 | D-035, D-040–044, D-063, D-091 |
| F14 | Registro de ejecuciones: entradas versionadas, configuración, semillas, algoritmo/versión, presupuesto, criterios, resultados y modo; validación con corpus independiente; los pliegues disjuntos PUEDEN usarse para validación cruzada si se separan antes de optimizar, sin sustituir una prueba independiente cuando se afirma generalización fuera del corpus; DEBE registrar K, F y particiones ocupadas cuando corresponda (D-104). Informe de sensibilidad de pesos sobre candidatas diversas (D-102). | V3 | D-044–046, D-051, D-096, D-102, D-104 |
| F15 | Escritura secuencial con Shift mantenido, AltGr, Caps Lock, teclas muertas y capas momentáneas, persistentes, one-shot; rutas predeterminadas primero y luego alternativas por activaciones/coste. Modelar estado y ocupación de dedos. V4 añade rutas con estado; conserva la política rápida sin contexto (D-094). | V4 y ampliaciones | D-017–019, D-025–026, D-088, D-094, D-098 |
| F16 | Optimización independiente/conjunta de capas fijadas por usuario; controles reservados, grupos vinculados solo cuando comparten mecanismo o se solicitan. | V4 | D-037–039, D-056 |
| F17 | Digitación adaptativa, Mod-Tap, Layer-Tap, one-shot, combos, Tap Dance, macros, selección avanzada de rutas, optimización escalonada y Pareto, experimentos de ablación y datos empíricos importados. | V4 alta prioridad / V5 | D-016–017, D-026, D-034, D-042, D-046, D-079 |
| F18 | Exportación abierta y proyectos portables; KLE cuando representable con aviso de pérdidas; JSON, CSV/TSV, SVG/PNG, HTML/PDF según recurso. | Progresiva | D-007, D-018, D-053, D-072, D-101 |

## 4. Reglas de dominio

Una geometría describe posiciones y dimensiones relativas, no caracteres; la digitación asigna dedos y reposos; una distribución asigna acciones a posiciones según estado. Los modificadores no son capas, aunque se puedan presentar como pestañas. Un grafema puede tener acceso directo (é), composición o rutas múltiples. No ligar a/A cuando son asignaciones independientes; a/á, números, paréntesis, Z/X/C/V solo vinculados por decisión del usuario o mecanismo compartido. No inventar rutas para grafemas ausentes; interrumpir continuidad y declarar cobertura. El optimizador exige cobertura del conjunto requerido, no de grafemas explícitamente excluidos. Duplicados permitidos; creación/eliminación automática posterior. Validación de restricciones distingue imposibilidad probada de búsqueda fallida.

## 5. Interfaces

V1 usa CLI, exportación CSV/TSV, JSON e informe HTML estático; la GUI estadística y de edición se entrega desde V2, tecnología según TP-008 y prototipos D-101. GUI modular: Inicio, Corpus, Estadísticas, Geometrías, Digitación, Layouts, Ergonomía, Evaluador, Optimizador, Experimentos, Historial, Configuración. Editor visual con estados base/Shift/AltGr/Shift+AltGr y capas personalizadas; superposiciones y controles de bloqueo. Resultados muestran coste, métricas originales, denominadores, cobertura, rutas/política y patrones contribuyentes. Monitor de tareas no bloquea navegación: estado, presupuesto consumido, mejor resultado, pausa/cancelación y recursos. CLI complementaria usa exactamente el mismo núcleo. Exportación de datos no implica compatibilidad firmware.

## 6. Requisitos no funcionales

Portable sin instalación obligatoria ni administrador, almacenamiento junto al ejecutable por defecto y ubicación alternativa, ejecución offline. Validar paquete con dependencias incluidas (WebView2 Fixed Version si se elige Tauri) o mecanismo equivalente sin dependencia de instalación previa. TDD, pruebas matemáticas y referencia completa, validación estadística y empírica diferenciadas. Procesamiento de grandes archivos por bloques y almacenamiento temporal si es necesario. Límites CPU/RAM, manejo de documentos malformados y paquetes manipulados, no ejecutar contenido. Reproducibilidad bajo condiciones documentadas; no prometer determinismo entre versiones/hardware sin pruebas. Equipo de benchmark Ryzen 9 3900X, 64 GB; no es mínimo de hardware. Objetivos de rendimiento según TP-028.

## 7. Documentos normativos complementarios

- [ACUERDOS.md](ACUERDOS.md): historial y alcance de D-001 a D-108; modificaciones posteriores prevalecen.
- [GLOSSARY.md](GLOSSARY.md): lenguaje del dominio.
- [METRICS.md](METRICS.md): fórmulas, elegibilidad y límites.
- [ARCHITECTURE.md](ARCHITECTURE.md): responsabilidades técnicas.
- [DECISIONES-TECNICAS.md](DECISIONES-TECNICAS.md): elecciones revisables y lenguaje normativo (D-106).
- [ROADMAP.md](ROADMAP.md) y [ACCEPTANCE.md](ACCEPTANCE.md): entregas y pruebas.
- [PENDIENTES.md](PENDIENTES.md): decisiones delegadas a validación o diseño de la versión correspondiente.

La aprobación global de este paquete es el último paso de la fase conceptual. Los requisitos aceptados no equivalen a código implementado ni a resultados verificados.

## 8. Productos relacionados y diferenciación (D-100)

Mapa preliminar de referencias para la futura concordancia; no es auditoría de sus funcionalidades, ni afirmación de que carezcan de las capacidades de este proyecto. Confirmar código, commit, licencia y perfil comparable antes de crear fixtures.

| Referencia | Alcance F01–F18 a contrastar | Aportación prevista de nuestro producto |
|---|---|---|
| [Oxeylyzer](https://github.com/o-x-e-y/oxeylyzer) | F03–04, F10–14: estadísticas, evaluación y generación | Grafemas Unicode, corpus compuestos, cobertura y estabilidad explícitas |
| [keyboard_layout_optimizer](https://github.com/dariogoetz/keyboard_layout_optimizer) | F09–10, F12–16: capas y modificadores | Rutas sin contexto verificables y estados posteriores, perfiles por partición |
| [Genkey](https://github.com/semilin/genkey) | F03–04, F10–14: conteos, evaluación y búsqueda | Comparación de ámbitos, denominadores y reproducibilidad de entradas |
| [Kühlmak](https://github.com/fxkuehl/kuehlmak) | F10, F12–14: esfuerzo, carga y optimización | Perfiles editables, umbrales, sensibilidad, cobertura y geometrías reutilizables |

La diferencia efectiva se verificará; no se afirma exclusividad. La referencia externa no sustituye fórmulas normativas ni pruebas manuales. Véase docs/concordancia.md.
