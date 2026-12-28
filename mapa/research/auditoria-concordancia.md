# Auditoría de evidencia externa — r25

## Alcance y fuentes

Auditoría directa del [ZIP recibido](evidence-concordancia.zip) (33 archivos) frente al [harness r23](generar_fixture_externo.py), el [registro de consola r24](resultado-concordancia-consola.md), la [evidencia de aprovisionamiento](evidencia-aprovisionamiento.md) y D-100/T-100.1 de la especificación v1.2. El ZIP se conserva sin cambios; contiene rutas locales de usuario en los logs, no debe publicarse sin revisión de privacidad. No contiene el libro ni los segmentos del corpus. No se ejecutó código de los adjuntos; se analizaron sus datos y el AST del harness para extraer constantes. [Script de auditoría](auditar_fixture_externo.py) (Python >=3.11; no ejecutar con -O), [salida completa](resultado_auditoria_concordancia.txt).

## Resultados comprobados directamente

- Integridad ZIP/CRC: correcta, 33 archivos, sin nombres duplicados. SHA-256 del ZIP: `9c758a5c99b10681da2ca7a83be2ddffa5d8d4ea64f881d0a661d17c0286c05c`.
- SHA-256 del manifiesto: `dd90edc56b0b3d1197c8151817f14e72254bb4aeb34f9b748f3bee1ccef602c8`, coincide con consola. Esquema KLS-external-fixture-research/1; 13 casos, 13 coincidencias declaradas y comprobadas entre mapas almacenados.
- Se parsearon los 13 TSV originales: claves ASCII imprimibles de longitud correcta, sin duplicados, conteos enteros positivos y totales coherentes; 13 hashes raw recalculados. Cada mapa coincide exactamente con ambos mapas del manifiesto, y sus sumas con los denominadores privados, públicos y del contador de referencia. 1532 entradas por caso/familia acumuladas, cero discrepancias, 13 stderr vacíos.
- Recuento independiente de los 12 casos sintéticos a partir de entradas reconstruidas, incluyendo hashes de transporte: 12/12 coincidencias completas. Preserve/Remove/Boundary prueban conteos sobre segmentos ya transformados, no el procesamiento del producto.
- Gutenberg 1342: 709604 unigramas, 696045 bigramas, 80 unigramas distintos, 1219 bigramas distintos, 13559 segmentos reportados; diferencia de totales igual al número de segmentos. Para cada grafema, las sumas de bigramas entrantes y salientes no superan su conteo unigramático.
- Se recalcularon hashes de los tres locks y del adaptador. Los locks del oráculo tienen 117 entradas (incluido proyecto de ensayo); el único cambio semántico es la procedencia de oxeylyzer-core 0.1.2 a una copia local parcheada, sin variar dependencias ni versiones. El checksum del paquete original coincide con el registrado en r21. El adaptador coincide byte a byte con el definido por el harness; no altera el algoritmo.
- Los registros muestran compilaciones Release frozen exitosas, Rust fijado 1.100.1 x64 MSVC, normalización y segmentación Unicode 18.0.0 según la salida del preprocesador, seis avisos por dependencias no utilizadas y un aviso por falta de documentación del adaptador. No constituyen errores funcionales. Procedencia del commit y licencia Apache-2.0 documentadas en r21; no se auditaron nuevamente los bytes de la crate o la licencia completa.

## Límites y condiciones de uso

Las huellas del original, cuerpo, base NFC y segmentos de Gutenberg, así como del código parcheado completo, se consignan en el manifiesto; no se recalcularon aquí porque los bytes correspondientes no están adjuntos. El recuento del corpus desde sus segmentos no se repitió aquí: se verificaron los dos mapas registrados, sus salidas crudas y consistencia. Conservar localmente originales, archivos .segments, código y locks; al preparar T-100.1 verificar las huellas contra esos bytes y ejecutar el producto con el mismo perfil; revisar licencia y avisos antes de redistribuir corpus o código. No hay subagente independiente ni compilación nueva en este entorno.

## Resolución de planificación

Cerrar el ticket de investigación Concordancia de conteos externa: protocolo y fixture de conteos enteros ASCII disponibles, auditados dentro del alcance anterior, con procedencia fijada y discrepancias cero en los mapas. Se desbloquea el contrato de aceptación y autorización V1. No se declara T-100.1 superada: falta KLS real y verificación del corpus de entrada durante la prueba. TP-007 queda provisional para tasas y métricas; TP-022 queda provisional para validación del producto y equivalencias community.* de V2. El perfil ASCII es exclusivo de esta prueba, no restringe el Unicode de KLS. D-100 y especificación original sin cambios; implementación no autorizada. No se requieren más pruebas del entorno para cerrar esta investigación.
