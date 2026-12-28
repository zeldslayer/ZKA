# ZKA — Contrato U2 / Q47 (propuesta sobre r53)

Estado: Q45/Q46 aprobadas; Q47 pendiente. No es una revisión aprobada de Wayfinder, no modifica v1.2, no incluye código ni tests implementados. U3–U9 no autorizadas.

## Verificación de entrada

11/11 SHA-256 del manifiesto, CRC del paquete y cuatro ZIP internos correctos; guía externa e interna idénticas; arranque y aceptación coinciden con las copias de Wayfinder. Bundle Git válido con historial completo; 75/75 archivos versionados idénticos al commit `955be528a0b8922827b3395c1ecba51580047242`; 19/19 hashes protegidos disponibles coinciden. Cargo.lock real, vendor y checkpoint privado no incluidos. No hay rustc/cargo en el entorno actual ni ejecución nueva en Windows. Los 16/16 debug y release son evidencia histórica aceptada. No se modificó ningún archivo original.

## Fuentes y alcance

SPEC F01–F03, porción aplicable de F06, ACUERDOS D-012–015/D-054/D-066/D-083/D-085/D-105, ARCHITECTURE, METRICS §1, ACCEPTANCE V1, TP-026/027/028; Wayfinder tickets 01, 03, 12 (r27), 13; APROBACIONES r53, ARRANQUE-U2, aceptación U1 y fuentes `corpus.rs`, `statistics.rs`, `lib.rs`. Q6/Q10–Q12, Q38/Q42/Q44–Q46 intactas.

Dos interfaces públicas propuestas en `zka_core::import`: extracción materializada y acotada, y análisis incremental transaccional en memoria (publicación del resultado solo al éxito). Sin CLI nueva, persistencia, hashes/particiones, mezcla, publicación ni nuevos formatos. Los siguientes tipos son declaraciones de diseño, no código compilado ni obligación de implementar todo en el primer ciclo.

*(Bloque de tipos Rust del código anterior, retirado de esta copia: 71 líneas.)*

Tipos/nombres/configuración son candidatos Q47. Las declaraciones de funciones son esquemáticas de contrato, no un archivo Rust compilable. Los tipos de error y opciones se introducen por cortes, cuando exista prueba correspondiente.

- `extract`: un documento, segmentos base ordenados NFC y LF, sin aplicar perfil ni contar. Materialización acotada por presupuesto de resultado. `analyze`: misma extracción, perfil, familias y `Counts` U1; agregación exacta sin cruces, metadatos por documento; captura explícita acotada de EGC agrupados documento/segmento/grafema. `None` no devuelve texto. No almacenamiento persistente ni publicaciones parciales. La captura no activa retención de archivos.
- Manual: segmentos explícitos; una entrada ordinaria es `&[texto]`, incluso `&[""]`; una lista vacía de segmentos se propone inválida. Un archivo literal es un documento con un segmento, incluso vacío. Una lista de documentos vacía produce N=0 y familias solicitadas con T=0. Duplicados se cuentan como ocurrencias. No añadir saltos entre documentos. Cero y no disponible conservan semántica U1.
- Lectura `Read` configurable, lecturas cortas no son EOF, EOF real es `Ok(0)` con buffer no vacío; `Interrupted` se reintenta con comprobación de cancelación. No pedir `Seek`, longitud ni ruta del original. Bytes consumidos no se revierten al fallar; reintento desde fuente nueva/rebobinada por el llamador.
- UTF-8 por defecto, BOM UTF-8/UTF-16 reconocido, UTF-16 LE/BE y Windows-1252 explícitos. Sin adivinación. Solo retirar una firma inicial, nunca FEFF interior. Propuestas de detalle pendientes de validar explícitamente antes de los ciclos correspondientes: FEFF inicial en manual; conflicto de BOM/selección; prefijo FF FE 00 00 ambiguo entre UTF-32LE y UTF-16LE seguido de NUL (no prometer detección inequívoca); repertorio de los cinco bytes Windows-1252 no asignados; unidad de sustitución U+FFFD y catálogo de invisibles. No inferir aprobación de esos detalles por Q12 o Q47; no bloquean el primer caso ASCII. Rechazo por defecto; `Replace` solo por decisión explícita registrada, no caída automática a sustitución. Registrar política, cantidad y primer offset (bytes desde inicio original, 0-based, incluyendo BOM); diagnósticos sin fragmentos privados. Versión de extractor candidata 1, Unicode según versiones reales de las dependencias verificadas.
- D-066: CR pendiente y contexto de decodificador, NFC y EGC conservados en bloques; Q11 de una pasada y segunda NFC/EGC sobre cada tramo superviviente. No asumir sufijo Unicode fijo ni insertar CGJ. Contar todas las familias solicitadas sin duplicar ventanas y comprobar desbordamiento. Spool local privado si necesario, sin dependencia del texto completo en RAM. `temp_dir=None` no autoriza spool; `Some` solo directorio local autorizado, temporales propios, no sobrescribir. Limpieza éxito/error/cancelación; error de limpieza impide éxito. Cancelación cooperativa, no garantiza interrumpir Read bloqueante ni borrado físico tras caída.
- Límites explícitos por llamada, agregados en análisis; presupuesto de trabajo y resultado para datos gestionados, no promesa de RSS exacto. Contabilizar buffers, contexto, mapas y captura; resultado exacto puede crecer con patrones distintos. Si no cabe, error sin truncar. Valores/calibración y método contable detallado TP-026/028 pendientes, no se confirman por Q47. Medir RAM pico, tiempo y disco antes de cierre. `extract` acotada no sustituye la ruta grande.

## Q42: dependencia técnica detectada

`ProcessingProfile.rules` es privado; `process` no expone acción efectiva. Un EGC aislado eliminado da el mismo resultado vacío para Remove y Boundary. No duplicar perfiles ni usar sondas indirectas sobre U1 como implementación. Recomendación futura: solicitar aprobación separada y previa de un acceso de solo lectura `ProcessingProfile::action_for(&self, grapheme: &str) -> GraphemeAction`, con Preserve para ausentes y EGC normalizado como precondición, sin cambiar `process`. No se aprueba ni aplica en Q47; primer RED no lo necesita. Alternativa: un contrato de reglas nuevo en U2 y adaptar la referencia U1, con riesgo de divergencia y necesidad de decisión específica. Contadores incrementales nuevos pueden construir `Counts` sin modificar `statistics.rs`. Q47 propone autorizar solamente añadir `pub mod import;` a `lib.rs` como registro de módulo nuevo, con hash nuevo documentado y resto intacto. No autoriza otros cambios a U1 ni nuevas dependencias/lock.

## Secuencia TDD / primer caso

Mantener secuencia r53 U2.1–U2.10, subdividiendo por comportamiento. U2.1a: `Cursor` sobre bytes ASCII `banana`, TXT, Default, Reject, perfil Preserve y Unigrams, límites de fixture explícitos. Probar `extract` con `segments == ["banana"]`, metadatos UTF-8 sin BOM, cero sustituciones; pasar ese resultado a `corpus::process`/`statistics::count` existentes. Oráculo independiente: N=6, T1=6, mapa completo a:3 b:1 n:2. Sin test escrito ni stub todavía. U2.1b prueba la interfaz `analyze` tras observar GREEN de a; no redactar ambos RED a la vez.

Regresiones: 16 nombres U1, hashes pre/post (excepto alta aditiva de módulo expresamente acordada), lock/vendor privados, Cargo frozen offline target x86_64-pc-windows-msvc, debug y release en la puerta correspondiente. Verificar fallo intencional concreto antes de GREEN mínimo; si ya pasa, verificación, no RED artificial. Ninguna corrección, refactorización u optimización sin Q42. No avanzar con fallo obligatorio. Pruebas normativas independientes además de equivalencia U1, cortes de bytes exhaustivos en fixtures, Unicode, límites, errores, recursos, temporales y cancelación. Cierre U2 solo con pruebas y mediciones aplicables y aceptación explícita; U3 autorización separada. T-100.1 completa, T-101.1, aceptación V1 y confirmación TP pendientes.

## Q47

¿Apruebas las dos interfaces públicas propuestas (`import::extract`, `import::analyze`), sus tipos, invariantes y alcance de observación, la adición exclusiva de `pub mod import;` a `lib.rs` y comenzar únicamente por U2.1a siguiendo TDD, manteniendo Q42 y dejando los detalles de semántica pendientes indicados y cualquier modificación adicional de U1 para confirmación separada?

Estado: pendiente. No se ha preparado RED.
