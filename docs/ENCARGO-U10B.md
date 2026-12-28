# Encargo U10-B: correcciones de la revisión de U10

Cada punto: rojo, corrección, un commit. Donde contradiga a `ENCARGO-U10.md`, manda este.

1. **El proyecto no se pisa.** `new`, `import`, `export`, `set`, `swap` y `finger` pasan en `keep` la ruta del proyecto elegido (`--project`, `ZKA_PROJECT` o la de por defecto), que no tiene que existir. Además, ninguna reemplaza un archivo que empiece por `SQLite format 3\0`, sea el proyecto que sea. Código 6 en ambos, sin tocar el archivo.
2. **`text`:** como mucho 64 puntos de código. En KLE, una leyenda más larga pasa a rótulo recortado y cuenta como no conservada. Caso: `q` y 65535 U+0301 → `import` 0, `show` 0. En el formato propio, error con su sitio.
3. **SVG.** Ningún texto se sale de su tecla: 1 em por carácter ancho (CJK, kana, ancho completo, emoji) y 0,7 em por los demás; se reduce hasta 7 y, si aún no cabe, se recorta con `…` y queda entero en un `<title>` del grupo. Se centra con `dy`, sin `dominant-baseline`. Casos: `半角/全角`, `WWWWWWWW` y un rótulo de 39 caracteres en 1 u.
4. **Nombre de KLE:** controles a espacio y recorte a 200, con aviso. Vacío: `KLE`.
5. **Leyenda de solo controles o espacios de control:** tecla vacía y leyenda no conservada. Un espacio de verdad (U+0020) sigue siendo letra.
6. **Confusión de archivos.** Un KLE donde va un teclado: «parece un archivo de KLE: se trae con keyboard import». Un teclado donde va un KLE: «ya es un teclado de ZKA». Código 4.
7. **Letras `japanese`:** `¥` y `\` solo en jis; en los demás, sin sitio. Retroceso y Shift se conservan en ansi e iso.
8. **`import` sobre su propia fuente:** código 6, aun con `--overwrite` y con otro nombre del mismo archivo.
9. **Medidas:** `w` y `h` desde 0,01.
10. **HTML de KLE.** Al leer se descifran `&lt; &gt; &amp; &quot; &nbsp;` (este, espacio U+00A0). Al escribir, `<` seguido de letra, `/`, `!` o `?` va como `&lt;`, y `&` seguido de letra, cifra o `#`, como `&amp;`. Lo que se exporta con ellos se relee igual.
11. **Consola.** `finger … --rest` dice qué tecla deja de ser el reposo de ese dedo. `show` marca el pulgar compartido (`RT+LT`). `TECLA` admite `U+00F1`. El mensaje de `set` dice «una tecla escribe un solo carácter».
12. **Guía.** El archivo de KLE se sube como archivo (no se pega); en PowerShell los signos van entre comillas o como `U+003C`; la barra es `A03` o `" "`; si se importa un KLE, `´` y `` ` `` exportados como rótulo vuelven como letra.
