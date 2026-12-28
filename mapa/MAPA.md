# Mapa maestro — Zeldslayer Keyboard Analyzer (nombre de trabajo)

Etiqueta: `wayfinder:map`  
Estado: abierto (mapa V1–V4; planificación V1 cerrada)  
Tracker: Markdown local; tickets hijos en `tickets/`.  
Base normativa: `diseno-teclado-v1.2.zip` (sin modificar).

## Destination

Dejar trazado el camino de desarrollo de V1–V4 conforme a la especificación v1.2 aprobada, concretando por versión los contratos, decisiones y criterios de aceptación. V3 es el MVP completo; V4 amplía el modelo de escritura. La autorización de implementación es independiente; el mapa por defecto planifica, no entrega código del producto.

## Notes

- Consultar Wayfinder, Grilling y Domain Modeling cuando corresponda. Usar los términos del GLOSSARY.md vigente; acuerdos D-001–D-108 prevalecen sobre TP revisables.
- [Encuadre y aprobaciones](APROBACIONES.md): registro de Q1–Q47 resueltas; Q42 modifica la autonomía de Q3; Q43 autorizó U1, Q45 la acepta y Q46 autoriza U2.
- Iniciar pruebas con corpus individual, incluyendo uno y varios documentos; después composición plana. No excluir F05 de V1. Exactitud de referencia antes de optimizar.
- Cada versión exige prueba real en Windows 10 x64 limpio, offline y sin administrador. Un prototipo no es aceptación del producto.
- Los tickets abiertos se consultan en `tickets/`. Frontera: abiertos, no asignados, sin dependencias abiertas. Reclamar antes de resolver; registrar resolución en el propio ticket, cerrar y añadir enlace a Decisions so far. Un ticket humano por sesión; investigación puede hacerse en paralelo cuando exista esa capacidad.
- TP que requieren mediciones del producto no se confirman por documentación; registrar evidencia y estado real. No condicionar la autorización inicial a una prueba del producto aún inexistente.

## Decisions so far

- [Contrato de extracción y Unicode](tickets/01.md): contrato técnico candidato; investigación cerrada, políticas visibles tratadas en ticket separado; TP-026 todavía provisional.

- [Políticas visibles de extracción y transformación](tickets/13.md): literalidad de Markdown/código, resegmentación tras Remove y política de codificaciones aprobadas por el usuario.

- [Identidad documental y huella base](tickets/02.md): contrato candidato KLS-FP/1 con framing inequívoco y SHA-256; vectores comprobados, TP-002 provisional.

- [Contrato de conteos, ventanas y disponibilidad](tickets/03.md): u64 comprobado, familias explícitas, tasas derivadas e invariantes; referencia experimental, TP-003/026 provisionales.

- [Contrato del corpus individual y perfiles](tickets/04.md): perfiles publicados inmutables, retención opcional independiente, reimportación verificable, edición exacta, importación atómica y protección de dependencias; Q13–Q18 aprobadas.

- [Persistencia de estadísticas y particiones](tickets/05.md): prototipo realizado; Q19–Q21 aprobadas; SQLite disperso candidato, TP-003/016/026 provisionales.

- [Calibración de K y F](tickets/06.md): Q22–Q23 aprobadas; defaults iniciales y diagnósticos; TP-001/012/021 provisionales.

- [Contrato de composición de corpus](tickets/07.md): Q24–Q29 aprobadas; compatibilidad, pesos, disponibilidad, solapamientos, remuestreo y coherencia de pliegues.

- [Advertencia de representatividad](tickets/08.md): reglas candidatas transparentes por tamaño, peso y concentración; calibración por dominio y referencia independiente; TP-025 provisional.

- [Entorno de desarrollo y validación portable](tickets/11.md): MSVC x64, estrategia de build offline y protocolo de prueba limpia definidos como candidatos; acceso ejecutable separado en tarea; TP-027/028 provisionales.

- [Contratos de CLI y formatos de intercambio](tickets/10.md): Q31–Q36 aprobadas, Q35 desglosada; [matriz CSV/TSV](research/validacion-csv-tsv.md), validación de producto pendiente.

- [Aprovisionar entorno ejecutable](tickets/14.md): oráculo y dependencias disponibles; ruta de Windows limpio identificada, VM condicionada a habilitar SVM y disponibilidad de medio/licencia; T-101.1 pendiente.

- [Concordancia de conteos externa](tickets/09.md): fixture y protocolo disponibles, 13/13 mapas auditados; T-100.1 del producto y TP-007/022 pendientes.

- [Contrato de aceptación y autorización de implementación V1](tickets/12.md): Q37–Q42 resueltas con confirmación previa para correcciones, optimizaciones y refactorizaciones; nombre de trabajo propuesto registrado.

## Sesión activa

Planificación V1 cerrada: 14/14 tickets, ninguno abierto ni bloqueado. U1 aceptada formalmente por Q45 con los límites de r51/r52; [registro de aceptación](implementation/U1-ACEPTACION-FORMAL.md). U2 autorizada por Q46; Q47 aprobada, [contrato y primer RED U2.1a preparados](implementation/U2-01a-RED.md), pendientes de ejecución. U3–U9 no autorizadas. El mapa global V1–V4 sigue abierto.

## Not yet specified

- V1: U1 aceptada en su alcance; U2 autorizada, contrato de prueba aprobado por Q47 y RED U2.1a preparado; U3–U9, calibración y pruebas de producto pendientes.
- V2: geometrías, digitación, rutas fijas, selección GUI/ADR 0025, métricas y concordancia, bootstrap y equivalencia práctica; precisar tickets al estabilizar contratos V1.
- V3: factibilidad, SA/HC, incrementalidad, diversidad, reproducibilidad, validación y sensibilidad; depende de evaluador V2.
- V4: estados, capas, rutas contextuales, atribución de modificadores y evaluación secuencial; depende de rutas y contratos V2/V3.
- Ampliaciones de extracción de alta prioridad (DOCX, PDF textual, HTML) fuera del criterio de cierre inicial de V1; calendarización posterior sin eliminar prioridad aprobada.
- Nombre de trabajo propuesto: Zeldslayer Keyboard Analyzer (antes Keyboard Layout Studio/KLS); nombre definitivo y licencia antes de publicación (TP-013). Véase [contrato de aceptación](tickets/12.md).

## Out of scope

- V5 como entrega de este mapa; no se elimina del roadmap original.
- Firmware, diseño físico automatizado, servicios remotos y demás exclusiones de SPEC §1.
- Programación del producto sin autorización expresa. Prototipos de decisión no equivalen a implementación definitiva.

## Revisión 14 — representatividad

Investigación cerrada; contrato candidato y pruebas exploratorias en [informe](research/representatividad.md). Q1–Q29 sin cambios; TP-025 provisional.

## Revisión 15 — concordancia externa parcial

[Investigación](research/concordancia-externa.md): fuente examinada, protocolo candidato y comparación auxiliar 11/11; no se ha ejecutado Oxeylyzer ni obtenido corpus público fijo. No se cierra el ticket. Dependencia nueva del entorno de desarrollo. Q1–Q29 sin cambios.

## Revisión 16 — entorno

[Informe](research/entorno-desarrollo.md). Investigación cerrada; aprovisionamiento operativo separado, no ejecutado. Q1–Q29 sin cambios.

## Revisión 17 — CLI e intercambio

Q30 aprobada; sin aprovisionamiento efectivo. Q31–Q36 en discusión en [ticket CLI](tickets/10.md); 10 cerrados de 14, 1 en discusión, 1 disponible y 2 bloqueados.

## Revisión 18 — resolución CLI e intercambio

Q31–Q36 aprobadas; Q35.1–Q35.7 aprobadas, Q35.6 con matriz de programas seleccionados. Véase [ticket CLI](tickets/10.md). 11 cerrados de 14, 1 disponible (aprovisionamiento), 2 bloqueados (concordancia externa y autorización V1). No se ha ejecutado ninguna prueba nueva ni confirmado TP-026. No se autoriza implementación.

## Revisión 19 — aprovisionamiento en curso

[Guía de diagnóstico y prueba mínima](research/aprovisionamiento-windows.md). 11 de 14 cerrados, 1 tarea en curso, 2 bloqueados. No se ha instalado ni ejecutado nada en el equipo del usuario; sin nueva aprobación ni autorización de implementación.

## Revisión 20 — evidencia de entorno

[Evidencia](research/evidencia-aprovisionamiento.md): 4 de 6 etapas de aprovisionamiento completadas según registros del usuario; 11/14 tickets cerrados, 1 en curso, 2 bloqueados. Pendiente oráculo y ruta Windows limpio.

## Revisión 21 — oráculo aprovisionado

[Evidencia](research/evidencia-aprovisionamiento.md): 5/6 etapas completadas; 11/14 tickets cerrados, 1 en curso y 2 bloqueados. Último paso de aprovisionamiento: identificar ruta de prueba limpia. Q1–Q36 sin cambios; implementación no autorizada.

## Revisión 22 — aprovisionamiento resuelto

12/14 tickets cerrados, 1 disponible (concordancia externa), 1 bloqueado (autorización V1). Ruta de aceptación limpia identificada, no ejecutada; host actualizado a Ryzen 9 5900X, SVM desactivada. Q1–Q36 sin cambios; implementación no autorizada.

## Revisión 23 — concordancia en curso

12/14 cerrados, 1 en curso, 1 bloqueado. Harness candidato para obtener mapas enteros y compararlos con el contador independiente; pendiente ejecución. Q1–Q36 sin cambios; implementación no autorizada.

## Revisión 24 — resultado de concordancia comunicado

12/14 cerrados, 1 en revisión de evidencia, 1 bloqueado. [Registro de consola](research/resultado-concordancia-consola.md): 13/13 PASS reportados por el usuario; falta adjuntar evidence.zip para verificar mapas y manifiesto. Q1–Q36 sin cambios; implementación no autorizada.

## Revisión 25 — concordancia externa resuelta

13/14 tickets cerrados (92,9 %), 1 disponible y ninguno bloqueado. [Auditoría](research/auditoria-concordancia.md) realizada sobre evidencia adjunta; entradas del corpus no incluidas, revalidarlas al ejecutar T-100.1. Q1–Q36 sin cambios; implementación no autorizada.


## Revisión 26 — contrato de aceptación en discusión

13/14 tickets cerrados, 1 en discusión y ninguno bloqueado. [Contrato de aceptación y autorización de implementación V1](tickets/12.md): propuestas Q37–Q42, matriz de verificación y separación de autorización/aceptación. Q1–Q36 conservadas; ninguna aprobación nueva, TP confirmado ni implementación autorizada.


## Revisión 27 — planificación V1 concluida

14/14 tickets V1 cerrados (100 % de planificación V1, no de implementación ni del mapa global). Q37–Q42 resueltas; nombre de trabajo y autonomía modificada en [resolución](tickets/12.md). Próximo paso: autorización explícita y separada de U1. Sin implementación autorizada, aceptación de producto ni TP confirmados.


## Revisión 28 — inicio autorizado de U1

14/14 tickets de planificación V1 cerrados, sin reabrir el mapa. Q43 aprobada: [arranque de U1](implementation/ARRANQUE-U1.md), repositorio inicial privado preparado como entrega separada. Q44 pendiente: confirmar interfaces de prueba antes del primer ciclo TDD. No hay pruebas de producto ejecutadas ni aceptación de U1/V1; U2–U9 sin autorización.


## Revisión 29 — primer ciclo TDD de U1

Q44 aprobada. [Primer ciclo de unigramas](implementation/U1-01-RED.md): test único escrito, sin ejecución Rust y sin implementación GREEN. Planificación V1 sigue cerrada; Q42 y los límites de Q43 vigentes.


## Revisión 30 — RED confirmado, candidato GREEN

[Registro U1.1](implementation/U1-01-GREEN-CANDIDATO.md): un test ejecutado con el fallo intencional previsto; primera implementación mínima preparada, GREEN pendiente de ejecución. Planificación V1 14/14 cerrada, Q42–Q44 vigentes. No se amplía autorización ni se confirma TP.


## Revisión 31 — GREEN de U1.1 observado; RED de U1.2 preparado

[GREEN U1.1](implementation/U1-01-GREEN.md): 1/1 test superado, lock y test sin cambios según registro del usuario. [U1.2 RED](implementation/U1-02-RED.md): nueva prueba NFC/EGC y stub sin ejecución. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni nuevos TP.

## Revisión 32 — RED confirmado y candidato GREEN de U1.2

[Registro U1.2](implementation/U1-02-GREEN-CANDIDATO.md): regresión U1.1 superada y RED válido según consola; implementación inicial NFC/EGC preparada. GREEN pendiente. Planificación V1 14/14 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 33 — GREEN U1.2 confirmado; RED U1.3 preparado

[GREEN U1.2](implementation/U1-02-GREEN.md): 2 pruebas de integración superadas según consola. [U1.3 RED](implementation/U1-03-RED.md): nuevo caso de normalización de saltos de línea por segmento, sin ejecución ni cambios al código existente. Planificación V1 14/14 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 34 — RED U1.3 observado y candidato GREEN

[Registro U1.3](implementation/U1-03-GREEN-CANDIDATO.md): regresión 2/2, fallo de aserción previsto; conversión CRLF/CR→LF por segmento preparada. GREEN pendiente. Planificación V1 14/14 cerrada, Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 35 — GREEN U1.3 confirmado; RED U1.4 preparado

[GREEN U1.3](implementation/U1-03-GREEN.md): 3/3 pruebas según consola. [U1.4 RED](implementation/U1-04-RED.md): reglas y Q11, prueba nueva e interfaz mínima, sin motor de filtros ni ejecución. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 36 — RED U1.4 confirmado; candidato GREEN

[Registro U1.4](implementation/U1-04-GREEN-CANDIDATO.md): tres regresiones distintas superadas antes y después de la interfaz; fallo de aserción previsto. Implementación inicial de reglas Preserve/Remove/Boundary con NFC y resegmentación posterior preparada; GREEN pendiente. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 37 — GREEN U1.4 confirmado; RED U1.5 (bigramas) preparado

[GREEN U1.4](implementation/U1-04-GREEN.md): 4/4 pruebas superadas según consola. [RED de bigramas](implementation/U1-05-RED.md): nuevo test e interfaz mínima, sin motor de bigramas ni ejecución. Trigramas en ciclo posterior. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 38 — RED de bigramas confirmado; candidato GREEN

[Registro U1.5](implementation/U1-05-GREEN-CANDIDATO.md): cuatro regresiones distintas superadas antes y después de la interfaz; fallo de aserción previsto. Conteo inicial de bigramas por segmento preparado; GREEN pendiente. Trigramas aún pendientes. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 39 — GREEN de bigramas confirmado; RED de trigramas preparado

[GREEN U1.5a](implementation/U1-05a-GREEN.md): 5/5 casos superados según consola. [RED U1.5b](implementation/U1-05b-RED.md): nuevo test y variante de familia, sin motor de trigramas ni ejecución. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 40 — RED de trigramas confirmado; candidato GREEN

[Registro U1.5b](implementation/U1-05b-GREEN-CANDIDATO.md): cinco regresiones distintas superadas antes y después de la interfaz; fallo de aserción previsto. Conteo inicial de trigramas por segmento preparado; GREEN pendiente. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 41 — GREEN de trigramas confirmado; RED de skipgrams preparado

[GREEN U1.5b](implementation/U1-05b-GREEN.md): 6/6 casos superados según consola. [RED U1.6](implementation/U1-06-RED.md): prueba de separaciones 1–4 e interfaz positiva configurable, sin contador ni ejecución. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 42 — RED de skipgrams confirmado; candidato GREEN

[Registro U1.6](implementation/U1-06-GREEN-CANDIDATO.md): seis regresiones distintas superadas antes y después de la interfaz; fallo de aserción previsto. Conteo de extremos ordenados por distancia dentro del segmento preparado; GREEN pendiente. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revisión 43 — GREEN de skipgrams confirmado; RED U1.7 preparado

[GREEN U1.6](implementation/U1-06-GREEN.md): siete casos superados según consola. [RED U1.7](implementation/U1-07-RED.md): consulta de razones exactas y disponibilidad, nuevo test y stub; pendiente ejecución. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni TP confirmados.

## Revision 44 - RED U1.7 confirmado; candidato GREEN

[Registro U1.7](implementation/U1-07-GREEN-CANDIDATO.md): fallo intencional observado; consulta de razones exactas y disponibilidad preparada. Regresiones de esta fase RED no visibles en el fragmento recibido; GREEN pendiente de ocho pruebas nombradas. Planificacion V1 cerrada; Q42-Q44 vigentes, sin aceptacion integral ni TP confirmados.

## Revisión 45 — GREEN U1.7 confirmado y verificación U1.8

[GREEN U1.7](implementation/U1-07-GREEN.md): 8/8 pruebas nombradas superadas según consola. [U1.8](implementation/U1-08-VERIFICACION.md): prueba de distancias extremas de skipgram y regresiones nominales preparada, sin cambios de motor. Planificación V1 cerrada; Q42–Q44 vigentes. Sin aceptación ni TP confirmados.

## Revisión 46 — distancias extremas verificadas; razones extremas preparadas

[U1.8: evidencia y razones extremas](implementation/U1-08-RAZONES-EXTREMAS.md): 9/9 pruebas nombradas superadas según consola, nueva prueba de razones exactas y regresión en debug/release preparada, sin cambios de código funcional. La ruta de error por desbordamiento de conteo se revisó estáticamente, no se ejecutó. Planificación V1 cerrada; Q42–Q44 vigentes, sin aceptación integral ni nuevos TP.


## Revisión 47 — U1.8 verificada; CLI experimental RED

[U1.8 resultado](implementation/U1-08-RESULTADO.md): diez casos distintos superados en debug y release; desbordamiento real de acumulación no ejercitado. [U1.9 RED](implementation/U1-09-RED.md): primer caso de invocación CLI, preparado sin modificar núcleo ni pruebas previas. Q42–Q44 vigentes; planificación V1 cerrada, aceptación integral y TP pendientes.

## Revisión 48 — RED de CLI confirmado; GREEN preparado

[U1.9 candidato GREEN](implementation/U1-09-GREEN-CANDIDATO.md): 10/10 regresiones y fallo intencional de la CLI observados; adaptador inicial para texto manual y unigramas preparado, pendiente ejecución de 11 casos. Q42–Q44 vigentes; sin aceptación integral ni TP confirmados.


## Revisión 49 — GREEN CLI observado; verificación adicional

[U1.9 GREEN y verificación](implementation/U1-09-GREEN-VERIFICACION.md): 11/11 casos superados según consola; tres pruebas adicionales de la CLI existente preparadas, sin cambios funcionales. U1.10 y aceptación pendientes; Q42–Q44 vigentes, sin TP confirmados.

## Revisión 50 — U1.9 verificada; U1.10 preparada

[U1.10 verificación integral](implementation/U1-10-VERIFICACION.md): 14/14 pruebas en debug y release según consola; dos pruebas nuevas de integración y concordancia sintética, pendientes de ejecución. Q42–Q44 vigentes; aceptación U1, T-100.1 completa y TP pendientes.

## Revisión 51 — U1.10 verificada y revisión formal de aceptación

[Revisión de aceptación U1](implementation/U1-REVISION-ACEPTACION.md): 16/16 casos en debug y release según consola; concordancia sintética e integración verificadas. Checkpoint privado y registro Unicode pendientes mediante [script de cierre](implementation/verificar-cierre-u1.ps1). U1 candidata a aceptación, no cerrada; U2 no autorizada; T-100.1 completa, T-101.1 y TP pendientes. Q42–Q44 vigentes.


## Revisión 52 — checkpoint privado de U1 verificado

[Cierre técnico U1 y puerta de aceptación](implementation/U1-CIERRE-TECNICO.md): versiones Unicode 18.0.0/18.0.0 registradas; ZIP privado restaurado con 16/16 en cada perfil y hashes originales intactos según consola. U1 candidata a aceptación, no cerrada formalmente. Q45 (aceptación U1) y Q46 (autorización separada U2, condicionada a Q45) propuestas; pendientes. Q42 vigente; T-100.1 completa, T-101.1 y TP pendientes.


## Revisión 53 — U1 aceptada, U2 autorizada

Q45 y Q46 aprobadas explícitamente. [Aceptación formal U1](implementation/U1-ACEPTACION-FORMAL.md) y [contrato de arranque U2](implementation/ARRANQUE-U2.md). Q42 y Q38 intactas, Q44 limitada a U1; Q47 propuesta para interfaces públicas U2 (no aprobada). No se escribe ningún código ni test U2 en esta revisión. T-100.1 completa, T-101.1, calibración y TP siguen pendientes; U3–U9 no autorizadas.


## Revisión 54 — Q47 aprobada, primer RED preparado

[U2.1a RED](implementation/U2-01a-RED.md): prueba única y stub de extracción preparados, no ejecutados. Q38/Q42 intactas, U1 cerrada, U2 activa, U3–U9 no autorizadas. No se confirma TP ni se declara GREEN.

## Revision 55 - RED U2.1a confirmado; GREEN candidato

[Registro](implementation/U2-01a-GREEN-CANDIDATO.md). Pendiente ejecucion GREEN. Q42 intacta.

- r56: U2.1a GREEN confirmado; U2.1b RED candidato (ver implementation/U2-01b-RED-CANDIDATO.md).

- r57: U2.1b RED confirmado; GREEN candidato (implementation/U2-01b-GREEN-CANDIDATO.md).

## r58 — U2.2 RED candidato
U2.1b GREEN observado: 18/18 debug y release, hash B099D0997C2E2B245B20A2EFB97C75B71ADF16BF49C9D290AB679913438B8767. U2.2 añade exclusivamente una prueba de BOM UTF-8 partido y FEFF interior, sin fijar catálogo de advertencias. RED esperado InvalidInput del extractor actual; no observado aún. Test SHA-256 760E33B367CC64935811514563538EF62EB5EDB8D186E98EA4BD36BEAB20923E. Script SHA-256 BDB5C01DDE6CD366F5E73C88FC7CA15129E39278F4602BBA4BDBB408808DB398. Q42 vigente; no nuevas aprobaciones ni GREEN.

## r59 — U2.2
RED observado: InvalidInput, exit 101; 18/18 regresiones antes y después en debug/release. GREEN candidato, no ejecutado. Solo src/import.rs cambia. SHA-256 anterior B099D0997C2E2B245B20A2EFB97C75B71ADF16BF49C9D290AB679913438B8767; candidato 732CF55A175311328297E4724517888B1DB5BA71EEF74EE6F1BDE61F9EF54339; prueba intacta 760E33B367CC64935811514563538EF62EB5EDB8D186E98EA4BD36BEAB20923E; script 7EC77ADFFBA8DCA4F1ADE147901D260F3D36794CE46003F08F097D9C24210E41. Retira una firma UTF-8 inicial y admite FEFF interior; no generaliza Unicode ni resuelve presupuestos. Q42 vigente.

## r60 — Q48 aprobada
Usuario: «Sí». Corrección exclusiva de $redHash del script GREEN U2.2. r59 detenido antes de escritura por Unexpected import.rs. RED: B099D0997C2E2B245B20A2EFB97C75B71ADF16BF49C9D290AB679913438B8767. GREEN: 732CF55A175311328297E4724517888B1DB5BA71EEF74EE6F1BDE61F9EF54339. Script corregido: 36E424689DAF5641EE3611888CC253136936479EB698D7F722D4D5D6B36BB9F1. Se conserva el script r59 como histórico (no ejecutar). Usar implementation/U2-02-GREEN-fuentes/aplicar-u2-02-green-r60.ps1. Código Rust y pruebas intactos. GREEN pendiente de ejecución Windows.

- r61: U2.2 GREEN confirmado; U2.3a RED candidato (ver implementation/U2-03a-RED-CANDIDATO.md).

# r62 — U2.3a GREEN candidato
RED observado en consola aportada: InvalidInput, exit 101, 19/19 antes y después en debug/release, archivos protegidos intactos. GREEN no ejecutado.
RED SHA-256: 732CF55A175311328297E4724517888B1DB5BA71EEF74EE6F1BDE61F9EF54339
GREEN SHA-256: 1025789FCB9E6A6D13278F3A46C4B7A0D3D2BF72AD2E10134971511C4FCA9C14
Pruebas intactas SHA-256: B03DB49221E6A6A0DCCF6ED5A53A7E18171C880E90CB11361CC11006E61FDF36
Script SHA-256: D11E862514B0793D34A3F692493304EFF137FC97AC979C1F76A5148CD85C8F29
Solo extract cambia: UTF-16LE BOM inequívoco, decode_utf16 estricto, ASCII/FEFF/suplementarios; prefijo ambiguo sigue InvalidInput provisional. No cambia políticas pendientes. Control de longitud de resultado decodificado para UTF-16LE. Acumulación previa y contabilidad de memoria incompleta siguen pendientes. Q42 vigente.


# U2.3b RED — r63
U2.3a GREEN observado en consola aportada: 19/19 antes, 20/20 después en debug/release; SHA-256 1025789FCB9E6A6D13278F3A46C4B7A0D3D2BF72AD2E10134971511C4FCA9C14; PASS archivos protegidos intactos; sin Git. Registro resumido, no copia íntegra de consola.
U2.3b: una prueba añadida para BOM UTF-16BE y par sustituto con lectura de un byte. Sin cambios de implementación.
SHA-256 pruebas anteriores: B03DB49221E6A6A0DCCF6ED5A53A7E18171C880E90CB11361CC11006E61FDF36
SHA-256 pruebas nuevas: ADC97F5528B8F24EDCA426739A43B2AC58ADC9A90EF99AC4417EF0A211A4BECF
RED esperado: InvalidInput, exit 101, 20 regresiones antes y después en ambos modos. No ejecutado en este entorno. Q42 vigente; no nuevas decisiones semánticas.


## r64
U2.3b RED: usuario comunicó PASS final, 20 regresiones antes/después debug/release, hashes 1025789FCB9E6A6D13278F3A46C4B7A0D3D2BF72AD2E10134971511C4FCA9C14 y ADC97F5528B8F24EDCA426739A43B2AC58ADC9A90EF99AC4417EF0A211A4BECF. Solo resumen final recibido; no consola completa. GREEN candidato: rama UTF-16BE con BOM, decode_utf16 y mismas restricciones que LE. Sin refactor ni cambios de pruebas. SHA256 561A0F1FC69996B313BF1E300467D2B50B76A5C96BD864BD71DEE959BC41A74B. Pendiente ejecución Windows.


## r65
U2.3c.1 RED preparado: UTF-16LE explícito sin BOM, lectura de un byte. 21 regresiones; fallo esperado InvalidInput, exit 101. Solo tests/importacion.rs cambia. Sin ejecución local. Conflictos BOM y políticas inválidas pendientes.
SHA-256 pruebas: 3ABEB9F1D0966F98F4DA348092F8C9915820A4133454979082D3D6F13BEB2D07


## r66
U2.3c.1 RED confirmado por resumen; GREEN candidato pendiente de ejecucion (22 pruebas).


## r67
U2.3c.1 GREEN confirmado por resumen del usuario. U2.3c.2 RED preparado: UTF-16BE explicito sin BOM, 22 regresiones, fallo InvalidInput esperado. Solo se modifica tests/importacion.rs. SHA-256 candidato: 3A6FC99A1CFAE1BA3DFF30C0EE697D0504EAA28DB7922D8E5F8A636B8E59C538. Sin ejecucion local.

U2.3c.2 RED aceptado por resumen del usuario (no salida completa). GREEN candidato r68: UTF-16BE explicito sin BOM; rechazo provisional de prefijos BOM como en LE; sin cambios de pruebas ni interfaces. SHA-256: 86142BBA7104789F3D67C7BDB012DB3932D856D1247977E8923B17814BBA626D. Pendiente ejecucion Windows; 23 pruebas esperadas. Q42 vigente.

## r69 — U2.3d RED
U2.3c.2 GREEN aceptado según resumen del usuario (no salida completa). U2.3d prueba UTF-8 suplementario sin BOM, lectura de 1 byte, A/U+1F600/B, Default/Reject. Solo añade una prueba; 23 regresiones. RED esperado InvalidInput, no ejecutado. Sin nuevas aprobaciones ni cambios Q42/Q47.
SHA-256 import.rs: 86142BBA7104789F3D67C7BDB012DB3932D856D1247977E8923B17814BBA626D
SHA-256 tests anteriores: 3A6FC99A1CFAE1BA3DFF30C0EE697D0504EAA28DB7922D8E5F8A636B8E59C538
SHA-256 tests candidato: 796FCBDCD5560D29A3FCF73AB9F5BBED9A253C82B35997255C5DAAF9E640AB19
SHA-256 script: CDACE8AFE9F3613AE7CCA996EB52242F6EE7CB2A975F04F081A48F280E291857

## r70 — U2.3d GREEN candidato
RED aceptado por resumen del usuario, sin salida individual. Solo se amplía el predicado UTF-8 a escalares suplementarios, sin cambios de pruebas, interfaces o políticas pendientes. 24 pruebas esperadas. Sin ejecución local Rust/Cargo/PowerShell. Q42 vigente.
SHA-256 RED: 86142BBA7104789F3D67C7BDB012DB3932D856D1247977E8923B17814BBA626D
SHA-256 GREEN: 61EE768837A5824285A3D9E03C697C0DF15160D26DD75A68596B441ED40CCE3D
SHA-256 pruebas: 796FCBDCD5560D29A3FCF73AB9F5BBED9A253C82B35997255C5DAAF9E640AB19
SHA-256 script: 2B8538AFC61F79E91DF1A35799E6DC98000CA2AC441F247A5D49564E7CD32D3A

## r71 — U2.3e conformidad
U2.3d GREEN aceptado por resumen del usuario: 24/24 debug/release, import.rs 61EE768837A5824285A3D9E03C697C0DF15160D26DD75A68596B441ED40CCE3D. Sin salida individual. Nueva prueba de seis representaciones, extracción y analyze con oráculo independiente. No se fuerza RED. Sin ejecución local. Si falla, detener y diagnosticar. Q42 vigente.
SHA-256 pruebas: 7E9438207108701D1F79763E33B521619789B65D929A1399B5220BA4B8D241C3
SHA-256 script: C8427797C683E9AA3F7AFF71F26B37A512F61326940650FAD6D9E0B848566AD3

## r72 — U2.4a RED
U2.3e aceptada según resumen del usuario. 25 regresiones. Candidato RED Windows-1252 explícito, bytes asignados únicamente. Sin cambios de implementación. Pendiente ejecución. Políticas pendientes no resueltas.
SHA-256 pruebas: C3FDCD7261C1823390DD1E7C629700E646D2D30738B967F8769D4999C1672BDC
SHA-256 script: 190812C666905396474BDF95BF75F2A21C26F3467B9F1F042D6E75BA15A47349

U2.4a GREEN candidato r73. RED confirmado por resumen del usuario: 25 regresiones antes y después en debug/release, archivos protegidos intactos.
RED 61EE768837A5824285A3D9E03C697C0DF15160D26DD75A68596B441ED40CCE3D
Pruebas C3FDCD7261C1823390DD1E7C629700E646D2D30738B967F8769D4999C1672BDC
GREEN B31918DA840438DDB6DA018865994D741543196299223708FC61AA628D04B122
Script 4B615575057474FCBC412AB2A0E91A204B27869EEC36DA1E05C776A154F5601B
Tabla Windows-1252 asignada; controles y cinco bytes no asignados rechazados provisionalmente; prefijos BOM rechazados provisionalmente. Sin ejecución Rust/PowerShell.
