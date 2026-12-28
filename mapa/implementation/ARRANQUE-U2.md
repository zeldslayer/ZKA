# Arranque U2 — extracción e importación incremental (r53)

**Estado:** autorización Q46 explícita; U1 aceptada por Q45; U2 aún sin código ni tests. Este es un plan candidato de implementación, no una enmienda normativa. Los detalles de las interfaces de U2 se proponen para aprobación (Q47). Q42 sigue íntegra.

## Fuentes que se deben reabrir antes de programar

Base intacta `diseno-teclado-v1.2.zip`: SPEC F01–F03, F06; ACUERDOS D-012–015, D-066, D-083, D-085, D-105; ARCHITECTURE (lectura incremental e identidad), METRICS §1, GLOSSARY, ACCEPTANCE V1, DECISIONES-TECNICAS y PENDIENTES (TP-026/027/028). Wayfinder: [extracción](../tickets/01.md), [políticas Q10–Q12](../tickets/13.md), [investigación](../research/extraccion-unicode.md), [contrato conteos](../tickets/03.md), [Q37–Q42](../tickets/12.md), [aprobaciones](../APROBACIONES.md), [U1 aceptada](U1-ACEPTACION-FORMAL.md). Releer los archivos fuente reales del ZIP de U1 antes de decidir interfaces.

## Alcance y restricciones

- Entrada manual Unicode, TXT, Markdown y código fuente literal; no ejecutar código ni interpretar sintaxis Markdown. No DOCX/PDF/HTML en el cierre inicial V1 (Q6).
- UTF-8 predeterminada; BOM UTF-8 y UTF-16 LE/BE automáticos donde corresponda; selección explícita UTF-16 LE/BE y Windows-1252. No adivinar codificación ni descartar bytes. Rechazo inicial de secuencias inválidas/truncadas, aceptación explícita y registrada de sustitución; concretar U+FFFD, conflictos BOM/selección y tratamiento de BOM no soportado respetando Q12 y D-085. No eliminar U+FEFF interior. BOM de codificación se excluye una vez, no dos. UTF-32 no admitido en contrato candidato de V1; diagnóstico inequívoco (detectar antes de confundir con UTF-16).
- Bloques de E/S no son límites semánticos. Un segmento por archivo literal como candidato salvo límites explícitos; conservar orden y fronteras de documentos/segmentos. Decodificador conserva contexto (incluido EOF). Mantener equivalencia exacta CRLF/CR, NFC, EGC y reglas Q11 de una sola pasada, resegmentación tras Remove y Boundary sin cruces. No asumir sufijo Unicode fijo; las secuencias combinantes/EGC pueden ser arbitrariamente largas. No insertar CGJ ni introducir fronteras para ahorrar memoria.
- F03/D-066 exige archivos grandes sin depender de RAM para todo el texto. Referencia en memoria solo para fixtures pequeños. La ruta incremental DEBE preservar todos los mapas, denominadores y estados; spool temporal local si hace falta, limpiar éxito/error/cancelación, sin prometer borrado físico seguro. No conservar texto por defecto; límites y recursos explícitos, no inventar umbrales ni confirmar TP. Registrar metadatos necesarios (extractor/versión, codificación, aceptación de errores, segmentación y Unicode); identidad persistida, KLS-FP/1, perfiles publicados, SQLite, composición, CLI definitiva y exportaciones quedan en sus unidades posteriores.
- No cambiar U1 aceptada. Si equivalencia incremental exige corregir, refactorizar u optimizar código existente, proponer el cambio con impacto, pruebas y riesgo y esperar aprobación específica Q42. Nuevo código dentro de U2 autorizado, no es permiso general de modificación. Añadir dependencias solo justificadamente, conservando lock real y vendor offline; no regenerarlo automáticamente.

## Q47 — interfaces públicas candidatas (sin aprobar)

Se recomienda confirmar una frontera pública de extracción/importación que acepte una fuente de bytes con lectura configurable (p. ej. `Read`), formato literal/entrada manual, codificación/política explícita y devuelva texto/segmentos base o un error estructurado, con metadatos pertinentes; los tipos y nombres exactos se concretarán antes del primer test. Esta frontera prueba decodificación, BOM, errores y segmentación de extractor, no persistencia. Para equivalencia integral, una frontera pública de importación/análisis incremental que reciba fuente, perfil y familias y entregue el resultado estadístico compatible con U1 y metadatos o un error sin publicar parcial. Comparar con `corpus::process` y `statistics::count` sobre fixtures pequeños, en secuencias/límites cuando sean observables y todos los mapas/denominadores. No obligar a que la ruta grande devuelva el texto entero residente ni exponer estructuras privadas solo para tests. La interfaz de entrada manual puede reutilizar el contrato U1 cuando corresponda. Proponer nombres, tipos y contratos exactos tras inspección; solicitar confirmación explícita del usuario antes de escribir el primer test U2. No ampliar Q44 tácitamente.

## Secuencia candidata (no es una batería RED simultánea)

| Ciclo | Caso y resultado esperado | Riesgo que cubre |
|---|---|---|
| U2.1 | UTF-8 válido sin BOM, entrada literal `banana`, un segmento `banana`; integrado con U1 N=6, T1=6, mapa {a:3,b:1,n:2} | Primer camino público de importación |
| U2.2 | BOM UTF-8 inicial partido entre lecturas, U+FEFF interior conservado; excluir solo la firma | Pérdida de grafemas o confusión de bloque |
| U2.3 | UTF-16 LE/BE con BOM o selección explícita, surrogate pair incluso partido; comparar texto equivalente UTF-8 | Endianness y fronteras de unidad |
| U2.4 | Windows-1252 explícita, codificación no soportada/conflictos según contrato acordado | Ausencia de adivinación |
| U2.5 | Inválido y truncado a EOF, diagnóstico sin consolidar resultado parcial; reintento explícito registrado separado | Pérdida silenciosa, error frente a EOF |
| U2.6 | Markdown `**Hola**` y código fuente literales; manual y límites reales | No ejecutar/interpretar ni generar adyacencias ficticias |
| U2.7 | Cortes en todos los offsets de fixtures breves (CRLF, NFC, Hangul, marcas, ZWJ, RI, BOM, UTF-16); comparar EGC y estadísticas U1 | Independencia de bloque |
| U2.8 | Remove/Boundary, contextos que atraviesan bloques, ventanas n1–n3 y skipgrams configurables; segmentos/documentos separados | Equivalencia exacta completa |
| U2.9 | Fuente grande, lecturas parciales, errores E/S, cancelación, recursos, limpieza de temporales, ausencia de resultado parcial | Incrementalidad real y privacidad |
| U2.10 | Suite completa debug/release frozen, evidencia de recursos y reproducibilidad, revisión de aceptación U2 | Puerta formal sin omitir criterios aplicables |

Esta secuencia es propuesta; dividir cada fila en ciclos individuales según lo que enseñe el test anterior. No escribir tests de funcionalidades nuevas en lote. Probar primer RED real, verificar fallo intencional, implementar mínimo, observar GREEN con regresiones, repetir. Verificaciones de comportamiento existente pueden pasar directamente; no fabricar RED. Resultados esperados literales/independientes de la implementación; no usar U1 como único oráculo de propiedades normativas compartidas. Probar equivalencia con U1 **además** de casos normativos manuales. Antes de cierre medir memoria/tiempo y justificar límites; los benchmarks completos de V1 y confirmación TP se mantienen pendientes cuando corresponda. Proponer aceptación explícita de U2 y autorización separada de U3 solo tras evidencia suficiente.

## Modo operativo en Windows

Base del usuario: `%USERPROFILE%\ZKA-desarrollo-abab48d5\zka-u1-0.0.2-dev-red`. El paquete privado de U1 se conserva inmutable como recuperación. Mantener el `Cargo.lock` real (hash registrado), `vendor`, configuración offline y toolchain. Scripts PowerShell auditables con guardas SHA-256 antes/después, abortar ante huellas inesperadas; proteger los 16 tests nominales y el núcleo aceptado. En cada fase ejecutar `cargo test --frozen --target x86_64-pc-windows-msvc` y, cuando proceda, `--release`; CARGO_HOME aislado, no descargas, no elevar privilegios. Para un RED comprobar regresiones por nombre y motivo específico del fallo, no solo 101. No declarar pruebas ejecutadas sin salida del usuario o ejecución real. Enviar scripts a `G:\Descargas` y registrar la consola. No prometer trabajo asíncrono.

**Siguiente acción:** presentar Q47 y el primer caso U2.1, no repetir Q45/Q46 ni preparar implementación o tests antes de confirmar la frontera pública. Las cuestiones de semántica o cambios protegidos que surjan se discuten por separado con Q42.
