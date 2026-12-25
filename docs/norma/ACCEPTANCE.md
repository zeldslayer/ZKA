# Criterios de aceptación y validación

Los siguientes son criterios de prueba de diseño (D-069, D-092, D-103); no son resultados obtenidos. TDD: definir fórmula, denominador, casos límite, resultados esperados antes de implementar. Cada versión debe pasar sus pruebas y las regresiones anteriores.

## V1 — corpus

| Caso | Resultado esperado | Referencia |
|---|---|---|
| banana | N=6, únicos=3; bigramas 5, trigramas 4; skipgrams d1=4, d2=3, d3=2; conteos detallados en METRICS.md | F03 |
| Documentos ab y cd | N=4, bigramas ab y cd, cero bc, sin trigramas | F03 |
| Segmentos ab y cd en un documento | No cruzar límite explícito | F03 |
| Texto a,b con coma Preserve/Remove/Boundary | Preserve: a, y ,b; Remove: ab; Boundary: no bigrama | D-083 |
| é precompuesta y e + acento combinante | Igual grafema tras NFC; no confundir e/é ni e/E | F02 |
| CRLF, CR, LF; BOM inicial | Saltos normalizados a LF, BOM inicial no contado; tabulaciones/espacios conservados | F02 |
| Texto dividido en bloques, inclusive dentro de secuencia Unicode | Resultados iguales a lectura completa; sin duplicar ventanas | D-066 |
| Corpus vacío o de un grafema | Totales correctos, porcentajes indefinidos cuando no hay denominador | D-084 |
| Perfil sin trigramas | No disponible, no cero; impedir mezcla que requiere esa familia | D-084 |
| Mezcla 1 M grafemas a=12%, 100 k a=8%, pesos 50/50 | Tasa de a=10%; suma directa=11,63636364% a 8 decimales | D-073 |
| Duplicar tamaño manteniendo tasas con pesos fijos | Tasas ponderadas iguales | D-073 |
| Exportación/reimportación | Conteos, denominadores, disponibilidad y configuración intactos | F18 |

CLI: búsqueda, filtros, orden, precisión hasta 8 decimales y exportación CSV/TSV, JSON e informe HTML estático (F04/F18/D-101). GUI se comprueba en V2. (F03/D-066) Procesar incrementalmente archivos grandes sin exigir RAM suficiente para todo el texto; medir memoria y tiempo. No conservar originales ni procesados sin opción explícita (F06/D-054).

### Pruebas añadidas V1

| ID | Caso y resultado esperado | Referencia |
|---|---|---|
| T-095.1 | Suma de perfiles parciales = agregado, igualdad entera de conteos y denominadores de todas las familias. | D-095/F06 |
| T-095.2 | Misma normalización base, segmentación del extractor, K y esquema: misma partición, independientemente del perfil. | D-095/D-105 |
| T-095.3 | Exportar/reimportar conserva K, hash/serialización, parciales y metadatos. | D-095/F18 |
| T-095.4 | Un solo documento: incertidumbre D-096 no disponible; comprobar bandera de disponibilidad en V1 y resultado en V2. | D-095/D-096 |
| T-100.1 | Conteos unigramas/bigramas iguales a fixture del oráculo bajo perfil equivalente; investigar diferencias, no enmascararlas. | D-100/F03 |
| T-101.1 | ZIP V1 CLI funciona offline Windows 10 limpio sin administrador; CSV/TSV/JSON/HTML legibles, sin GUI obligatoria. | D-101/F18 |

### Pruebas D-104/D-105 (V1)

| ID | Caso y resultado esperado | Referencia |
|---|---|---|
| T-104.1 | Fusión de K particiones en F pliegues: suma igual al agregado, igualdad entera para todas las familias y denominadores. | D-104/F06 |
| T-104.2 | Mismo corpus, K, F y esquema: pliegues idénticos entre ejecuciones e importaciones. | D-104 |
| T-104.3 | Cinco documentos con grafemas procesados positivos y K=256 (TP-001): reportar M real entre 1 y 5; probar también cinco documentos idénticos (M=1). | D-104 |
| T-104.4 | Exportar/reimportar conserva K, índices vacíos, parciales y configuración de pliegues. | D-104/F18 |
| T-104.5 | F fuera de 1..K se rechaza; pliegues ocupados insuficientes impiden validación cruzada; registrar tamaños reales. | D-104 |
| T-105.1 | Preserve frente a Remove de puntuación: misma huella base y partición. | D-105 |
| T-105.2 | CRLF frente a LF: misma huella base y partición. | D-105 |
| T-105.3 | é precompuesta frente a e + acento combinante: misma huella base y partición. | D-105 |
| T-105.4 | Igual texto, distinta segmentación del extractor: serializaciones diferentes y asignación reproducible según esquema; no exigir índices distintos. | D-105 |
| T-105.5 | Exportación estadística por defecto no contiene huellas individuales; decisión de aceptar codificación inválida queda registrada. | D-105 |


## V2 — evaluación

(F07–F11, D-075–078, D-087) Geometrías ANSI/ISO/JIS/Corne/Sofle y personalizadas; importación KLE con posiciones, dimensiones y rotaciones; editor y mapas de digitación. Las geometrías idénticas pueden tener digitaciones distintas. QWERTY tradicional: de SFB; ee SKB; doe SFS d1 distinto; eoe SFS d1 igual; fj alternación; sdf inward; fds outward; sfd redirect; sds redirect y SFS; sde no roll. LI→RI no SFB. Misma posición con otro dedo sigue siendo SKB. Validar fórmulas de alcance y corrección con coordenadas de METRICS.md. Comprobar carga por dedos suma 100% con A>0, denominadores y cobertura. Ejemplo a?b con ? inaccesible: no crear ab; cobertura 2/3 si cada grafema aparece una vez. Filtrado Alphabetic no une palabras. Comparar sobre contexto igual; advertir diferencias. Verificar perfiles de costes, casos límite, LSB/scissor con umbrales explícitos, exportación y desglose.

### Pruebas añadidas V2

| ID | Caso y resultado esperado | Referencia |
|---|---|---|
| T-094.1 | Ab: a LP, b LI, Shift_R RP; A=[Shift_R,a]. Activaciones 3, G=2, KPG=1,5; B=2 (Shift_R,a) y (a,b); T=1; ALT=50 %. | D-094/F10 |
| T-094.2 | Propiedad: textos aleatorios con límites y grafemas inaccesibles, rutas válidas longitud 1–3; conteos y denominadores físicos n≤3 coinciden exactamente con expansión secuencial. Incluir filtros Boundary. | D-094 |
| T-094.3 | a y Shift_L en LP; elegir Shift_R válido; sin este A inaccesible y cobertura menor. | D-094 |
| T-094.4 | ABC: 6 activaciones, KPG=2; advertir Shift por grafema. | D-094 |
| T-094.5 | Rutas unitarias sin interrupciones no observables: SFS exacto como directo; con filtros intermedios no observables d≥2 no declarar exactitud. | D-094 |
| T-094.6 | Ab con Shift_R y b en RP, a en LP: SFS físico d1=1 por trigrama, aun sin skipgram textual. | D-094 |
| T-094.7 | AltGr y Shift+AltGr válidos, restauración base y rechazo de dedos simultáneamente ocupados. | D-094/D-088 |
| T-096.1 | Layouts idénticos con métrica definida: diferencia 0, intervalo [0,0], no concluyente. | D-096/F11 |
| T-096.2 | Misma semilla, configuración, entradas: intervalos idénticos. | D-096 |
| T-096.3 | Particiones con perfiles/tasas idénticos y métrica definida: amplitud 0. | D-096 |
| T-096.4 | Menos de dos particiones no vacías o réplica indefinida: declarar incertidumbre no disponible según TP-005; no imputar cero. | D-096 |
| T-097.1 | QWERTY espacio RT, a b, exclude: sin ventanas de ritmo, ALT indefinido, Non-thumb Hand Balance 100 % izquierda. | D-097 |
| T-097.2 | Mismo texto include (default): ALT=2/2=100 %, mano izquierda 2/3. | D-097 |
| T-097.3 | SFB, SKB, SFS y Finger Load iguales entre políticas en mismo ámbito. | D-097 |
| T-098.1 | a1b Alphabetic: no bigrama ab; Text: a1 y 1b. | D-098 |
| T-098.2 | ñá en Alphabetic: ambos incluidos y ventana ñá (asignaciones directas). | D-098 |
| T-098.3 | A=[Shift_R,a] en Alphabetic: incluye Shift_R. | D-098 |
| T-099.1 | QWERTY sdk: community.roll_in, no Inward Roll canónico n=3. | D-099 |
| T-099.2 | QWERTY sdf: community.onehand_in e Inward Roll canónico n=3. | D-099 |
| T-100.2 | SFB, SFS d1, ALT y rolls iguales a fixture con tolerancia absoluta + relativa (TP-007) o discrepancia explicada en docs/concordancia.md. | D-100 |
| T-101.2 | Dos prototipos con tareas idénticas de ARCHITECTURE; registrar tamaño, arranque offline limpio, edición, DPI, RAM y fluidez; ADR 0025 decide antes de GUI definitiva. | D-101 |
| T-101.3 | GUI: búsqueda, filtros, orden, precisión hasta 8 decimales y exportación; CLI y GUI coinciden; tabla 100 000 filas en prototipo. | D-101/F04/F11 |

### Pruebas D-104/D-107/D-108 (V2)

| ID | Caso y resultado esperado | Referencia |
|---|---|---|
| T-104.6 | Para cinco documentos con grafemas procesados positivos, bootstrap usa exactamente M real de T-104.3; M=1: no disponible; 2≤M≤5: exploratorio. | D-104/D-096 |
| T-104.7 | Diez particiones de igual tamaño: K_balance=10; si una concentra 70 % y las otras comparten 30 %, K_balance=2; M=10 en ambos casos. | D-104 |
| T-107.1 | Layouts idénticos con intervalo definido y margen positivo: equivalente según intervalo y dirección no concluyente. | D-107 |
| T-107.2 | Intervalo [−0,02;0,03], m=0,05: equivalente; m=0,025: equivalencia no establecida; dirección no concluyente en ambos. | D-107 |
| T-107.3 | QWERTY ANSI a b con Space compartida en RT, include: aviso; ALT=100 %, alternativa LT válida: ALT=0 %, Same Hand=100 %, Full Hand Balance izquierda=100 % (principal 2/3); reportar SFB/SFS y Finger Effort si disponibles. | D-107 |
| T-107.4 | Política exclude: sin aviso de ritmo por pulgar compartido. | D-107 |
| T-107.5 | Intervalo [0,02;0,03], m=0,05: dirección positiva consistente y equivalencia práctica simultáneas; conservar advertencia exploratoria si aplica. | D-107 |
| T-107.6 | Pulgar alternativo no válido: informar no disponible, sin atribuir una métrica ficticia ni cambiar resultado principal. | D-107 |
| T-108.4 | Solo pulgares, A>0: Non-thumb Hand Balance indefinido; Thumb Load total 100 %; Full Hand Balance definido. | D-108 |

## V3 — optimización

- (F12/F13/D-090) Problemas diminutos: enumeración exhaustiva como referencia, validar factibilidad y evaluación; heurística no se declara óptimo global salvo demostración. Un caso diseñado con mejora disponible debe permitir verificar el efecto de búsqueda, no prometer mejora para cualquier entrada.
- (F12/D-023/D-024) Intercambios reversibles, grupos y bloqueos intactos; imposibilidad demostrada distinta de presupuesto agotado. Nunca publicar candidata inválida como factible. Cobertura requerida completa.
- (F13/D-040/D-089) Evaluación incremental coincide con completa dentro de política de tolerancia numérica documentada (TP-024); pruebas con secuencias aleatorias de intercambios, perfiles distintos y restricciones. Escalas constantes durante toda la ejecución.
- (F13/F14/D-041/D-044/D-063) Semilla y presupuesto fijos reproducibles en modo determinista bajo condiciones declaradas; comparar reanudación con ejecución continua; cancelar sin corromper recursos. Interfaz operativa durante tareas, progreso de presupuesto y límites de CPU/RAM.
- (F13/F14/D-043/D-045/D-091) Conservar mejor candidata y diversidad configurable, historial versionado, comparaciones sobre corpus independiente y exportación. No presentar validación estadística como validación de comodidad.

### Pruebas añadidas V3

| ID | Caso y resultado esperado | Referencia |
|---|---|---|
| T-096.5 | Comparaciones en corpus independiente incluyen intervalos pareados o motivo de no disponibilidad. | D-096/F14 |
| T-102.1 | Escalar coherentemente todos los pesos por constante positiva, incluidas penalizaciones blandas: ranking idéntico. | D-102/F14 |
| T-102.2 | Semilla y entradas iguales: sensibilidad idéntica, ceros desactivados, empates y tau-b indefinida tratados explícitamente. | D-102 |
| T-102.3 | Umbral inalcanzable con enumeración exhaustiva: imposibilidad probada; heurística sin prueba: búsqueda sin solución encontrada. | D-102/D-090 |
| T-102.4 | Ruta de búsqueda con paso temporal inviable permitido: archivo solo guarda/publica factibles; distinguir punto inicial inviable y recuperación. | D-102/F12 |
| T-102.5 | Umbral blando superior e inferior: penalizar solo exceso según escala; no certificar umbral duro con métrica aproximada/no disponible. | D-102 |

## V4 y V5

V4 (F15/F16/D-088): verificar Shift mantenido (ABC: 4 activaciones), Caps Lock con restauración (5), AltGr y Shift+AltGr, capa activada y liberada, carácter directo é vs composición, rutas alternativas y conflictos de dedos. Simultaneidad sin orden fabricado; definir elegibilidad antes de implementar combos. Estados no cruzan documentos fuera de política explícita. Mostrar aproximaciones o no disponible si solo hay estadísticas. Optimizar capas sin mover controles reservados.

V5 (F17/D-046): comprobar digitación adaptativa con alternativas alcanzables, acciones complejas, resultados Pareto no dominados dentro del conjunto examinado, concordancia de niveles de evaluación y experimentos reproducibles con/sin SFS u otras métricas. Evaluación empírica opcional y diferenciada; no inferir prevención de lesión.

## Aceptación transversal

(D-048/D-068/D-070/D-072/D-101/F18) Paquete portable en Windows 10 x64: extraer y ejecutar CLI desde V1 y GUI desde V2 offline, sin privilegios administrativos ni instalar dependencias previamente, comprobar runtime incluido, guardar junto a ejecutable (o ruta alternativa), mover datos cerrados/coherentes a otro equipo y volver a abrir. Pruebas de importaciones inválidas, seguridad, migración, integridad de exportaciones, recuperación y localización español/inglés. No telemetría ni cuentas. Requisitos de hardware mínimo y umbrales de rendimiento según TP-028: Ryzen 9 3900X, 64 GB; medir grafemas/s, evaluaciones/s, RAM máxima, escalabilidad, tiempo para mejora, calidad a presupuesto fijo. Registrar versión, configuración, corpus, hardware y repeticiones. No declarar que se cumple un objetivo sin medición.

## Trazabilidad documental (D-103)

T-103.1: todo F01–F18 referencia acuerdos existentes; cada caso o grupo de pruebas anterior tiene referencia F/D. T-103.2: D-001–D-108 aparecen una vez como entradas principales, las restauraciones históricas se comparan con ZIP original y cualquier otra diferencia de acuerdos previos es anotación, no reescritura; contra v1.1 todas las diferencias de D-001–D-103 DEBEN ser exclusivamente anotaciones añadidas. T-103.3: ninguna enmienda aprobada tiene estado Propuesto. Estas comprobaciones documentales no equivalen a pruebas de software ejecutadas.

## Pruebas documentales v1.2

| ID | Resultado esperado | Referencia |
|---|---|---|
| T-106.1 | Cada TP citado existe en el registro y cada entrada tiene referencia fuera del registro; ningún acuerdo firme se reclasifica automáticamente. | D-106 |
| T-106.2 | Auditoría inicial de expresiones de provisionalidad: clasificadas con TP, como pendiente, uso no técnico o historial; ninguna elección vigente sin identificar. | D-106 |
| T-108.1 | METRICS §3 contiene las tres filas de carga, sin fila Hand Balance sin calificar. | D-108 |
| T-108.2 | Cada fila de prueba contiene un resultado esperado comprobable, sin tareas futuras mezcladas. | D-108 |
| T-108.3 | ADR 0026 existe; README informa 25 ADR y 0025 reservado. | D-108 |
