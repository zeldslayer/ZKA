# Encargo U6-B: correcciones de la revisión de U6

Cada punto: prueba en rojo, corrección, un commit. Donde contradiga a `ENCARGO-U6.md`, manda este.

1. **Ruido de `f64` en las mezclas.** El error de una tasa de mezcla es menor que 1e-14 relativo, así que se presenta con 14 cifras significativas.
   - Orden y redondeo parten del valor en 14 cifras significativas (decimal exacto, empate al par sobre él). Así 23/40 en una mezcla de un componente da 58 % con 0 decimales, como el corpus.
   - Diferencia: si |A−B| ≤ 1e-13 × el mayor, es `0`. Si no, se ordena por |A−B| redondeado a 1e-14, y los empates por patrón.
   - Casos: banana frente a `mix solo b=1`, n2 → tres diferencias `0` en orden `an`, `ba`, `na`. `dbbacaabdd`=1 y `dbcbd`=1, n1 → `a` antes que `c`, las dos 15 %.
2. **Escritura del resumen.** Si la operación ya se hizo y falla escribir la confirmación, código 0 y aviso en el canal de errores. Los datos que se piden (`list`, `show`, `compare`) siguen dando 1.
3. **Escape.** Todo texto ajeno que se escriba (nombres, rutas, argumentos, detalles del almacén) pasa por el mismo escape que la vista humana de los patrones, salvo que el espacio normal queda igual. Cubre controles, saltos de línea, bidireccionales y los de `is_invisible`. El carácter `␠` real se ve `[U+2420]` en la vista humana.
4. **`--opción=valor`** además de `--opción valor`, para toda opción que lleve valor; en una que no lo lleva es código 2. `--pattern=-` y `--contains=-` funcionan. `Lang::detect` reconoce los mismos argumentos que el resto: `--pattern -- --lang en` sale en inglés.
5. **Familias sin comas.** PowerShell parte `n1,n2` en dos argumentos. `--families` acepta también `+`, y la ayuda y la guía enseñan `n1+n2+n3+s1`.
6. **Nombres.** Al crear o renombrar se rechazan (código 2, con explicación) los nombres que terminan en `@` y dígitos o empiezan por `compose:` o `corpus:`.
7. **Mensajes.** «No existe» dice qué nombre o versión y, si hay un compuesto (o corpus) con ese nombre, cómo se escribe. «El proyecto no existe» dice la ruta y nombra `--project` y `ZKA_PROJECT`. Los fallos al crear o abrir dicen la ruta. Si lo que impide crear es un `-journal`, `-wal` o `-shm`, se nombra ese archivo. Una opción desconocida menciona `--` y `--opción=valor`.
8. **`--plain` sin `--limit`** da todas las filas.
9. **Ayuda.** `zka GRUPO` sin orden y `zka GRUPO help` dan la ayuda del grupo, código 0. `--version` con cualquier otra cosa, código 2.
10. **Carpeta** con una entrada `.txt` que no se puede leer como archivo (enlace roto): código 1 y su ruta; no se omite. Una subcarpeta llamada `x.txt` se ignora.
11. **Memoria.** `stats` no copia los patrones: ordena referencias y escribe fila a fila. Mide antes y después con 2 millones de trigramas distintos.
12. **Peso normalizado** positivo que redondea a cero: `<0,00000001`.
13. **Documentos.** `U6.md`: límites de memoria medidos, patrones que `U+…` no puede expresar (indicadores regionales o marcas sueltas), reglas de varios puntos de código que `profile` no nombra, órdenes simultáneas; retirar el límite de los MB en terminal. `USO.md`:
    - corrige el orden para que nada de lo comparado o mezclado se repita, y que las salidas mostradas sean las reales de seguir la guía entera;
    - archivos en Windows-1252: importar aparte solo el archivo señalado y después `add` con el resto;
    - explica en una línea grafema, ventana, patrón y «por 100 grafemas»;
    - pesos con punto (`notas=0.5`), porque PowerShell parte la coma;
    - para construirlo hacen falta también las Build Tools de C++; carpeta de Documentos que quizá esté en OneDrive;
    - cómo abrir una copia: `--project copia.zka`.
    `README.md` enlaza `U6.md` y `USO.md` y nombra el programa.
