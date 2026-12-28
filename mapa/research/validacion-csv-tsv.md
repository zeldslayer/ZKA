# Matriz de validación de exportaciones CSV y TSV — Q35.6

Estado: plan de aceptación, sin pruebas ejecutadas. Selección técnica bajo Q3, en respuesta a solicitud expresa del usuario. No modifica v1.2 ni confirma TP-026.

## Aplicaciones

| Aplicación | Prioridad | Ruta |
|---|---|---|
| Excel de escritorio Microsoft 365 o Excel 2024 | Obligatoria (al menos una edición) | Abrir CSV directamente; importar CSV y TSV por Datos/Desde texto-CSV; verificar tipos explícitos |
| LibreOffice Calc | Obligatoria | Abrir/importar CSV y TSV, configuración predeterminada y explícita de texto y evaluación de fórmulas |
| ONLYOFFICE Desktop Editors | Complementaria | Abrir/importar con delimitador elegido, probar sin conexión |
| Python csv | Obligatoria automatizada | Comparar campos, filas, columnas y valores exactos, incluidos escapes documentados; modo literal como control |

Registrar edición, versión/build, sistema, configuración regional es-PE y en-US (o equivalentes documentados), codificación, separador, configuración de importación y modalidad. No requiere instalar programas en el equipo limpio utilizado para comprobar que KLS funciona sin dependencias. Las pruebas de hoja de cálculo pueden ejecutarse en equipo/VM separado.

## Casos

- Valores benignos que parecen fórmulas (=1+1, +1, -1, @a); variantes con espacios/controles iniciales y prefijos de ancho completo; probar también metadatos de texto, no solo patrones. Son datos sintéticos, sin fórmulas de red ni ejecución externa.
- Ceros iniciales, notación científica, fechas, enteros de más de 15 dígitos, máximo u64. No confundir representación literal de patrones con columnas numéricas legítimas.
- UTF-8, acentos, emoji, grafemas combinantes, separadores, comillas, tabulaciones, LF, espacios, invisibles, campos vacíos y estados desconocido/indefinido/cero.
- Probar CSV y TSV, protegido y literal (este último mediante importación explícita como texto; no prometer seguridad de apertura directa). Verificar estructura y contenido con parser independiente.
- Abrir, importar, guardar una copia y reabrir cuando sea pertinente. Registrar si la aplicación externa elimina el escape o altera valores; no asumir que un archivo reexportado por terceros conserva la protección.

## Criterio

En las rutas soportadas de modalidad protegida, ningún campo textual del corpus/metadatos se interpreta como fórmula; no hay desplazamiento de filas/columnas; la representación escapada es documentada y distinguible. No debe alterarse el perfil almacenado ni perderse exactitud de los conteos en el archivo emitido. En caso de coerciones del visor, documentar el método de importación que conserva texto y limitar la afirmación de compatibilidad a las rutas comprobadas. Si una ruta obligatoria no supera la protección, ajustar el escape o excluir esa ruta de la compatibilidad declarada y explicar la limitación, sin declarar una aprobación inexistente. JSON versionado es la referencia de reconstrucción sin pérdidas. Los archivos guardados por terceros no son controlados por KLS.

## Fuentes consultadas

- OWASP, CSV Injection: https://community.owasp.org/attacks/CSV_Injection — riesgo y limitaciones de escapes.
- Microsoft, Keeping leading zeros and large numbers: https://support.microsoft.com/en-us/excel/keeping-leading-zeros-and-large-numbers — coerción numérica, precisión de 15 cifras e importación como texto.
- LibreOffice, Text Import: https://help.libreoffice.org/latest/en-US/text/shared/00/00000208.html — evaluación de fórmulas y campos como texto.
- ONLYOFFICE, Getting data from TXT/CSV file: https://helpcenter.onlyoffice.com/docs/userguides/spreadsheet-editor/tools-and-settings/import-data — asistente de importación.

No se ha ejecutado Excel, Calc, ONLYOFFICE ni la futura CLI. Versiones exactas y técnica de escape pendientes de comprobación. Google Sheets excluido de las pruebas obligatorias offline.
