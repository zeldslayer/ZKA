# Encargo U7-E: correcciones de la revisión de U7

Cada punto: rojo, corrección, un commit. Donde contradiga a `ENCARGO-U7.md`, manda este.

1. **Proyecto nuevo.** Una orden que crea el proyecto lo hace entero en un temporal junto al destino y solo al final le da su nombre, sin pisar. Si entretanto alguien lo creó, código 6 y no se toca. Se elimina todo borrado de `self.path`. Queda resuelta también la creación simultánea que daba código 5 (límite de `U6.md`).
2. **Tablas ajenas: nada se pierde ni se inventa en silencio.**
   - **Separador:** entre los que aparecen, el que da el mismo número de columnas (dos o más) en las primeras 20 filas; en empate, el de la extensión y luego tabulador, `;`, `,`. `--delimiter tab|semicolon|comma` en `stats import` lo fija.
   - **Comillas:** RFC 4180 con todos los separadores. Con tabulador, un campo que empieza y acaba en comillas bien formadas se descomilla, y uno que no, como `"` suelto, se toma tal cual.
   - **Columnas:** una fila con más o menos columnas que la primera es error con su línea (una línea vacía se ignora). Sin encabezado, si la tercera columna es numérica en la primera fila, error: puede ser una coma decimal; se resuelve con `--value-column` o con otro separador.
   - **Encabezado:** la primera fila lo es si su valor no tiene ningún dígito. Con dígitos y sin ser un número válido, error en la línea 1. Se dice en el canal de errores qué se tomó por encabezado.
   - **Exportación literal de ZKA** (`grapheme_1`): error que explica que se exporte protegida o en JSON.
   - Con `count` vacío en la primera fila de datos se usa `share_percent`. Un `<0.00000001` es error con su línea y remite a JSON.
   - `--total` con más de una familia: código 2.
3. **Archivos vecinos del proyecto.** Tampoco se exporta a `<proyecto>-journal`, `-wal` ni `-shm`: código 6.
4. **`fingerprints`** es `null` siempre que no se pidan, también sin documentos.
5. **`compare`** entre conteos y porcentajes, exacto: C·10^d·100 y P·T en enteros, con d los decimales que la tabla usa. Si no cabe en 128 bits, `f64`, y se declara. Caso: A = `a;1`, `b;1` completa; B = `a;50,000000005`, `b;49,999999985` → `a` `+<0,00000001`, `b` `-0,00000002` (−1,5·10⁻⁸, empate al par).
6. **Hostil.** Todo valor citado en un error se recorta a 80 caracteres. Familias, reglas y demás listas cuentan para `max_patterns`. En el ZIP, dos `project.zka` es error, y se comprueban los 16 primeros bytes de SQLite antes de seguir descomprimiendo.
7. **`--with-fingerprints`** con `external:` es código 2.
8. **El compuesto lleva `sha256`** en el JSON, con la forma canónica de `U5.md` sobre los resúmenes que lleva el archivo; si no cuadra, error.
9. `--overwrite` conserva los permisos del archivo que reemplaza. `project info` cuenta la estadística externa.
10. **Documentos:** corregir lo que esto cambia; límites: proyecto 2 de solo lectura no se puede consultar sin migrarlo; 5.000.000 de trigramas externos, 12,5 s y 1,5 GiB (medido por la revisión). El trigrama `"a"` en TSV se escribe `«" a "»`.
11. **Resumen `ZKA-EXTERNAL/1`:** fija en una prueba los valores que da `/tmp/dig.py`, escrito por la revisión desde `docs/U7.md`, sin cambiarlo. Copia el programa a `tests/data/` si es breve y no lee nada de fuera.
