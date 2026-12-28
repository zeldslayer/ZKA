# Ejecución de concordancia externa — r23

Estado: harness preparado, no ejecutado en Windows. Ticket Concordancia de conteos externa en curso. Base: [protocolo r15](concordancia-externa.md), [evidencia de aprovisionamiento](evidencia-aprovisionamiento.md), D-100 y T-100.1. No es código de producto.

## Fuente comprobada

Lectura de `oxeylyzer-core/src/data.rs` y `src/lib.rs` del [commit fijado](https://github.com/o-x-e-y/oxeylyzer/tree/e707ae161986a5c8402c81dff44a3467356a1a97/oxeylyzer-core). Blob de data.rs `ffc5df2aa96de831a23f98fc6e0b0982bf685f0a`. IntermediateData (líneas 365–375) tiene mapas char y [char;2] con i64; FromIterator (576–625) calcula y filtra, Data (504–573) normaliza a porcentajes. Constante REPLACEMENT_CHAR = U+FFFD, fuera del ASCII imprimible. No usar porcentajes ni contar vía archivos en bloques. El adaptador añade únicamente acceso a mapas enteros; verifica blob local antes de modificar la copia.

## Ejecutar

Descargar [generar_fixture_externo.py](generar_fixture_externo.py). En PowerShell, estando en la carpeta que contiene el script, `python .\generar_fixture_externo.py`. Python >=3.11. Usa las dos carpetas ya aprovisionadas bajo USERPROFILE; no necesita descargas nuevas. Crea KLS-concordancia-* y no modifica los proyectos originales. Comprueba sus hashes y el cuerpo del corpus. Clona manifiestos y locks, referencia vendor original mediante configuración local con ruta absoluta, crea Cargo home y target nuevos. Fija Rust 1.100.1. En la copia del oráculo usa `[patch.crates-io]` para añadir el adaptador; el lock de investigación cambia únicamente la procedencia de Oxeylyzer, no se permiten cambios en los demás paquetes. Verifica lock después del build frozen. Enlaza con build.rs ya verificado.

Preprocesamiento: UTF-8 estricto, extracción única entre marcadores completos START y END; cuerpo en bytes sin alterar, CRLF/CR→LF, NFC, EGC y Boundary para todo grafema no ASCII imprimible; preserva mayúsculas, espacios y puntuación ASCII. LF en los archivos .segments es delimitador de transporte. Conserva body.txt, base-nfc.txt y segmentos en carpeta local. Versiones Unicode de ambos crates se imprimen en log; no presupone coincidencia. Perfil experimental no es default KLS. 12 casos sintéticos (11 previos + alfabeto ASCII completo), 1 corpus público. Compara mapa completo, claves y conteos por familia, denominadores exactos, totales públicos del oráculo; sin tolerancia. Contador independiente Python Counter/zip, no comparte algoritmo con Oxeylyzer. Si diverge, guardar evidencia y no corregir definiciones para forzar coincidencia.

Salida: manifest.json con mapas completos de ambos contadores, hashes de cuerpo, base, transporte y stdout, marcadores, lock original y parcheado, logs, adaptador y archivos raw.tsv (claves ASCII en hex). evidence.zip contiene evidencia estadística y técnica, no el texto del corpus. Conservar localmente también los segmentos para ensayos futuros del producto. No redistribuir el libro ni el código vendorizado hasta comprobar los términos y avisos correspondientes. Enviar ZIP de evidencia y resumen de consola; en caso de error enviar mensaje y log de compilación, no repetir descargas.

## Límites

Se comprobó sintaxis Python y se probaron funciones auxiliares en contenedor; Rust y PowerShell no ejecutados aquí. No hay subagente independiente. El path patch y la extracción de marcadores deben verificarse en el equipo del usuario. La coincidencia de mapas del ensayo generará fixture de referencia, no completará T-100.1 (requiere KLS real). TP-007/022 no se confirman todavía. El proyecto original y los D aprobados no se modifican.

## Actualización r25

Ensayo ejecutado y evidencia auditada: véase [auditoría](auditoria-concordancia.md). Las limitaciones de aceptación de producto siguen vigentes.
