# Encargo U13-A2: correcciones de la revisión de U13-A

La revisión independiente (sobre e3df51c) halló seis fallos que pierden o cambian trabajo. Donde contradiga a `ENCARGO-U13A.md`, manda este. Cada punto: una prueba que falla, la corrección, un commit.

## Los borradores del panel (A1 a A6)

Causa común: lo escrito en un campo y aún sin aplicar solo lo conoce la interfaz, y las órdenes que cambian algo no llegan en orden.

1. **Una sola cola.** Toda orden que cambia o depende del estado (`edit`, deshacer, guardar, abrir, elegir texto, opciones, exportar, cerrar) pasa por una cola única: la siguiente sale cuando la anterior ha contestado. Vale también para dos opciones seguidas (D1).
2. **Resolver antes de seguir.** Guardar, guardar como, abrir, exportar, intercambiar, deshacer, cambiar de tecla y cerrar aplican antes el borrador y esperan. Si se rechaza, se para, se lleva el foco al campo y se dice por qué; nunca se escribe «Guardado.» con algo sin aplicar.
3. **Esc** deja lo que había, sin cambio, marca ni copia.
4. **Clase:** al elegirla se aplica si con lo escrito basta; si falta algo, el foco va al campo. Vaciar un campo de texto es «Vacío».
5. **Un borrador pertenece a lo que había debajo.** Si eso cambia (intercambio, deshacer, otro teclado), se descarta.
6. **Cerrar** la ventana pregunta también si solo hay un borrador. Si la página no contesta en 2 s o ha muerto, pregunta un diálogo del sistema; nunca queda una ventana que no se puede cerrar (B2).
7. La lógica de los borradores y de la cola va en funciones puras o en un módulo sin React, con pruebas que reproducen A1 a A6.

## Engaños y encargo

8. **Repetidos (B1).** La señal fuerte no se apaga al guardar ni al reabrir: es para todo grafema con más sitios que en el teclado de fábrica de la misma forma y letras por defecto (y dos como mínimo). Sin forma de fábrica conocida, todos.
9. **Recuperación (B3, B4, B5, C4, D3).** Una copia ilegible no esconde a las demás: se dice y se sigue. Si hay varias, se ofrecen todas, con nombre y hora. Una copia igual a su archivo se borra sin preguntar. Si no se puede escribir la copia, la ventana lo dice al momento y se reintenta. `discard_recovery` sin nada ofrecido no borra nada. Los `.lock` sin copia y sin dueño vivo se limpian al arrancar.
10. **Exportar (B6).** Se ven todos los avisos de lo que se pierde, y que se ha exportado.
11. **Carga (D2).** Mientras se calcula, el mapa y sus porcentajes también se atenúan.
12. **Guardar (C1, C3).** «Guardar como» sobre un enlace sigue el enlace. Si el archivo ya no existe, se dice eso y no que ha cambiado. Un archivo de solo lectura no se reemplaza: se dice (C2).
13. **Diferencia (D8).** En un teclado sin guardar, la columna dice «vs. al abrir».
14. **Diferencia mínima:** «menos de +0,01 pp» y «menos de −0,01 pp», en lugar de `+<0,01 pp`.
15. **Olvidar (D6)** borra rutas y también las copias que no estén en uso, y lo dice antes. **Ver todas (D7)** deja de calcular siempre que no esté abierta.
16. Textos propios de Rust (`ventana/app`) en un solo archivo, por idioma.
