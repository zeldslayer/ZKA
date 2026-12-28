# Registro de encuadre — 4 de diciembre de 2026

Aprobaciones explícitas del usuario en las rondas de Wayfinder. Complementan la documentación v1.2, que se conserva intacta. No se asignan nuevos identificadores D ni se modifica retrospectivamente ACUERDOS.md.

| Pregunta | Resolución aprobada |
|---|---|
| Q1 | Mapa maestro V1–V4; detalle progresivo por versión. |
| Q2 | Planificación, investigación y prototipos; autorización de implementación formal independiente. |
| Q3 | Autonomía en decisiones técnicas sin alterar requisitos; discutir cambios de comportamiento, requisitos u objetivos. |
| Q4 | Tickets en Markdown, trasladables a GitHub. |
| Q5 | Aprobación global del paquete v1.2; TP revisables y autorización independiente. |
| Q6 | V1 inicial: manual, TXT, Markdown y código fuente; DOCX/PDF textual/HTML como ampliaciones de alta prioridad, no condiciones del cierre inicial. |
| Q7 | Composición plana; empezar las pruebas con corpus único para detectar errores iniciales. |
| Q8 | Referencia verificable antes de optimizar; comprobar equivalencia. |
| Q9 | Cada versión requiere prueba real Windows 10 x64 limpio offline, sin instalación previa de dependencias ni administrador. |

Interpretación de Q7: un corpus no equivale a un documento. Primero se verifican los perfiles individuales con uno y varios documentos; después se prueban composiciones. No se suprime F05. No se fija corpus de referencia ni se declara prueba superada.

## Aprobaciones de comportamiento

| Pregunta | Resolución aprobada |
|---|---|
| Q10 | Aprobada; [resolución de literalidad de Markdown y código](tickets/13.md). |
| Q11 | Aprobada; [resolución de resegmentación tras Remove](tickets/13.md). |
| Q12 | Aprobada; [resolución de codificaciones y errores](tickets/13.md). |

Estado: especificación aprobada; implementación formal no autorizada; ningún TP confirmado; investigación Unicode, políticas visibles e investigación de identidad documental resueltas. No se añaden aprobaciones de usuario en esta revisión; KLS-FP/1 es selección técnica candidata bajo Q3, con TP-002 provisional.

Revisión 4: cerrado el ticket de investigación de conteos/ventanas; selección candidata u64 comprobado y disponibilidad explícita bajo Q3. TP-003/026 provisionales; no hay nuevas aprobaciones ni implementación autorizada.

Revisión 5: discusión de corpus individual abierta (Q13–Q18, sin nuevas aprobaciones). No se modifica la base normativa.

Revisión 6: aprobación parcial del [contrato del corpus individual y perfiles](tickets/04.md).

| Pregunta | Estado |
|---|---|
| Q13 | Pendiente. |
| Q14 | Pendiente. |
| Q15 | Aprobada: reimportación verificable. |
| Q16 | Aprobada: edición documental condicionada a exactitud. |
| Q17 | Aprobada: importación atómica por defecto. |
| Q18 | Aprobada: eliminación y protección de dependencias. |

No se cierra el ticket, no se confirma ningún TP y no se autoriza implementación.

## Revisión 7 — resolución final

Q13 y Q14 aprobadas expresamente sin modificaciones. Las seis políticas Q13–Q18 quedan aprobadas; los estados pendientes anteriores son históricos. Véase [Contrato del corpus individual y perfiles](tickets/04.md) para el contenido normativo de las resoluciones. Se cierra el ticket; los detalles de almacenamiento quedan en persistencia. Ningún TP confirmado ni implementación autorizada.

## Revisión 8

Prototipo de persistencia realizado. Q19–Q21 propuestas y pendientes (véase [ticket](tickets/05.md)); no se registra aprobación nueva, no se confirma ningún TP y no se autoriza implementación.

## Revisión 9 — resolución de persistencia

Q19, Q20 y Q21 aprobadas expresamente por el usuario sin modificaciones. Véase [Persistencia de estadísticas y particiones](tickets/05.md) para el contenido de las tres políticas. El estado pendiente de la revisión 8 es histórico. Se cierra el ticket; TP-003/016/026 siguen provisionales. No se autoriza implementación.

## Revisión 10 — calibración K/F

Q22 y Q23 propuestas, pendientes de aprobación. Véase [Calibración de K y F](tickets/06.md) e [informe](prototypes/INFORME-KF.md). No se cierra el ticket ni se confirma TP-001/012/021. No se autoriza implementación.

## Revisión 11 — aprobación de K/F, materializada en revisión 12

Q22 y Q23 aprobadas explícitamente por el usuario sin modificaciones. Véase [Calibración de K y F](tickets/06.md). El estado anterior pendiente es histórico. Ticket cerrado; ningún TP confirmado.

## Revisión 12 — composición de corpus

Q24–Q29 propuestas, pendientes de respuesta. Véase [Contrato de composición de corpus](tickets/07.md). No hay autorización de implementación ni nuevas aprobaciones.

## Revisión 13 — resolución de composición

Q24–Q29 aprobadas expresamente en conjunto por el usuario («Si a todo»), sin modificaciones. Véase [Contrato de composición de corpus](tickets/07.md) para las seis políticas completas. El estado pendiente de la revisión 12 es histórico. Ticket cerrado; ninguna validación experimental adicional ni autorización de implementación.

## Revisión 17 — disponibilidad de equipo y discusión CLI

Q30 aprobada expresamente: el usuario dispone del equipo Ryzen con Windows y acepta ejecutar compilaciones y pruebas preparadas. No implica acceso remoto, instalación realizada ni aceptación de la implementación. Véase [Aprovisionar entorno ejecutable](tickets/14.md). Q31–Q36 propuestas y pendientes; véase [Contratos de CLI y formatos de intercambio](tickets/10.md). No se confirma TP ni se autoriza implementación.

## Revisión 18 — CLI e intercambio

Q31, Q32, Q33, Q34 y Q36 aprobadas explícitamente por el usuario. Q35.1–Q35.5 y Q35.7 aprobadas explícitamente; Q35.6 aprobada con solicitud de especificar los programas de prueba. Véanse [resolución del contrato CLI](tickets/10.md) y [matriz de validación CSV/TSV](research/validacion-csv-tsv.md). Q35 queda aprobada en sus siete componentes. Q1–Q36 aprobadas; las decisiones técnicas revisables siguen provisionales. Sin autorización de implementación.


## Revisión 26 — contrato de aceptación

Q37–Q42 propuestas y pendientes de aprobación en [ticket de aceptación](tickets/12.md). Q1–Q36 sin cambios. Aprobar esta ronda no equivale a autorizar implementación; la autorización de primera unidad será expresa y separada. No se confirma TP.


## Revisión 27 — cierre de planificación V1

Q37, Q38, Q39 y Q41 aprobadas expresamente. Q40 aprobada con nombre sugerido «Zeldslayer Keyboard Analyzer»; se registra como nombre de trabajo, pendiente de decisión definitiva de publicación y licencia (TP-013). Q42 modificada por el usuario: requieren confirmación previa la corrección de errores, la optimización con equivalencia demostrada y la refactorización sin alterar comportamiento, además de las categorías que ya la exigían. Q42 prevalece sobre Q3 para esos casos. Véase [resolución y matriz de autonomía](tickets/12.md). Q1–Q42 resueltas; planificación V1 cerrada, implementación no autorizada. El mapa global V1–V4 sigue abierto.


## Revisión 28 — autorización de U1

Q43 aprobada expresamente por el usuario («43. Si»). Autoriza exclusivamente la implementación inicial del núcleo de referencia U1, con TDD, CLI experimental y las reglas modificadas de Q42. No autoriza U2–U9, correcciones de errores, optimizaciones, refactorizaciones, cambios normativos ni publicación. La aceptación de U1 y V1 es posterior y requiere evidencia. No se confirma ningún TP. Q44: propuesta de interfaces públicas de prueba para U1, pendiente de confirmación; véase [arranque de U1](implementation/ARRANQUE-U1.md).


## Revisión 29 — Q44

Q44 aprobada expresamente por el usuario («44. Sí»): interfaces públicas `corpus::process`, `statistics::count` y CLI experimental, según [contrato U1](implementation/ARRANQUE-U1.md). Se prepara el primer test de `statistics::count` con entrada ya procesada. No se amplía Q43 ni se relaja Q42. RED aún no observado; implementación GREEN pendiente.


## Revisión 30 — evidencia de ejecución

Sin nuevas decisiones del usuario. RED confirmado por el registro de consola y candidato GREEN preparado según Q43/Q44. Q42 permanece vigente. Véase [registro U1.1](implementation/U1-01-GREEN-CANDIDATO.md).


## Revisión 31 — evidencia TDD

Sin nuevas decisiones. GREEN del primer caso confirmado por consola; nuevo RED autorizado dentro de Q43/Q44. Q42 sin cambios.

## Revisión 32 — evidencia TDD

Sin nuevas decisiones del usuario. RED U1.2 confirmado; candidato GREEN dentro de Q43/Q44; Q42 sin cambios. Véase [registro](implementation/U1-02-GREEN-CANDIDATO.md).

## Revisión 33 — evidencia TDD

Sin nuevas decisiones. GREEN de U1.2 confirmado por consola; RED U1.3 preparado dentro de Q43/Q44, sin modificación de código funcional. Q42 sin cambios.

## Revisión 34 — evidencia TDD

Sin nuevas decisiones. RED U1.3 confirmado por consola; candidato GREEN para funcionalidad pendiente dentro de Q43/Q44. Q42 sin cambios.

## Revisión 35 — evidencia TDD

Sin nuevas decisiones. GREEN U1.3 confirmado por consola; RED U1.4 dentro de Q43/Q44. Q42 sin cambios.

## Revisión 36 — evidencia TDD

Sin nuevas decisiones. RED U1.4 confirmado por consola; candidato GREEN para primera implementación de reglas dentro de Q43/Q44. Q42 sin cambios.

## Revisión 37 — evidencia TDD

Sin nuevas decisiones del usuario. GREEN U1.4 confirmado por consola; RED U1.5 de bigramas preparado dentro de Q43/Q44. Q42 sin cambios.

## Revisión 38 — evidencia TDD

Sin nuevas decisiones del usuario. RED U1.5 de bigramas confirmado por consola; candidato GREEN dentro de Q43/Q44. Q42 sin cambios.

## Revisión 39 — evidencia TDD

Sin nuevas decisiones del usuario. GREEN U1.5a confirmado por consola; RED U1.5b preparado dentro de Q43/Q44. Q42 sin cambios.

## Revisión 40 — evidencia TDD

Sin nuevas decisiones del usuario. RED U1.5b confirmado por consola; candidato GREEN dentro de Q43/Q44. Q42 sin cambios.

## Revisión 41 — evidencia TDD

Sin nuevas decisiones del usuario. GREEN U1.5b confirmado por consola; RED U1.6 preparado dentro de Q43/Q44. Q42 sin cambios.

## Revisión 42 — evidencia TDD

Sin nuevas decisiones del usuario. RED U1.6 confirmado por consola; candidato GREEN dentro de Q43/Q44. Q42 sin cambios.

## Revisión 43 — evidencia TDD

Sin nuevas decisiones del usuario. GREEN U1.6 confirmado por consola; RED U1.7 preparado dentro de Q43/Q44. Q42 sin cambios.

## Revision 44 - evidencia TDD

Sin nuevas decisiones del usuario. RED U1.7 confirmado por consola; candidato GREEN dentro de Q43/Q44. Q42 sin cambios.

## Revisión 45 — evidencia TDD

Sin nuevas decisiones del usuario. GREEN U1.7 confirmado (8/8 pruebas nombradas); nueva verificación U1.8 dentro de Q43/Q44, sin modificar código funcional. Q42 sin cambios.

## Revisión 46 — evidencia de verificación

Sin nuevas decisiones del usuario. 9/9 pruebas nombradas superadas; nueva verificación de razones extremas dentro de Q43/Q44, sin modificar código funcional. Q42 sin cambios.


## Revisión 47 — evidencia de ejecución

Sin nuevas decisiones del usuario. U1.8: 10/10 casos en cada perfil; U1.9 RED preparado dentro de Q43/Q44, sin cambios sujetos a Q42.

## Revisión 48 — evidencia TDD

Sin nuevas decisiones del usuario. RED U1.9 confirmado por consola, candidato GREEN dentro de Q43/Q44. Q42 sin cambios.


## Revisión 49 — evidencia de ejecución

Sin nuevas decisiones del usuario. GREEN U1.9 confirmado por consola (11/11). Verificación adicional de comportamientos existentes dentro de Q43/Q44; Q42 sin cambios.

## Revisión 50 — U1.10

Sin nuevas decisiones del usuario. U1.9 verificada por consola; [pruebas integrales](implementation/U1-10-VERIFICACION.md) preparadas dentro de Q43/Q44 sin modificar código funcional. No se acepta U1 ni se autoriza U2. Q42 sin cambios.

## Revisión 51 — evidencia y puerta de aceptación U1

Sin nuevas decisiones del usuario. U1.10 verificada por consola: 16/16 en ambos perfiles. [Revisión formal](implementation/U1-REVISION-ACEPTACION.md) preparada; no se registra aceptación U1, excepción normativa ni autorización U2. Q42 sin cambios.


## Revisión 52 — evidencia de cierre técnico U1

Sin nuevas aprobaciones del usuario. [Checkpoint privado](implementation/U1-CIERRE-TECNICO.md) verificado según consola, 16/16 debug y release, Unicode NFC/EGC 18.0.0. Q45 y Q46 propuestas pendientes; no se registra aceptación U1 ni autorización U2. Q42 sin cambios.


## Revisión 53 — Q45 y Q46

Respuesta explícita del usuario: «45. si
46. si».

- Q45: U1 aceptada y cerrada formalmente en su alcance, con evidencia de r51/r52 y limitaciones documentadas; no relaja criterios de V1.
- Q46: autorizada exclusivamente la primera implementación de U2, condicionada a Q45 ya satisfecha; F01–F03, Q10–Q12, equivalencia exacta con U1, TDD y Q42. No autoriza U3–U9 ni correcciones, optimizaciones, refactorizaciones, cambios normativos o publicación.
- Q47: propuesta de interfaces públicas de prueba U2 en [arranque U2](implementation/ARRANQUE-U2.md); pendiente de confirmación. Q44 no se extiende tácitamente.

Véase [aceptación formal U1](implementation/U1-ACEPTACION-FORMAL.md). No se confirma TP; no se ejecutaron nuevas pruebas. La petición adicional del usuario es preparar continuidad en otra conversación del mismo proyecto.


## Revisión 54 — Q47

Respuesta explícita del usuario: «47. Si». Se aprueba [contrato de interfaces de U2](implementation/CONTRATO-U2-Q47-PROPUESTA-r53.md), incorporación aditiva de módulo y U2.1a; no se autorizan modificaciones adicionales de U1 ni detalles semánticos reservados. [RED U2.1a preparado](implementation/U2-01a-RED.md), sin evidencia de ejecución ni GREEN. Q38/Q42 intactas; U3–U9 no autorizadas.

## r58 — U2.2 RED candidato
U2.1b GREEN observado: 18/18 debug y release, hash B099D0997C2E2B245B20A2EFB97C75B71ADF16BF49C9D290AB679913438B8767. U2.2 añade exclusivamente una prueba de BOM UTF-8 partido y FEFF interior, sin fijar catálogo de advertencias. RED esperado InvalidInput del extractor actual; no observado aún. Test SHA-256 760E33B367CC64935811514563538EF62EB5EDB8D186E98EA4BD36BEAB20923E. Script SHA-256 BDB5C01DDE6CD366F5E73C88FC7CA15129E39278F4602BBA4BDBB408808DB398. Q42 vigente; no nuevas aprobaciones ni GREEN.

## r59 — U2.2
RED observado: InvalidInput, exit 101; 18/18 regresiones antes y después en debug/release. GREEN candidato, no ejecutado. Solo src/import.rs cambia. SHA-256 anterior B099D0997C2E2B245B20A2EFB97C75B71ADF16BF49C9D290AB679913438B8767; candidato 732CF55A175311328297E4724517888B1DB5BA71EEF74EE6F1BDE61F9EF54339; prueba intacta 760E33B367CC64935811514563538EF62EB5EDB8D186E98EA4BD36BEAB20923E; script 7EC77ADFFBA8DCA4F1ADE147901D260F3D36794CE46003F08F097D9C24210E41. Retira una firma UTF-8 inicial y admite FEFF interior; no generaliza Unicode ni resuelve presupuestos. Q42 vigente.

## r60 — Q48 aprobada
Usuario: «Sí». Corrección exclusiva de $redHash del script GREEN U2.2. r59 detenido antes de escritura por Unexpected import.rs. RED: B099D0997C2E2B245B20A2EFB97C75B71ADF16BF49C9D290AB679913438B8767. GREEN: 732CF55A175311328297E4724517888B1DB5BA71EEF74EE6F1BDE61F9EF54339. Script corregido: 36E424689DAF5641EE3611888CC253136936479EB698D7F722D4D5D6B36BB9F1. Se conserva el script r59 como histórico (no ejecutar). Usar implementation/U2-02-GREEN-fuentes/aplicar-u2-02-green-r60.ps1. Código Rust y pruebas intactos. GREEN pendiente de ejecución Windows.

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
