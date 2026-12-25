# Análisis y optimización de distribuciones de teclado

Dominio de análisis estadístico de texto y evaluación y optimización de distribuciones sobre geometrías físicas.

## Corpus

**Corpus**: Conjunto de documentos seleccionados para el análisis.

**Perfil estadístico del corpus (Corpus Profile)**: Resultado del análisis estadístico de un corpus, independiente de la distribución de teclado.

**Tasa de ocurrencias por grafema (Occurrence Rate per Grapheme)**: Número de ocurrencias de un patrón por unidad de texto, independiente del número de ventanas del tipo analizado.

**Frecuencia relativa de patrón (Relative Pattern Frequency)**: Proporción de ocurrencias de un patrón respecto del total de ventanas válidas de su orden o distancia.

## Teclados

**Geometría de teclado (Keyboard Geometry)**: Configuración espacial de las posiciones físicas de un teclado, independiente de sus asignaciones.

**Posición de tecla (Key Position)**: Ubicación física de una tecla dentro de una geometría.

**Distribución de teclado (Keyboard Layout)**: Conjunto de asignaciones de teclas sobre una geometría determinada.
_Avoid_: Layout físico (cuando se refiere a geometría).

**Row-staggered**: Geometría con desplazamientos horizontales entre filas.

**Ortholinear**: Geometría cuyas teclas forman una cuadrícula regular sin desplazamientos entre filas o columnas.

**Column-staggered**: Geometría con desplazamientos verticales entre columnas.

## Ergonomía

**Same Finger Skipgram (SFS)**: Par de pulsaciones realizadas con el mismo dedo y separadas por una o más pulsaciones intermedias. Se distingue entre repetición de posición y cambio de posición.
_Avoid_: Disjointed Same Finger Bigram (dSFB).

**Alt-fingering**: Digitación de una posición con un dedo distinto del dedo predeterminado por el mapa de digitación.

**Hand Balance**: Proporción de pulsaciones de cada mano.

## Evaluación

**Métrica**: Medida de una propiedad de una distribución bajo un contexto de evaluación.

**Función objetivo**: Criterio utilizado para orientar la optimización según las métricas y prioridades seleccionadas.

**Restricción**: Condición obligatoria o preferencia penalizable aplicable a una distribución candidata.

## Unidades y procesamiento textual

**Documento (Document)**: Unidad de texto de entrada con límites propios.

**Grafema (Grapheme)**: Unidad textual percibida como un carácter, que puede estar compuesta por varios puntos de código Unicode.

**N-grama (N-gram)**: Secuencia ordenada de N grafemas consecutivos dentro de un documento procesado.

**Perfil de procesamiento del corpus (Corpus Processing Profile)**: Conjunto de reglas que determinan las transformaciones y los elementos conservados del texto de entrada.

## Digitación y acciones

**Mapa de digitación (Fingering Map)**: Asignación de dedos predeterminados y, opcionalmente, alternativos a posiciones de una geometría, con sus posiciones de reposo; puede representar técnicas convencionales o personalizadas.

**Posición de reposo (Home Position)**: Posición de referencia de un dedo para evaluar sus movimientos.

**Asignación de tecla (Key Mapping)**: Asociación entre una posición de tecla y una acción en un contexto de escritura.

**Acción de tecla (Key Action)**: Operación asociada a una tecla, que puede producir una salida textual o cambiar el contexto de escritura.

**Salida textual (Text Output)**: Texto producido por una acción o una secuencia de acciones; no necesariamente coincide con el número de pulsaciones físicas.

**Capa (Layer)**: Conjunto alternativo de asignaciones accesible bajo determinadas condiciones de escritura.

## Métricas ergonómicas adicionales

**Same Finger Bigram (SFB)**: Dos pulsaciones físicas consecutivas con el mismo dedo en posiciones distintas.

**Same Key Bigram (SKB)**: Dos pulsaciones físicas consecutivas en la misma posición.

**Lateral Stretch Bigram (LSB)**: Dos pulsaciones de una misma mano que requieren un estiramiento lateral entre dedos.

**Alternation (ALT)**: Transición entre pulsaciones consecutivas realizadas con manos distintas.

**Same Hand**: Transición entre pulsaciones consecutivas realizadas con la misma mano.

**Roll**: Secuencia de dos o más pulsaciones de una mano que progresa en una dirección anatómica de los dedos.

**Inward Roll**: Roll que progresa hacia los dedos interiores de la mano.

**Outward Roll**: Roll que progresa hacia los dedos exteriores de la mano.

**Redirect**: Secuencia de tres o más pulsaciones de una mano con un cambio de dirección anatómica.

**Scissor**: Transición con una diferencia de extensión o flexión entre dedos de una mano considerada incómoda conforme al modelo ergonómico elegido.

**Coste de transición (Transition Cost)**: Dificultad asignada a una transición entre posiciones de tecla bajo un mapa de digitación y modelo ergonómico.

## Escritura y estado

**Digitación fija (Fixed Fingering)**: Uso del dedo predeterminado de cada posición de tecla.

**Digitación adaptativa (Adaptive Fingering)**: Elección de un dedo entre los permitidos por el mapa de digitación, dependiente del contexto de escritura.

**Modificador (Modifier)**: Acción que altera la interpretación de otras acciones de tecla; incluye Shift y AltGr.

**Bloq Mayús (Caps Lock)**: Acción que conmuta un estado persistente de capitalización.

**Tecla muerta (Dead Key)**: Acción que establece un estado de composición para una salida textual posterior.

**Mod-Tap**: Acción de tecla con una función de pulsación breve y una de modificador al mantenerla.

**Layer-Tap**: Acción de tecla con una función de pulsación breve y una de capa al mantenerla.

**Modificador de un uso (One-Shot Modifier)**: Modificador temporal aplicado a la siguiente acción compatible.

**Capa de un uso (One-Shot Layer)**: Capa temporal aplicable a la siguiente acción compatible.

**Combo**: Combinación de posiciones de tecla cuya activación conjunta produce una acción.

**Macro**: Acción que genera una secuencia de otras acciones o salidas textuales.

**Evaluación estadística (Statistical Evaluation)**: Evaluación basada en las frecuencias de patrones del corpus sin acceso necesario a sus secuencias completas.

**Evaluación secuencial (Sequential Evaluation)**: Evaluación basada en las secuencias textuales procesadas y su interpretación en acciones físicas de escritura.

## Estadística y cobertura

**Skipgram textual**: Par ordenado de grafemas separados por un número definido de grafemas intermedios dentro de un documento procesado.

**Skipgram físico**: Par ordenado de pulsaciones separado por un número definido de pulsaciones intermedias.

**Corpus compuesto (Composite Corpus)**: Combinación de perfiles de corpus mediante suma de conteos o contribuciones ponderadas por proporción de grafemas, sin crear secuencias entre documentos.

**Cobertura del corpus (Corpus Coverage)**: Proporción de ocurrencias o grafemas únicos del corpus que una distribución puede producir.

**Restricción obligatoria (Hard Constraint)**: Condición que debe cumplir una distribución para ser válida.

**Restricción blanda (Soft Constraint)**: Preferencia cuyo incumplimiento puede penalizarse sin invalidar una distribución.

## Eventos de escritura

**Key Down**: Inicio de la activación física de una tecla.

**Key Up**: Liberación de una tecla.

**Hold**: Mantenimiento de una tecla activada.

**Tap**: Activación seguida de liberación breve.

**Chord**: Conjunto de activaciones físicas simultáneas.

**Pulsación (Keystroke)**: Activación física individual de una tecla.

**Secuencia de escritura (Typing Sequence)**: Secuencia de acciones físicas utilizada para producir un texto.

**Estado de escritura (Typing State)**: Contexto de modificadores, capas, composición y teclas mantenidas que determina el efecto de las acciones.

**Ruta de escritura (Typing Route)**: Secuencia de acciones que produce una salida textual desde un estado de escritura.

## Modelo ergonómico

**Unidad de teclado (u)**: Unidad relativa de distancia en una geometría de teclado, sin equivalencia física absoluta requerida.

**Identidad de dedo (Finger Identity)**: Identificación inequívoca de un dedo por su mano y tipo anatómico.

**Rango anatómico (Finger Rank)**: Orden local de los dedos de una mano, del meñique al pulgar, utilizado para clasificar direcciones de movimiento.

**Finger Travel**: Distancia estimada recorrida por los dedos bajo un modelo de movimiento.

**Finger Load**: Proporción de pulsaciones realizadas por cada dedo.

**Finger Effort**: Coste estimado asociado al uso de un dedo.

**Key Effort**: Coste estimado de alcanzar y activar una posición de tecla.

**Hold Cost**: Coste estimado asociado a mantener una tecla activada mientras se realizan otras acciones.

**Perfil de esfuerzo (Effort Profile)**: Conjunto de costes y reglas ergonómicas asociados a dedos, posiciones y transiciones.

**Perfil objetivo de carga (Target Load Profile)**: Distribución deseada del trabajo entre dedos y manos, con límites opcionales.

**Keystrokes per Grapheme (KPG)**: Número de activaciones físicas por grafema producido.

**Coste normalizado (Normalized Cost)**: Componente de coste expresado en una escala de referencia definida para combinar métricas en una función objetivo.

**Frontera de Pareto (Pareto Front)**: Conjunto de distribuciones no dominadas respecto a un conjunto de objetivos.

## Optimización y validación

**Grupo de asignaciones (Assignment Group)**: Conjunto de asignaciones entre las que se exige o prefiere conservar una relación durante la optimización.

**Distribución candidata (Candidate Layout)**: Distribución considerada como posible resultado de una búsqueda bajo restricciones determinadas.

**Optimización parcial (Partial Optimization)**: Búsqueda limitada a un subconjunto de asignaciones modificables de una distribución.

**Evaluación incremental (Incremental Evaluation)**: Evaluación de una distribución modificada que reutiliza componentes no afectados por el cambio.

**Distancia entre distribuciones (Layout Distance)**: Medida de diferencia entre las asignaciones de dos distribuciones compatibles.

**Ejecución de optimización (Optimization Run)**: Búsqueda identificable con entradas, configuración, condiciones de ejecución y resultados propios.

**Corpus de optimización (Optimization Corpus)**: Corpus utilizado para orientar la búsqueda de distribuciones.

**Corpus de validación (Validation Corpus)**: Corpus independiente del utilizado para orientar la búsqueda, empleado para comprobar la generalización de los resultados.

**Experimento de ablación (Ablation Experiment)**: Comparación controlada de configuraciones con y sin un componente de evaluación para estimar su contribución.

## Organización de recursos y edición

**Biblioteca de recursos (Resource Library)**: Colección local de recursos reutilizables en distintos proyectos.

**Proyecto (Project)**: Conjunto organizado de recursos, configuraciones, evaluaciones y ejecuciones relacionados con un objetivo.

**Versión de recurso (Resource Version)**: Estado identificable e inmutable de un recurso utilizado en una evaluación o ejecución guardada.

**Borrador (Draft)**: Estado editable de un recurso que aún no se ha fijado como versión para una ejecución.

**Paquete de proyecto (Project Package)**: Conjunto portable de los recursos y resultados seleccionados que pertenecen a un proyecto.

**Estado de modificadores (Modifier State)**: Conjunto de modificadores activos que determina, junto con las capas, las acciones disponibles para una posición.

**Superposición de información (Overlay)**: Representación visual de una propiedad estadística, ergonómica o de restricciones sobre la geometría o distribución.

## Métricas operativas y comparación

**Ventana elegible (Eligible Window)**: Secuencia o par de eventos que cumple los requisitos de ámbito y longitud de una métrica.

**Weak Redirect**: Cambio de dirección anatómica dentro de una mano sin participación del índice ni del pulgar.

**Reach Distance**: Suma de distancias desde la posición de reposo del dedo hasta las posiciones activadas.

**Estimated Finger Travel**: Recorrido estimado de los dedos, incluyendo retornos y correcciones según el modelo de movimiento.

**Familia de costes (Cost Family)**: Grupo de componentes de coste que representan propiedades ergonómicas relacionadas.

**Assignment Distance**: Medida de diferencia entre asignaciones de distribuciones compatibles.

**Frequency-weighted Distance**: Medida de diferencia entre distribuciones que pondera las asignaciones modificadas según su frecuencia de uso.

## Integridad y comparabilidad

**Límite de segmento (Segment Boundary)**: Separación explícita dentro del texto procesado que impide formar ventanas estadísticas que la atraviesen.

**Preserve**: Conservación de un grafema en el texto procesado.

**Remove**: Exclusión de un grafema permitiendo continuidad entre sus vecinos.

**Boundary**: Exclusión de un grafema conservando una interrupción de continuidad.

**Estadística no disponible (Unavailable Statistic)**: Patrón o familia cuya frecuencia no fue calculada o cuyo denominador no existe; no equivale a cero observado.

**Cobertura parcial (Partial Coverage)**: Capacidad de producir solo una parte de los grafemas del corpus mediante las rutas admitidas.

**Ámbito de evaluación (Evaluation Scope)**: Selección de eventos elegibles sin nuevas adyacencias: Full incluye controles independientes y rutas de texto, Text incluye rutas textuales completas y Alphabetic solo rutas de grafemas clasificados alfabéticos según la convención Unicode registrada.

**Escala de referencia (Reference Scale)**: Valor positivo fijo que expresa la magnitud de referencia de un componente de coste.

**Candidata factible (Feasible Candidate)**: Distribución que satisface todas las restricciones obligatorias del problema.

**Diversidad de candidatas (Candidate Diversity)**: Grado de diferencia entre las asignaciones de las distribuciones conservadas como resultados.

## Rutas, particiones y comparación (ronda 10)

**Ruta sin contexto (Context-free Route)**: Ruta fija que produce un grafema desde el estado base y lo restaura al terminar.

**Partición de corpus (Corpus Partition)**: Subconjunto disjunto de documentos completos del corpus con perfil estadístico propio; no confundir con pliegue de validación (D-104).

**Bootstrap pareado (Paired Bootstrap)**: Remuestreo de las mismas unidades de corpus para estimar la variabilidad de una diferencia entre distribuciones.

**Diferencia no concluyente (Inconclusive Difference)**: Diferencia cuyo intervalo de remuestreo incluye cero, sin demostrar equivalencia.
_Avoid_: Diferencia indistinguible (Indistinguishable Difference).

**Política de pulgares (Thumb Policy)**: Regla de inclusión o exclusión de activaciones de pulgar en métricas de ritmo y equilibrio de mano.

**Vista comunitaria (Community View)**: Conjunto descriptivo de métricas con definiciones alineadas con una herramienta de referencia externa.

**Restricción de umbral (Threshold Constraint)**: Límite inferior o superior de una métrica que se exige o se penaliza según su tipo.

**Análisis de sensibilidad (Sensitivity Analysis)**: Estudio de la variación de resultados o rankings al modificar parámetros del modelo.

## Particiones finas y decisiones técnicas (ronda 11)

**Pliegue de validación (Validation Fold)**: Grupo disjunto obtenido por fusión de particiones completas para separar entrenamiento y validación.

**Normalización base (Base Normalization)**: Normalización obligatoria de codificación, NFC, saltos de línea y BOM inicial junto con límites de extractor, previa a transformaciones opcionales.

**Huella documental (Document Fingerprint)**: Hash de la serialización canónica de la normalización base, distinto del índice de partición.

**Identificador de partición (Partition ID)**: Índice de un grupo de almacenamiento derivado de la huella y K, que puede ser compartido por documentos diferentes.

**Decisión técnica provisional (Provisional Technical Decision)**: Elección técnica revisable identificada por TP, con estado, momento y criterio de resolución registrados.

**Margen práctico (Practical Margin)**: Diferencia positiva máxima predeclarada en las unidades de una métrica para evaluar equivalencia según el intervalo de remuestreo.

**Posición de pulgar compartido (Shared-thumb Position)**: Posición marcada como potencialmente alcanzable por ambos pulgares, sin imponer la digitación.

**Concentración de particiones (Partition Concentration)**: Diagnóstico descriptivo del desequilibrio de tamaños de particiones, no tamaño muestral independiente.
