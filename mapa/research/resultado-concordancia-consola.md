# Concordancia externa — resultado de consola r24

Fuente: salida de PowerShell comunicada por el usuario el 11 de diciembre de 2026 (Lima). El directorio usa hora UTC del 12 de diciembre. Ruta de usuario abreviada. No se recibió aún evidence.zip. No se ha ejecutado el harness en el contenedor ni revisado los mapas crudos.

```text
banana: PASS, n1=6, n2=5, segments=1
limites: PASS, n1=4, n2=2, segments=2
preserve: PASS, n1=3, n2=2, segments=1
remove: PASS, n1=2, n2=1, segments=1
boundary: PASS, n1=2, n2=0, segments=2
vacio: PASS, n1=0, n2=0, segments=0
unitario: PASS, n1=1, n2=0, segments=1
repeticiones: PASS, n1=5, n2=4, segments=1
espacios_mayusculas: PASS, n1=7, n2=6, segments=1
documentos_duplicados: PASS, n1=12, n2=10, segments=2
segmento_vacio: PASS, n1=2, n2=0, segments=3
alfabeto_ascii: PASS, n1=95, n2=94, segments=1
gutenberg_1342: PASS, n1=709604, n2=696045, segments=13559
Body SHA-256: 43d21a8bff4828ff7bf966f928187b6885a0ed50abd16433bc41d7d73740021c
Segments SHA-256: 13a950c724dcc67eac67a27255f699c816abfb33429d8afc6ad3db14b092fd1b
Manifest SHA-256: dd90edc56b0b3d1197c8151817f14e72254bb4aeb34f9b748f3bee1ccef602c8
Evidence ZIP: %USERPROFILE%\KLS-concordancia-20261212-021106-468371\evidence.zip
EXTERNAL FIXTURE CHECK PASSED: 13/13
```

## Comprobación de consistencia

El resultado reporta 13/13 casos satisfactorios, 12 sintéticos y un corpus público. Los totales sintéticos coinciden con el protocolo r23. Para el corpus, 709604 - 696045 = 13559, igual al número de segmentos indicado; es coherente con el invariante de ventanas contiguas en segmentos no vacíos. En segmento_vacio hay tres segmentos de transporte y solo dos no vacíos, por lo que no se resta el número total de segmentos. Las tres huellas comunicadas tienen formato SHA-256 válido, pero no han sido recalculadas sobre los archivos.

## Condición pendiente de cierre

Adjuntar evidence.zip generado localmente. Verificar integridad del ZIP, hash de manifest.json frente al comunicado, procedencia, configuración, número de casos, mapas completos de ambos contadores y mapas TSV crudos, denominadores, hashes disponibles, adaptador, locks y registros de compilación. No afirmar que se verificaron bytes del corpus o segmentos no incluidos en el ZIP. Mantener originales y segmentos localmente. No incorporar texto del corpus ni código vendorizado al paquete de planificación. El resultado reportado no equivale a T-100.1 contra KLS real, ni confirma TP-007/022 definitivamente.
