# Encargo U13-B2: correcciones de la revisión

La revisión independiente de U13-B (e728263) no halló corrupción silenciosa ni cifras falsas, y la consola es idéntica. Demostró 12 fallos. Lo que sigue manda sobre `ENCARGO-U13B.md` donde difieran. Prueba roja antes de cada corrección.

1. **Proyecto interrumpido (F1).** Si el proceso muere al guardar, queda `p.zka-journal` y la ventana no vuelve a abrir el proyecto. Al abrirlo o importar en él se distinguen dos casos:
   - Otro programa lo está usando: se dice eso.
   - Quedó a medias: se dice, se advierte de **no borrar `…-journal`, porque dañaría el proyecto**, y se ofrece «Recuperar». Solo si se acepta, SQLite deshace lo incompleto; después se verifica y se abre. Con otro escritor activo no se recupera nada.
   - Esperado: tras cortar el proceso en cualquier momento de la publicación y recuperar, los corpus, las versiones y sus cifras son los de antes o los de después completos; `project verify` da 0; si el corte es anterior a confirmar, el contenido es el de antes.
2. **Cancelar y cerrar (F2).** «Cancelar y cerrar» cancela al momento y espera a que acabe, antes de cualquier otra pregunta. Si la importación ya se había guardado, se dice. Esperado: el proyecto, byte a byte igual aunque la pregunta siguiente quede abierta.
3. **Consultar mientras se importa (F3).** Las lecturas de esta misma ventana no hacen fallar la publicación: se espera a que acaben, o se interrumpen y se repiten después. Se puede cancelar durante la espera. Con otro programa ocupando el proyecto se espera el tiempo de siempre, también si su diario está abierto en ese instante, y se dice «ocupado», no «a medias».
4. **Comparar con… (F4).** El control enseña siempre lo que compara la tabla. Reabrir el mismo proyecto tras importar conserva la comparación si el texto sigue. Elegir arriba el texto con que se compara quita la comparación.
5. **Diálogo de importar (F5).** Que acabe o falle una importación no toca lo escrito en el diálogo abierto. «Corregir…» recupera lo que se pidió en la que falló.
6. **Nombre con invisibles (F6).** Se usa el nombre real, no el escapado. Esperado: se puede añadir a `Notas ⌨️`.
7. **Imagen por carga (F7).** El porcentaje cabe entero en todas las teclas de todas las formas, con AltGr y con `100,00 %`; si hace falta, con letra más pequeña. Nunca se recorta una cifra. La vista de la ventana, igual.
8. **Quitar y cortar (F8).** Los dos campos aceptan los caracteres escritos y `U+` seguido de 4 a 6 cifras hexadecimales para los que no se pueden escribir. Debajo se enseña lo entendido (`se quitarán: U+000A, coma, ␠`). Un `U+` no válido se dice y no deja importar.
9. **Flecha (F9)** en tablas de más de 357.142 filas: parte de la primera fila a la vista.
10. **Proyecto antiguo (F11).** Desde «Otro que ya existe» se puede añadir a uno de sus corpus, con la misma pregunta de convertir.
11. **Foco (F12).** Al cambiar de pestaña, el foco deja el campo oculto y pasa a la pestaña; el borrador se resuelve como al perder el foco.
12. **Paso al proyecto importado.** Si no se puede reabrir al acabar, la ventana y la sesión siguen de acuerdo en qué proyecto está abierto, y se dice.
13. **Fallo por archivo.** Con «un archivo, un documento» el mensaje dice también la línea, como pide el encargo; la consola no cambia.
14. **Menores.** El foco vuelve a la tabla al volver a su pestaña. Los avisos no tapan la última fila. En «Carga» sin texto elegido pero con proyecto abierto, se pide solo elegir texto. En la pregunta de convertir, el foco inicial va a «Cancelar».

**Se acepta y se documenta (F10):** matar el proceso puede dejar una carpeta `.zka-tmp-…`, que no pisa nada y se puede borrar. En una carpeta comprimida, la comprobación de espacio puede quedarse corta: el proyecto sigue íntegro.

## Segunda vuelta

La segunda revisión (3ca7994) halló esto en las correcciones:

15. **Lo que se ve es lo que se importa (H1, grave).** Cada elección de archivos, carpeta o proyecto recibe en Rust un número; el formulario lleva los números y Rust importa exactamente esas rutas. «Corregir…» y «Volver a intentar…» recuperan los de la importación que falló, aunque después se haya elegido otra cosa. Un número desconocido se rechaza. Las rutas siguen sin llegar de JavaScript. Esperado: en la reproducción de la revisión, `malo.txt` entra en `A.zka` y `B.zka` queda byte a byte igual; también con «Uno nuevo», con carpeta y tras cancelar.
16. **Mirar no suelta bloqueos (H2).** Leer una copia de un proyecto antiguo toma turno de lectura, como cualquier lectura de la ventana. Esperado: otro programa que escribe mientras se confirma espera o recibe «ocupado», y nada de lo confirmado se pierde.
17. **Fin de la importación (H3).** Estado y proyecto se leen a la vez: nunca `project` sin `done`. Esperado: 0 de 300 en la carrera de la revisión.
18. **Enlace a un proyecto (H4).** El diario se busca junto al archivo real: por un enlace también se pregunta.
19. **Menores.** Un proyecto que no vale en «Otro que ya existe» se dice dentro del diálogo y no queda elegido. Los avisos no tapan las cabeceras de la tabla. `U+` con más de 6 cifras no vale. Lo entendido no repite signos.
