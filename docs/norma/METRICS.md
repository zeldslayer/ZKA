# Catálogo matemático — v1.2

## 1. Corpus y ventanas

Para cada segmento de longitud l, el total de n-gramas es max(0,l−n+1). Sumar entre segmentos y documentos. Para skipgram de distancia d (número de grafemas intermedios, d≥1), total max(0,l−d−1). El patrón conserva extremos ordenados, no los elementos intermedios. Las ventanas se solapan. Conteos originales enteros exactos; porcentaje 100·C/T si T>0; tasa por grafema C/N si N>0. Si la familia fue calculada y el patrón no aparece, C=0; si no fue calculada, desconocido; si T=0, porcentaje indefinido. D-020/D-065/D-073/D-083–085.

Ejemplo banana: N=6; unigramas b:1,a:3,n:2; bigramas ba:1,an:2,na:2; trigramas ban:1,ana:2,nan:1; skipgrams d=1 bn:1,aa:2,nn:1; d=2 ba:1,an:1,na:1; d=3 bn:1,aa:1. Dos documentos ab y cd generan ab,cd, nunca bc. Preserve/Remove/Boundary deben aplicarse también a skipgrams.

## 2. Corpus compuesto

Para pesos no negativos w_i normalizados a suma 1 y corpus no vacíos N_i, R(g)=Σ_i w_i C_i(g)/N_i. Para familia con T_i ventanas: F(g)=100·R(g)/(Σ_i w_i T_i/N_i), si denominador positivo. Suma directa: w_i=N_i/ΣN_i. No redondear al guardar; visualización hasta 8 decimales, notación científica si necesaria. Un corpus con peso cero no aporta y no requiere denominador; peso positivo y N=0 es inválido. No combinar familias desconocidas como si fueran ceros. Guardar originales y pesos. Para tasas físicas, agregar numeradores por grafema antes de calcular porcentajes o penalizaciones no lineales (D-086). Por ejemplo, carga izquierda global = Σ w_i A_izq,i/N_i dividido por Σ w_i A_total,i/N_i; no promediar porcentajes si KPG difiere. Penalizaciones individuales ponderadas opcionales.

## 3. Modelo básico y elegibilidad

Cada activación tiene posición p, dedo f (identidad mano+tipo), mano h, rango r local. LP/LR/LM/LI/LT y RP/RR/RM/RI/RT; rangos meñique 0, anular 1, medio 2, índice 3, pulgar 4. Las etiquetas L/R distinguen identidades aun con mismo rango. En V2 cada grafema accesible tiene una ruta fija sin contexto (§3.1); duplicados requieren ruta fija declarada. Grafemas inaccesibles interrumpen ventanas. Full/Text/Alphabetic se definen en §3.2 (D-098). El criterio detallado de clasificación de controles y acordes en V4 deberá especificarse antes de su implementación. En el modelo directo las condiciones son exactas si los perfiles conservan la información de elegibilidad; con estados, rutas adaptativas o macros, un perfil de n-gramas puede no bastar. No mostrar aproximaciones como exactas.

Sea A número de activaciones, G número de grafemas efectivamente producidos; B, T y S_d denominadores de ventanas físicas elegibles de bigramas, trigramas y skipgrams de distancia d. Para cada evento de conteo E: mostrar E, 100E/denominador correspondiente y 1000E/G cuando exista. Sin denominador, indefinido. Para comparaciones restringidas, mismo conjunto de grafemas y política; mostrar también cobertura original. La puntuación parcial no se compara directamente con cobertura plena.

| Métrica | Condición o fórmula | Denominador principal |
|---|---|---|
| SFB | f1=f2 y p1≠p2 | B |
| SKB | p1=p2 (sin importar dedo) | B |
| SFS(d) | f1=f2 con d activaciones intermedias; separar p1=p2 y p1≠p2 | S_d |
| Alternation | h1≠h2 | B |
| Same Hand | h1=h2 | B |
| Inward Roll n=2,3 | misma mano, rangos estrictamente crecientes | ventanas de orden n |
| Outward Roll n=2,3 | misma mano, rangos estrictamente decrecientes | ventanas de orden n |
| Redirect | tres activaciones misma mano, (r2−r1)(r3−r2)<0 | T |
| Weak Redirect | redirect sin índice ni pulgar | T |
| Alternación completa | h1≠h2 y h2≠h3 | T |
| Dos y cambio | h1=h2≠h3 | T |
| Cambio y dos | h1≠h2=h3 | T |
| Una mano | h1=h2=h3 | T |
| Finger Load | activaciones del dedo / A | A |
| Full Hand Balance | activaciones de la mano / A | A (todas las activaciones elegibles del ámbito) |
| Non-thumb Hand Balance | activaciones de la mano sin pulgares / A sin pulgares | A sin pulgares |
| Thumb Load | activaciones de pulgar, por pulgar y total / A | A |
| KPG | A/G | G |
| Cobertura por ocurrencias | ocurrencias producibles / ocurrencias requeridas, reportar también corpus original | grafemas del universo declarado |
| Cobertura única | grafemas únicos producibles / grafemas únicos del universo declarado | grafemas únicos |
| Alt-fingering | activaciones con dedo distinto del predeterminado | A |

Las categorías de ritmo de mano particionan trigramas elegibles; otras métricas pueden solaparse. Rolls con pulgar se desglosan. Rolls de longitud >3 solo por secuencia, no estimar a partir de frecuencias agregadas. ALT+Same Hand=100% con denominador idéntico y manos determinadas. Ejemplos QWERTY tradicional: de=SFB; ee=SKB; doe=SFS d1 distinto; eoe=SFS d1 igual; fj=ALT; sdf=inward; fds=outward; sfd=redirect; sds=redirect+SFS; sde no roll. Usar las identidades de dedo, no letras QWERTY codificadas en la lógica.

### 3.1 Rutas sin contexto (D-094)

Una ruta R(g) contiene una secuencia ordenada no vacía de Key Down y los Hold/Key Up/composición necesarios para emitir exactamente g desde estado base y restaurarlo. Registrar ruta, política y resolución determinista; no inventar orden para acordes simultáneos. Ejemplos: A=[Shift_R,a], á=[tecla muerta ´,a], Shift+AltGr cuando ambos modificadores y tecla final son alcanzables con dedos distintos durante el mantenimiento. Preferir modificador de mano opuesta; si ninguna ruta válida, grafema inaccesible. Si ambas manos válidas y no hay preferencia definida, aplicar la política que se resuelva en TP-018. V4 añade rutas con estado; la modalidad rápida se conserva. ABC requiere seis activaciones con Shift por grafema, frente a cuatro con Shift mantenido; declarar limitación.

Para n=1,2,3 y rutas fijas, descomponer cada ventana física por el número de grafemas que abarca: (1) ventanas internas de R(g) multiplicadas por C(g); (2) ventanas que cruzan exactamente una unión, multiplicadas por C(g,h); (3) ventanas que cruzan dos uniones, multiplicadas por C(g,h,j), con ruta central de longitud 1 para n=3. Enumerar solo ventanas que intersectan todas las rutas del patrón; no contar una ventana más de una vez. Las rutas inaccesibles, grafemas filtrados y eventos Boundary impiden cruzar la interrupción. Los denominadores son las sumas de ventanas elegibles, no tasas textuales reutilizadas. Esto da conteos enteros exactos de activaciones y ventanas físicas hasta orden 3, también SFS d1 mediante extremos de trigramas físicos. A/G usa grafemas producidos, no requeridos; informar cobertura aparte.

SFS d≥2: exacto desde skipgrams textuales de la misma distancia si todas las rutas son unitarias y ningún filtro/inaccesible puede interrumpir ventanas sin información registrada; también exacto desde expansión secuencial si existe texto y política fija. En otro caso no disponible como métrica exacta. La aproximación experimental por extremos (último Key Down de g1, primero de g2, skipgram textual d) ignora longitudes intermedias y puede ignorar límites no observables en los extremos; etiquetar `aproximado`, método y denominador textual, no usar por defecto como SFS físico ni para restricciones duras. Si los límites no pueden comprobarse, declarar esa limitación. No tratar aproximación como cero.

### 3.2 Ámbitos y pulgares (D-097/D-098)

- Text: activaciones pertenecientes a rutas de grafemas producidos, incluidos modificadores, espacio, LF y puntuación.
- Full: Text más controles sin grafema asociado (V4).
- Alphabetic: ruta completa si el primer punto de código del grafema extendido cumple la propiedad derivada Unicode Alphabetic; los demás grafemas son Boundary. Registrar versión Unicode. Es una convención, no una clasificación lingüística universal. En V4, atribuir modificadores sostenidos a múltiples grafemas sin duplicar activaciones; regla exacta TP-019.

Política `thumb_policy` registrada: `include` predeterminada para ALT, Same Hand, categorías de ritmo por mano, rolls y redirects; para equilibrio seleccionar Full Hand Balance o Non-thumb Hand Balance según la política; `exclude` retira activaciones de pulgar como Boundary en ventanas de esas métricas, nunca une vecinos. La política DEBE seleccionar la vista de equilibrio pertinente sin redefinir las tres métricas: Full Hand Balance y Thumb Load conservan A; Non-thumb Hand Balance usa A sin pulgares. (D-108) Mostrar Full Hand Balance, Non-thumb Hand Balance y Thumb Load (por pulgar y total) en el mismo ámbito declarado; desglosar rolls/redirects con pulgar. SFB, SKB, SFS y Finger Load no cambian con thumb_policy, siempre conservan pulgares elegibles según el ámbito. KPG tampoco cambia por esta política de ritmo. Denominador cero: indefinido.

Con `include`, si una posición `shared_thumb` tiene activaciones elegibles, el evaluador DEBE avisar de la dependencia de la digitación. DEBE comparar, cuando sea válido, el escenario fijo asignado y otro con pulgar contrario para ALT, Same Hand, Full Hand Balance, SFB/SFS y Finger Effort (D-107). Mantener corpus, ámbito y perfil; recalcular rutas y elegibilidad si corresponde, informar cobertura y no comparar directamente coberturas distintas. Si el escenario no es válido o una métrica no es estimable, DEBE indicarlo, sin inventar resultados. `exclude` no emite este aviso de ritmo. Las posiciones compartidas indican accesibilidad potencial, no prescriben digitación; no es digitación adaptativa.

### 3.3 Vista comunitaria (D-099)

| Métrica secundaria | Equivalencia preliminar |
|---|---|
| community.roll_in / roll_out | Trigrama con dos activaciones consecutivas de una mano, dedos distintos, tercera de la otra; incluir 2+1 y 1+2 y ambas manos; rango determina dirección |
| community.onehand_in / onehand_out | Roll canónico n=3 |
| community.alternate | Alternación completa |
| community.redirect / bad_redirect | Redirect / Weak Redirect, sujeto a concordancia |

QWERTY sdk: roll_in, no roll canónico n=3; sdf: onehand_in y roll canónico n=3. Definiciones y denominadores definitivos (TP-022) se contrastan con commit del oráculo D-100; divergencias se documentan y no modifican métricas canónicas. Solo descriptiva salvo configuración explícita; evitar doble conteo.

## 4. Distancia, alcance y transiciones

Todo en u. Centro de posición p, reposo h_f. Distancia euclidiana d(a,b)=sqrt((ax−bx)^2+(ay−by)^2). Reach=Σ d(p,h_f). Viaje estimado con retorno al reposo =2·Reach. Corrección por transiciones consecutivas del mismo dedo: Δ=d(p1,p2)−d(p1,h_f)−d(h_f,p2). Aplicar inicialmente a SFB; el tratamiento de SKB y reposo repetido (TP-023) debe estar explícito en el perfil/modelo antes de codificar (no asumir que una tecla repetida recorre físicamente ida y vuelta). No corregir dos veces el mismo tramo. Ejemplo h=(0,0), p1=(0,1), p2=(1,0): Reach=2u, retorno=4u, corrección sqrt(2)−2, viaje corregido=2+sqrt(2) u. No representa movimiento observado.

LSB y Scissors: para dedos distintos de la misma mano, en coordenadas locales, Δx_rel=(x2−x1)−(h2x−h1x), Δy_rel análogo. LSB considera aumento de separación lateral; scissor diferencia longitudinal de extensión/flexión. Umbrales según TP-023 y severidad 0–3 específicos por par y matriz de transición editable. Debe fijarse convención de signo/orden y tratamiento de pulgares antes de implementación; no convertir arbitrariamente |Δx| en estiramiento (también puede ser contracción). Los ejemplos be, cw, ex son casos de referencia QWERTY, no evidencia clínica. Costes por dedo, posición, transición y hold independientes; carga objetivo configurable por mano/dedo, asimetría permitida. No usar mm, altura ni switches.

## 5. Escritura avanzada

Key Down cuenta una activación, Key Up no; Hold se mide inicialmente por acciones durante mantenimiento; Chord preserva simultaneidad sin orden arbitrario. No permitir que un dedo mantenga una tecla y active otra simultáneamente. La política define estado inicial y retorno al estado de referencia al final del documento (contar activaciones reales de restauración, no liberaciones). ABC con Shift mantenido: cuatro activaciones, tres grafemas, KPG=4/3; con Caps Lock activar/desactivar: cinco activaciones, KPG=5/3 si la ruta lo permite. No inferir tiempos de un texto. Las transiciones entre grupos simultáneos (TP-030) necesitan regla explícita y un denominador elegible, no serialización inventada. Rutas predeterminadas, mínimas activaciones o mínimo coste, política registrada. Evaluación secuencial requiere conservar o recuperar texto; estadística agregada insuficiente para estados de duración variable.

## 6. Coste, restricciones y diversidad

C(L)=Σ_i w_i c_i(L), con c_i=T_i(m_i)/s_i; s_i>0 escala fija, T_i transformación explícita para minimizar (p.ej. desviación respecto a objetivo o déficit de una propiedad deseada), pesos no negativos y familias configurables. No usar extremos dinámicos de candidatos. Preferir costes por grafema; conservar porcentajes descriptivos. Mostrar componentes y advertir redundancia entre ALT/Same Hand o alcance/SFB/transición. Métricas no disponibles con peso positivo requieren bloquear o configurar explícitamente otro perfil; no convertirlas silenciosamente en cero. Restricciones duras filtran factibilidad; blandas tienen coste documentado. Perfil numérico según TP-017; no hay pesos fisiológicamente validados.

Distancia de Hamming normalizada: D(A,B)=número de asignaciones distintas/número de slots comparables, en geometría/estados compatibles. Variante ponderada por frecuencia del grafema cuya asignación cambia; duplicados deben considerar conjuntos de rutas, definición detallada TP-020. No equivale a horas de aprendizaje. Diversidad mínima configurable sin perder mejor candidato. Si no hay slots comparables, no definida. Experimentos de ablación para SFS por distancia, detalle secuencial, órdenes superiores, costes de dedo y transiciones; comparar generalización y concordancia, no solo mejora del coste propio.

### 6.1 Umbrales y sensibilidad (D-102)

Umbral m≤v o m≥v: duro exige cumplimiento en todas las candidatas publicadas como factibles; permitir estados temporalmente inviables durante búsqueda solo con política documentada y estrategia de recuperación/factibilidad inicial (TP-031). No relajar bloqueos estructurales. Blando: coste proporcional a max(0,m−v)/s o max(0,v−m)/s, respectivamente, con escala s>0 y peso fijo. Métrica no disponible o aproximada no demuestra factibilidad de un umbral duro. D-090 distingue imposibilidad probada de búsqueda sin solución encontrada.

Sobre N candidatas factibles y suficientemente diversas ya encontradas, recalcular el objetivo (sin reoptimizar) con perturbaciones individuales y aleatorias independientes uniformes configurables según TP-010, semilla registrada. Mantener pesos cero desactivados; su inclusión requiere ablación. Registrar N, perturbaciones, escalas, política de empates y ranking original. Informar fracción de primer puesto y Kendall τ-b medio frente al ranking original, con empates; si τ-b es indefinida, declararlo. El tratamiento de empates y tolerancia se rige por TP-006; DEBE registrar también empates. Escalar todos los pesos positivos por igual conserva ranking si se escalan coherentemente todas las penalizaciones. No es probabilidad de superioridad ergonómica ni reemplaza búsqueda con nuevos pesos.

## 7. Incertidumbre de comparación (D-095/D-096/D-104/D-107)

Cada corpus DEBE registrar perfiles por partición, tamaños y denominadores; el agregado es la suma exacta. La comparación DEBE informar diferencia observada sobre el corpus íntegro. Sean M las particiones con grafemas procesados positivos. Para cada réplica, remuestrear M índices con reemplazo entre esas M particiones (no pliegues ni particiones vacías), con los mismos índices para ambos layouts. R, percentiles y cuantiles se rigen por TP-009; registrar semilla y método. DEBE sumar conteos y recalcular tasas y métricas no lineales (D-086), no promediar porcentajes. DEBERÍA reutilizar contribuciones suficientes por partición cuando sean matemáticamente válidas, sin cambiar exactitud. Corpus compuesto: remuestrear por componente de peso positivo y mezclar tasas por grafema con pesos fijos D-073. Si algún componente tiene M<2, la incertidumbre de la mezcla no es estimable. Réplicas indefinidas: aplicar TP-005, no imputar ceros.

DEBE informar K, F cuando se configure, M, documentos importados y únicos, tamaños reales y réplicas válidas/indefinidas. El diagnóstico descriptivo de concentración K_balance=(Σ N_k)^2/Σ N_k² (N_k grafemas de partición) se calcula por corpus si el denominador es positivo. M y K_balance NO DEBEN presentarse como número de observaciones independientes; tamaños, dependencia y duplicados limitan el alcance. Etiqueta exploratorio según TP-021; pocas unidades o concentración fuerte requieren advertencia. Más réplicas no añaden observaciones. No afirmar que diez grupos siempre producen intervalos estrechos ni generalización al idioma, comodidad o inferencia postselección. La validación cruzada DEBE usar pliegues fusionados f=k mod F, con tamaños y elegibilidad registrados; no equivale al remuestreo de particiones. Mantener privacidad de estadísticas desagregadas.

Dirección: intervalo enteramente favorable/desfavorable = mejora/empeoramiento consistente en remuestreo (según dirección de métrica); incluye cero = diferencia no concluyente. Si intervalo no disponible, dirección inferencial no estimable (mostrar diferencia observada cuando definida).

Relevancia práctica, dimensión independiente: cada métrica PUEDE declarar y registrar antes de comparar un margen m>0 en sus propias unidades (TP-011). Si el intervalo bootstrap del 95 % está íntegramente en [−m,+m], etiquetar «equivalente en la práctica según el intervalo de remuestreo (margen m)»; si sale del margen, «equivalencia no establecida»; sin margen, «no evaluada»; si intervalo no disponible, «no estimable». Una diferencia consistente puede ser prácticamente equivalente. Conservar etiqueta exploratorio en ambas dimensiones cuando corresponda. NO DEBE presentarse como prueba TOST formal ni equivalencia ergonómica demostrada.
