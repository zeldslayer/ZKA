# Encargo U4-C: correcciones de la revisión de U4

Cada punto: prueba en rojo, corrección, un commit. Las pruebas existentes no se modifican.

1. **Archivo manipulado.** `open` ejecuta `PRAGMA quick_check(1)` después de comprobar cabecera y tablas; si no da `ok`, `Corrupt`. Pruebas: un árbol B con hijos repetidos (dos punteros de una página interior a la misma página) → `open` da `Corrupt`.
2. **Diario huérfano.** `back_up` y `create` dan `AlreadyExists` si junto al destino existe `<destino>-journal`, `-wal` o `-shm`, y no los tocan. La documentación deja de declararlo como límite.
3. **Versiones incompatibles.** `back_up` las copia: comprueba la integridad de SQLite de la copia y todas las versiones compatibles, y no falla por una `Incompatible`. `verify` comprueba todo lo compatible y solo al final informa `Incompatible`, de modo que un `Corrupt` manda. Si el esquema del archivo (`user_version`) es otro, `open` sigue fallando.
4. **`list`.** Comprueba que los documentos de cada versión son la suma de los de sus particiones; si no, `Corrupt`. Se documenta que no recalcula el resumen.
5. **Versión 0.** Cargarla, listarla o verificarla es `Corrupt`; también una versión mayor que `last_version` al publicar, listar o verificar.
6. **Errores de SQLite.** Un formato de esquema no admitido y una violación de restricción por datos manipulados son `Corrupt`, no `Storage`. Disco lleno, permisos y falta de memoria siguen siendo `Storage`.
7. **Rutas.** La ruta final se comprueba abriéndola antes de responder que el respaldo está hecho; si no se puede abrir, se retira lo creado y se devuelve el error.
8. **Sin enlaces duros.** No se cae a un `rename` que sobrescribe. Donde no hay enlaces, el destino se reserva con `create_new` y se reemplaza ese archivo propio.
9. **`docs/U4.md`:** velocidad de A2 (antes y después, con el mismo texto), ocupación, concentración y tamaños de partición y de pliegue por K en la tabla, `-journal` del temporal tras una interrupción, crecimiento del manifiesto con las líneas distintas en `add_lines`.
