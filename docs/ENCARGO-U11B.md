# Encargo U11-B: correcciones de la revisión de U11

Cada punto: rojo, corrección, un commit. Donde contradiga a `ENCARGO-U11.md`, manda este. No cambia ninguna cifra de `evaluation`, salvo el punto 2.

## Comportamiento

1. **Vacío.** `--` en `show` (esquema y tablas) y en lo que dicen `set` y `swap`; `·` solo es el carácter. `USO.md`, también.
2. **Inicios (Q97).** Una línea vacía no es un inicio: C(LF, LF) no cuenta ni arriba ni abajo. Caso: 300 líneas `- punto N` separadas por una en blanco → el aviso nombra `-` con el 100 %; el umbral de 100 se mira sobre los inicios que cuentan.
3. **`swap` con la mayúscula implícita.** Con `--level`, se intercambia lo que cada tecla hace en ese nivel: antes de intercambiar, una mayúscula implícita se convierte en explícita, y si el resultado coincide con la implícita de su tecla vuelve a serlo. `swap C01 C02 --level shift` en iso: C01 escribe `S` y C02 `A` con Shift. `swap E01 C01 --level shift`: E01 escribe `A` y C01 `!`. Vacío por vacío: se dice que no cambia nada.
4. **Capa inexistente.** `swap --layer` y `show`, `export` igual: código 3, con las capas que hay. `set --layer` sigue creándola.
5. **Teclado de versión 1.** Al reescribirlo como 2 se avisa, una vez, de que un `zka` anterior no lo abrirá. El aviso de rótulos `Shift`, `Enter`, `AltGr` o `Caps` sale siempre que haya uno así en `base`/`plain` y ninguna tecla con esa función, sea cual sea la versión; también en `analyze`.
6. **Reglas del corpus.** `analyze` dice, en consola e informe, las reglas con que se contó el objetivo, como `profile show`, y que lo quitado no está en ninguna cifra. «Del texto entero» pasa a «De todo lo contado».
7. **Aviso `()`.** Sin teclas que nombrar, no hay lista.
8. **Supuestos, también en consola:** una línea con Shift por cada carácter, dedos fijos y orden de los modificadores.
9. **Equilibrio.** Se marca la vista que corresponde a la política de pulgares: con pulgar en `include`, sin pulgares en `exclude`; las demás siguen.
10. **Por qué falta.** En la lista de lo que no se puede escribir, una columna con la causa: no está en el teclado; está en una tecla sin dedo; en una capa que nada activa; falta Shift o AltGr; los dedos chocan; `--key`. Y otra con el % de lo contado, que en una mezcla es lo único que hay.
11. **`--key`:** la tecla se nombra como en las demás órdenes (id o carácter); si no escribe ese carácter, código 2.
12. **Redondeo.** Un porcentaje menor que 100 que al redondear dé 100 se escribe `>99,99 %` (según los decimales); el menor, `<0,01 %`. Solo en `analyze`.
13. **KLE.** `export` avisa de lo que se perderá si lo hay: teclas muertas, capas, activación de capa, mayúsculas anuladas y niveles sin pareja. Solo lo que haya.
14. **Informe.** Orden: de qué, avisos, cobertura y mapa, cargas, y después lo demás. Los avisos no se repiten. Un rótulo que no quepa en su tecla del mapa se recorta sin tocar el borde.
15. **Ayuda.** `zka keyboard` no ofrece `external:` como objetivo.

## Estructura

16. **Los cocientes, en el núcleo.** `Analysis` da por 1000 grafemas, las tres coberturas y la parte de cada tecla; `Fraction` no se construye fuera. La consola solo presenta (`ARCHITECTURE.md`).
17. **`Metric`** sin `non_exhaustive`, y la consola con un solo `match` sin `_` que dé nombre y frase. La lista de métricas la da el núcleo.
18. `Function::from_name`, una sola tabla de nombres. Contorno y límites de una tecla, una sola vez en `keyboard`. `Finger::hand` y `Finger::rank`; el `Rank` de rutas pasa a `Preference` (GLOSSARY reserva el rango al dedo).
19. En `caps.rs` y `farther`, tipos con nombre en lugar de posiciones de una lista. `measure`, partida en piezas con nombre. `is_label` y lo que nadie use fuera, privado. `turned` de `kle.rs`, dos nombres. Restos de `analyze.rs` (`quotient`, `sections`).
