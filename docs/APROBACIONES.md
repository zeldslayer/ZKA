# Aprobaciones de la reconstrucción

Registro append-only. Continúa Q1–Q48 del Wayfinder histórico.

| Pregunta | Fecha | Respuesta del propietario | Efecto |
|---|---|---|---|
| Q49 | 2026-12-25 | «Haz de nuevo U1, además quisiera q te integres con github para revisarlo en linea y git local como respaldo» | Autoriza la nueva U1 con las interfaces de Q44 y el uso de GitHub. No acepta U1 ni autoriza U2 |
| Q50 | 2026-12-25 | «Si» | Q42 se limita al código aceptado. En la unidad abierta se puede corregir y refactorizar con registro. Siguen exigiendo confirmación: optimizaciones, comportamiento aprobado, interfaces públicas, resultados esperados, formatos, privacidad, alcance y código aceptado |
| Q51 | 2026-12-25 | «Si» | Al cerrar U2, prototipo desechable de SFB y alternancia en QWERTY con conteos reales. No es código de producto |
| Q52 | 2026-12-25 | «Si» | Nuevo requisito: importar tablas de frecuencias externas, con conteos o porcentajes, en U7 y marcadas como externas. Lo que falte es «no disponible», nunca cero; sin documentos no hay intervalos. Detalle por especificar antes de U7 |
| Q53 | 2026-12-25 | «Me referia visualmente, como para llevarlos a sus programas correspondientes o ser de base para crear las teclas como tal» | D-018 no cambia. Se confirma la exportación visual ya prevista (KLE, SVG y PNG: D-007, D-053, F18). Interpretación: «las teclas como tal» son las teclas físicas con sus leyendas |
| Q54 | 2026-12-25 | «Si» | U1 aceptada en el commit c40b38b con los límites de `U1.md`. Autoriza exclusivamente U2 (F01–F03, Q10–Q12, Q47). Desde aquí Q42 protege el código de U1 |
| Q55 | 2026-12-25 | «Si» | Seis reglas: (1) en texto manual se retira un U+FEFF inicial y se avisa; (2) marca contraria a la elección: rechazo; (3) `FF FE 00 00` en automático: rechazo y elección explícita; (4) bytes sin asignar de Windows-1252: rechazo; (5) con reparación autorizada, un U+FFFD por fragmento inválido, con recuento; (6) aviso de caracteres invisibles sin eliminarlos |
| Q56 | 2026-12-25 | «Si» | Cambio interno en U1 ya aceptada: compartir la normalización base y el contador con U2, sin cambiar funciones públicas, resultados ni pruebas |
| Q57 | 2026-12-27 | «Si» | U2 aceptada en el commit 5e970eb con los límites de `U2.md`. Desde aquí Q42 protege también su código. Queda autorizado el prototipo de Q51 |
| Q58 | 2026-12-27 | «sí» | Reparto por modelo: Opus dirige, fija valores esperados y revisa; Sonnet implementa; Haiku localiza. Se estrena con la revisión independiente de U1 y U2 |
| Q59 | 2026-12-27 | «si» | Autoriza corregir los hallazgos 1 a 7 de `REVISION-U1-U2.md` en U1 y U2, sin cambiar ningún conteo |
| Q60 | 2026-12-27 | «Si» | Autoriza U3: identidad documental KLS-FP/1 y perfil estadístico de un corpus (Q13–Q17). Incluye los hallazgos 8 y 10 y los cambios aditivos que exija en `import.rs` |
| Q61 | 2026-12-27 | «La española» | Distribución de referencia del propietario: QWERTY de España. El prototipo Q51 supuso la latinoamericana |
| Q62 | 2026-12-27 | «Sí» | U3 aceptada en el commit f8f2080 con los límites de `U3.md`. Autoriza corregir en U2 el límite de memoria que burla U+0F73 |
| Q63 | 2026-12-27 | «Sí» | Nuevo requisito: al importar, opción «una línea, un documento», elegida por archivo y nunca por defecto |
| Q64 | 2026-12-27 | «Sí» | Autoriza U4 (persistencia, particiones y pliegues, Q18–Q23) y la optimización del conteo, con medición antes y después e igualdad exacta de conteos |
| Q65 | 2026-12-27 | «Si» | U4 aceptada en el commit 7f9a0c9 con los límites de `U4.md`. Incluye en `analyze` el posible cambio de motivo cuando un archivo tiene varios fallos y que los grafemas distintos cuenten para `max_entries` |
| Q66 | 2026-12-27 | «Si, como opcion desactivada por defecto y dentro de U5.» | Perfiles sin huellas, como opción desactivada por defecto. Autoriza el cambio de interfaz de U3 que exige |
| Q67 | 2026-12-27 | «Si» | Autoriza U5: composición de corpus y advertencias de representatividad (Q24–Q29, TP-025) |
| Q68 | 2026-12-27 | «Si» | U5 aceptada en el commit 87f1d9d con los límites de `U5.md`, incluida la versión 2 del formato del almacén |
| Q69 | 2026-12-27 | «Si» | Autoriza U6: programa de consola con las reglas Q31, Q33, Q34 y Q36 |
| Q70 | 2026-12-27 | «Que practico seria el .exe?» | Pregunta, no decisión. El ejecutable para Windows sigue sin autorizar |
| Q70 | 2026-12-28 | «Si» | Autoriza generar un ejecutable para Windows al cerrar cada unidad, descargable solo desde el repositorio privado |
| Q71 | 2026-12-28 | «Si» | U6 aceptada en el commit f30b609 con los límites de `U6.md` |
| Q72 | 2026-12-28 | «Si» | Autoriza en U1 un cambio mínimo: hacer pública la lista de reglas de `corpus::Profile`, solo de lectura y sin cambiar ningún cálculo |
| Q73 | 2026-12-28 | «Si» | Autoriza U7: intercambio (Q21, Q32, Q35) y estadística externa (Q52) |
| Q74 | 2026-12-28 | «Si» | U7 aceptada en el commit 2fe5b89 con los límites de `U7.md` |
| Q75 | 2026-12-28 | «Si» | Autoriza U8 y U9 como un solo bloque: calibración y rendimiento, paquete y preparación de la aceptación de V1. El propietario prueba en su equipo su corpus de 1M de líneas y un CSV en Excel |
| Q76 | 2026-12-28 | «Si» | Autoriza en U6 que `profile show` muestre F (10 por defecto, con opción de cambiarlo) y el tamaño de cada pliegue, sin guardar F ni cambiar cálculos o formatos |
| Q77 | 2026-12-28 | «lo probé en otra PC con el cual te envio tus resultado» | Prueba en un Windows 10 Pro real en lugar de Windows Sandbox. Resultado en `ACEPTACION-V1.md` |
| Q78 | 2026-12-28 | «si eso arregla ese problema» | Autoriza en U7 elegir el decimal del CSV, para combinar `;` con punto, sin cambiar lo que sale por defecto. Condicionada a que Excel lo lea bien |
| Q79 | 2026-12-28 | «Si» | Excepción a T-101.1: V1 se puede cerrar sin la prueba en un Windows 10 limpio y sin red. No cuenta como superada; hay que hacerla antes de dar ZKA a otras personas |
| Q80 | 2026-12-28 | «Si» | Confirma TP-001 (K=256), TP-002, TP-003, TP-012 (F=10), TP-016, TP-022 en su parte de V1, TP-026 y TP-028 como registro. Siguen provisionales TP-025 y TP-027 |
| Q81 | 2026-12-28 | «Si» | V1 aceptada, con U8 y U9, en el commit a7ccceb, con los límites documentados y la excepción de Q79. La condición, abrir el proyecto en un segundo equipo, se cumplió el mismo día |
| Q82 | 2026-12-28 | «Sí» | Orden de V2: U10 teclado, U11 primer análisis, U12 elegir la ventana, U13 editor visual, U14 esfuerzo y distancias, U15 comparar y cerrar. El análisis va antes que los prototipos, al revés que en `norma/ROADMAP.md`. Detalle en `PLAN-V2.md` |
| Q83 | 2026-12-28 | «Sí, también contemplar otros formatos.» | Autoriza solo U10: geometrías ANSI, ISO, JIS, Corne y Sofle, asignación de letras, digitación, KLE de entrada y salida y dibujo SVG, desde la consola. Qué «otros formatos» entran está por precisar (Q85) |
| Q84 | 2026-12-28 | «Sí» | Teclado de referencia: ISO, distribución de España, digitación tradicional y espacio con el pulgar derecho. Editable por teclado |
| Q85 | 2026-12-28 | «Me refiero a otras formas de teclado.» | «Otros formatos» de Q83 son formas físicas de teclado, no archivos de otros programas. No nombra cuáles: se pregunta en Q86. KLE sigue como único intercambio de U10 |
| Q86 | 2026-12-28 | «Si, Considerar agregar el Ergodox.» | Se añaden la cuadrícula de 4x12 y Ferris (34 teclas). ANSI, ISO y JIS llevan solo el bloque principal; Corne, 42 teclas. ErgoDox (76 teclas) se consideró y se incluye: su placa original es pública y se puede medir |
| Q87 | 2026-12-28 | «Sí, aparte» | En U10 cada teclado es un archivo aparte; pasará al proyecto `.zka` cuando haya evaluaciones que guardar. Mientras, el respaldo del proyecto no los incluye |
| Q88 | 2026-12-28 | «Si» | Un archivo JSON propio por teclado con forma, dedos y letras separados. Al importar de KLE los dedos quedan sin asignar y se avisa |
| Q89 | 2026-12-28 | «Si» | Grupo `zka keyboard`: `presets`, `new`, `show`, `set`, `swap`, `finger`, `import` y `export` |
| Q90 | 2026-12-28 | «Sí, pero después de probar el `.exe`» | Aceptación de U10 condicionada a que el propietario pruebe el ejecutable. Hasta que lo confirme, U10 no está aceptada ni se fusiona a `main` |
| Q91 | 2026-12-28 | «Sí, despues de acpetar U10» | Autoriza U11 desde que U10 quede aceptada; antes, no se empieza |
| Q90 | 2026-12-28 | «Todo salió bien, Fusiona U10 en main» | Condición cumplida: probó el ejecutable de la rama `u10`. U10 aceptada en el commit 1ee6277 con los límites de `U10.md`; desde aquí Q42 protege su código. Autoriza la fusión a `main`. Con ello U11 queda autorizada (Q91) |
| Q92 | 2026-12-28 | «Si» | Un salto de línea pulsa Enter; en un teclado sin Enter, interrumpe y baja la cobertura |
| Q93 | 2026-12-28 | «Claro, pero que sea sola, Shift, AltGr, Shift+AltGr, Enter o tecla muerta. Por otro lado hay teclados en los que los niveles funcionan como "capas" verificar si esta función está contemplada.» | Autoriza cambiar el código aceptado de U10: cuatro niveles por tecla y funciones Shift, AltGr, Enter y tecla muerta, con formato de teclado 2 que sigue leyendo el 1. Capas: la norma las pone en V4 (F15, F16, TP-030); adelantarlas se pregunta en Q98 |
| Q94 | 2026-12-28 | «Sí, ahora si el texto es amplio se también contemplar el uso de block mayus.» | La mayúscula va sola en Shift salvo que se indique otra. Bloq Mayús: la norma lo pone en V4; se pregunta en Q99 |
| Q95 | 2026-12-28 | «Dejar esas opciones visibles para flexibilidad del que quiera procesar el texto como priorizar el shift de un lado, usar ambos, etc.» | La forma de elegir ruta es una opción visible del análisis y no una regla fija. Las opciones concretas se preguntan en Q100 |
| Q96 | 2026-12-28 | «Si» | Orden `zka keyboard analyze TECLADO OBJETIVO`, con resumen en consola e informe HTML con mapa de calor |
| Q97 | 2026-12-28 | «Si» | Aviso solo de inicios de línea repetidos |
| Q98 | 2026-12-28 | «Si» | Se adelantan de V4 a U11 las capas que se activan manteniendo una tecla. Las fijadas, las de un solo uso, Layer-Tap y Mod-Tap siguen en V4 |
| Q99 | 2026-12-28 | «Sí» | Se adelanta Bloq Mayús como opción apagada por defecto, para dos o más mayúsculas seguidas. Las métricas de tres teclas salen «no disponible». El informe dice siempre cuántas mayúsculas van seguidas |
| Q100 | 2026-12-28 | «Si» | Opciones de Shift `opposite` (por defecto), `left` y `right`, con tabla que compara las tres; si el Shift pedido choca con el dedo de la letra, se usa el otro y se dice cuántas veces; elección manual de tecla para un carácter repetido |
| Q101 | 2026-12-28 | «Sí, justamente dependiendo el texto, en etapas posteriores (si aplica) también se debe mover la posición de las teclas en esas capas.» | Aprueba la capa y las funciones de fábrica propuestas. Requisito para el optimizador (V3): también debe poder mover lo que hay dentro de las capas; la norma lo tenía en V4 (F16). En U11, cada nivel y capa se edita e intercambia por separado |
| Q102 | 2026-12-28 | «Sí» | Confirma el alcance de U11. Se puede escribir el encargo |
| Q103 | 2026-12-28 | «Si» y «Probé el exe, y si fusiona correctamente» | U11 aceptada tras probar el ejecutable, en el commit 0f97506 y con los límites de `U11.md`; desde aquí Q42 protege su código. Autoriza la fusión a `main` |
| Q104 | 2026-12-28 | «Si» | Autoriza U12: dos prototipos de ventana desechables y ADR 0025 |
| Q105 | 2026-12-28 | «puede ser Tauri? comparar con las otras. Sobre la licencia, quiero una que sea libre pero con atribucion» | Prefiere Tauri, sin descartar el resto: pide la comparación. Tauri ya era uno de los dos prototipos; si se hace también el de Rust se pregunta en Q109. Licencia de ZKA: libre y con atribución; cuál se pregunta en Q110 |
| Q106 | 2026-12-28 | «Sí» | Criterios para elegir, por orden: funciona al extraer el ZIP, sin instalar nada ni internet (si falla, descartado); mover teclas es cómodo; se lee bien, también ampliado; tablas grandes fluidas; tamaño y memoria |
| Q107 | 2026-12-28 | «Si» | Una sola pantalla, igual en los prototipos: ISO y ErgoDox con zoom y giro, arrastrar para intercambiar y deshacer, niveles y capas, SFB y carga por dedo tras cada movimiento, tabla de 100.000 filas con búsqueda y orden, tarea larga con progreso y cancelar. Textos inventados; no guardan nada en los proyectos |
| Q108 | 2026-12-28 | «Si» | El propietario los prueba en sus dos equipos; el de Windows 10, sin internet. No sustituye a un Windows 10 limpio |
| Q109 | 2026-12-28 | «Si» | Se hacen los dos prototipos, Tauri + React y egui, empezando por comprobar Tauri en Windows 10 |
| Q110 | 2026-12-28 | «En caso de escoger alguna licencia cerrada que se pueda ver el codigo mas no usarlo, ¿chocaría con alguna libreria gpl, apache o mit que se use en este proyecto?» | Pregunta, no decisión. Respuesta: no choca con las dependencias actuales ni con las de los prototipos. La licencia se vuelve a preguntar en Q111 |
| Q111 | 2026-12-28 | «No no la dejaría, pero dejar decidir al final.» | La licencia se decide antes de publicar. Interpretación: no permitiría que otra persona venda una versión de ZKA. Eso descarta MIT y Apache-2.0, y también la GPL, que permite vender aunque obligue a dar el código. Mientras tanto, todos los derechos reservados y ninguna dependencia GPL |
| Q112 | 2026-12-28 | «Me resultan parecidos, pero tauri se siente más amigable. Por otro lado el consumo de RAM de egui es 170.7 mientras que tauri es 50.1» | Prueba en un equipo, con medidas en `U12.md`. Los dos abren; prefiere Tauri. No dice en qué equipo ni si probó el de Windows 10 sin internet. La elección se pregunta en Q113 |
| Q113 | 2026-12-28 | «Sí» | Ventana con Tauri + React. La descarga completa, con el motor dentro, es la principal; la ligera, que usa el motor de Windows, es una opción. Firme solo si la completa abre en su Windows 10 sin internet |
| Q114 | 2026-12-28 | «No era con internet, las medidas sin internet cuando se mueven las teclas rapidamente sube hasta 116 mb (el total es decir la suma de todos los subprocesos)» | Lo de Q112 se midió con internet. Sin internet, Tauri abre, deja mover teclas y llega a 116 MB sumando subprocesos. Interpretación: es el equipo de Windows 10, como se pedía; no lo dice, y se confirma en Q115 |
| Q115 | 2026-12-28 | «Si» | La prueba sin internet fue en su Windows 10. ADR 0025 aprobado y U12 aceptada con los límites de `U12.md`. Autoriza pasar sus documentos a `main`; el código de los prototipos no se fusiona |
| Q116 | 2026-12-28 | «Si» | Autoriza U13: editor visual y explorador de estadística, en Tauri + React. Primero, las preguntas; nada de código hasta cerrarlas |
| Q117 | 2026-12-28 | «Si» | U13 en dos entregas, cada una con su `.exe`: U13-A, editor con métricas; U13-B, explorador de estadística |
| Q118 | 2026-12-28 | «Si» | La ventana abre un proyecto `.zka` y se elige un corpus o mezcla. Importar textos, en U13-B. Sin proyecto se edita, sin métricas |
| Q119 | 2026-12-28 | «Si» | Teclado en el centro, métricas al lado con la diferencia frente a lo último guardado, y la tecla elegida debajo. El cálculo no frena la edición; mientras, las cifras viejas salen atenuadas |
| Q120 | 2026-12-28 | «Si» | Arrastrar intercambia los cuatro niveles de la capa a la vista; un interruptor lo limita al nivel visible |
| Q121 | 2026-12-28 | «Sí» | Se guarda al pedirlo, con aviso de cambios sin guardar y copia de recuperación |
| Q122 | 2026-12-28 | «Si» | Excepción a F07 y D-056: U13 no edita la forma física. Se elige un teclado de fábrica o se importa de KLE. Queda pendiente, sin fecha |
| Q123 | 2026-12-28 | «Si» | Ventana solo en español, con los textos aparte para añadir el inglés antes de publicar (D-071) |
| Q124 | 2026-12-28 | «Sí» | Permiso para llevar a una parte común el código aceptado de la consola que nombra métricas, da formato a las cifras y redacta avisos, sin cambiar nada de lo que escribe `zka` |
| Q125 | 2026-12-28 | «Sí» | Un ZIP completo con ventana y consola, y otro ligero sin motor. La ventana se llama `ZKA Ventana.exe` |
| Q126 | 2026-12-28 | «Sí» | A la vista: cobertura, SFB, SKB, SFS, alternancia, redirects y carga por dedo y mano. El resto, en «Ver todas»; las opciones, en un menú |
| Q127 | 2026-12-28 | «Sí, que la señal sea clara» | Panel de la tecla: niveles, dedo y función. Un carácter repetido se permite, con un aviso que se vea bien: en las teclas afectadas y con texto, no solo con color |
| Q128 | 2026-12-28 | «Sí» | Ofrece el último teclado y proyecto; las rutas quedan en la carpeta del programa y se pueden olvidar |
| Colores | 2026-12-28 | «me gustaría mejorar los colores presentados para cada tecla y también la carga, buscar esquemas de colores adecuados y dejarme decidir cual iría, también puede ser (para más adelante) diferentes esquemas de color a gusto del usuario» | Se le enseñan varios esquemas y elige (Q129). Elegir el esquema desde la ventana queda para más adelante; los colores van juntos en un solo sitio para poder añadirlo |
| Q129 | 2026-12-28 | «Colores: 1 Pastel y A Azul» | Color por dedo, Pastel; color por carga, Azul. Valores en `ENCARGO-U13A.md`. Elegir el esquema desde la ventana sigue para más adelante |
| Q130 | 2026-12-28 | «Sí» | Autoriza cambiar en U10 los colores del SVG de `zka keyboard export` a Pastel, y sus pruebas; el PNG de la ventana sale de ese SVG. No cambia ninguna cifra |
| Q131 | 2026-12-28 | «Sí, abre ligeramente más rápido la versión ligera, así como un consumo de RAM ligeramente menor.» | U13-A aceptada tras probar los dos paquetes, con los límites de `U13A.md`; desde aquí Q42 protege su código. Autoriza la fusión a `main`. Después, U13-B |
| Q132 | 2026-12-28 | «Sí» | Dos pestañas, «Teclado» y «Estadística», con el mismo proyecto |
| Q133 | 2026-12-28 | «Sí» | La ventana puede crear proyectos, importar archivos o carpetas y añadir textos a un corpus, solo al pedirlo, con progreso y cancelar. Cancelar deja el proyecto como estaba; añadir crea una versión nueva |
| Q134 | 2026-12-28 | «Sí» | Al importar se pregunta si el archivo es un documento o si lo es cada línea. Codificación automática; lo demás, en «Avanzado» |
| Q135 | 2026-12-28 | «Sí» | Tabla con n1, n2, n3 y pares separados; buscar, ordenar, hasta 8 decimales, comparar con otro texto y exportar CSV, TSV y HTML con los separadores de Windows |
| Q136 | 2026-12-28 | «Sí» | Crear mezclas, importar tablas ajenas, renombrar y borrar siguen en la consola; en la ventana se ven y se comparan |
| Q137 | 2026-12-28 | «Sí» | La imagen exportada con la vista por carga lleva el azul, los porcentajes y la escala |
| Variantes | 2026-12-28 | «Indícame en que momento se puede colocar variaciones de las distribuciones ISO y ANSI (me refiero a idiomas o versiones extendidas de algunas)» | Pregunta y petición. Se propone una unidad U13-C, entre U13-B y U14 (Q138 a Q140) |
| Q138 | 2026-12-28 | «Sí» | U13-C, variantes de ISO y ANSI, entre U13-B y U14. Amplía U10 sin cambiar los teclados que hay |
| Q139 | 2026-12-28 | «Sí, también añadir Dvorak, Colemak, Norman, minimak, malt, Qwpr, también la distribuciones QWERTZ o AZERTY.» | Los idiomas y formas propuestos, y además Dvorak, Colemak, Norman, Minimak, Maltron («malt», por confirmar) y QWPR. QWERTZ y AZERTY entran con alemán y francés |
| Q140 | 2026-12-28 | «Sí, evaluar contemplar teclados 100%, TKL u otros porcentajes.» | El teclado numérico se dibuja y solo cuenta si se pide. Formas: 100 %, TKL y otros porcentajes; cuáles (65, 75, 96…) se concreta en U13-C |
| Q141 | 2026-12-28 | «Sí, moverlo» | Permiso para llevar a una parte común el código aceptado de la consola que filtra, ordena, compara, importa y exporta estadística y el que escribe archivos con seguridad, sin cambiar nada de lo que escribe `zka` |
| Q142 | 2026-12-28 | «Sí, Maltron» | «malt» es Maltron. Pone la E en un pulgar: en ISO y ANSI solo cabe una adaptación, que se decide en U13-C |
| Q143 | 2026-12-29 | «Si los acepto.» | U13-B aceptada tras probar los dos paquetes, con los límites de `U13B.md`; desde aquí Q42 protege su código. Autoriza la fusión a `main` |
| Probado en U13-B | 2026-12-29 | «Cuando se selecciona opciones no se ve el panel» y «el espacio y la tecla entre no están representadas de manera clara […] colocar el ícono asociado a esta acción y poner en paréntesis que significa para evitar ambigüedades» | Corregido antes de fusionar: el panel se ve entero y, en la tabla de la ventana, espacio, Enter y tabulador llevan icono y nombre. Lo que se copia, se exporta y escribe la consola no cambia |
| Distribuciones | 2026-12-29 | «No se ha cargado los otros layouts de los teclados ya mencionados.» | Son U13-C (Q138 a Q142), que empieza ahora |
| Licencia | 2026-12-29 | «Ahora defino la licencia GLP, la versión más actual.» | Elige la GPL, versión 3. La GPL permite que otros vendan ZKA, que era lo que no quería en Q111: se confirma en Q144 antes de poner el texto |
| Q144 | 2026-12-29 | «No comercial» | No se usa la GPL. Licencia PolyForm Noncommercial 1.0.0, la que se le propuso: usar, cambiar y compartir sin fines comerciales, conservando la autoría. Cierra TP-013 en la licencia. Sigue sin autorizar la publicación. Ninguna dependencia GPL |
| Q145 | 2026-12-29 | «Respecto a Dvorak usar estas referencias para las versiones en español/latinoamericana: https://es.wikipedia.org/wiki/Teclado_Dvorak / Respecto a Colemak, usar estas versiones para las versiones en otros idiomas: https://colemak.com/Multilingual / Respecto al resto de teclados puedes usar esta pagina de referencia https://www.keyboard-design.com/internet-letter-layout-db.html, incluso tiene distribuciones para ergodox y planas.» | Dvorak de España y latinoamericano, los de esa página. La de Colemak no tiene versiones por idioma: es una sola, multilingüe, con las letras de otros idiomas en AltGr. Se usa como el Colemak original, y se añaden la española y la latinoamericana con la ñ en su tecla, como las demás. Norman, Minimak, QWPR y Maltron, de esa base |
| Q146 | 2026-12-29 | «usa las 3» | Minimak de 4, 8 y 12 teclas |
| Q147 | 2026-12-29 | «Sí» | Maltron solo en ErgoDox, Corne, Sofle y Ferris |
| Q148 | 2026-12-29 | «Sí» | ANSI e ISO en 60, 65, 75, TKL y 100 %. ABNT2 solo en 60, TKL y 100 %: en 65 y 75 % no hay un formato de referencia, porque su tecla `/` no cabe junto a las flechas |
| Q149 | 2026-12-29 | «Claro, puede agruparlo en pestañas para seleccionar fácilmente, también puede agregar una opción de búsqueda para facilitar la búsqueda.» | «Nuevo teclado» con forma, tamaño y distribución, agrupados en pestañas y con búsqueda |
| Q150 | 2026-12-29 | «Acepto los limites de U13-C.» | U13-C aceptada con los límites de `U13C.md`; desde aquí Q42 protege su código. Fusionada a `main` |
| Probado en U13-C | 2026-12-29 | «Cuando se selecciona el cuadro de "comparten los dos pulgares" ya no se puede deseleccionar» | Fallo: se corrige en la rama `u13d` |
| Pedido tras U13-C | 2026-12-29 | «verificar el término en español e ingles» del tercer dedo; «Hacer más intuitiva la manera de escoger otros teclados»; «Los colores usados para el mapa de calor no parecen disminuir en sentido de la luminancia»; la opción «es su reposo» «también se debe expresar en la interfase visual, dar opciones de manera antes de integrarlo» | Se le presentan opciones y decide (Q151 a Q159). Además pregunta por las cursivas de Shift, por el mapa de calor total o por capa y por la tipografía |
| Q151 | 2026-12-29 | «sÍ» | El tercer dedo se llama «medio» en la ventana y en la consola; en inglés sigue *middle* |
| Q152 | 2026-12-29 | «C» | Botón «Nuevo teclado» en la barra y, además, el nombre del teclado es un botón para cambiarlo |
| Q153 | 2026-12-29 | «A, evaluar de usar el azul como más, y no un tono celeste tendiendo a blanco.» | Sigue el azul. En el tema oscuro, lo más cargado debe ser azul y no celeste: se le enseñan opciones (Q161) |
| Q154 | 2026-12-29 | «más claro» | En el tema oscuro, más carga sigue siendo más claro |
| Q155 | 2026-12-29 | «Sí, verifiqué de nuevo y los porcentajes no varían» | Mapa total por defecto y opción «solo lo que se ve» (capa y nivel), con porcentajes sobre todas las pulsaciones. Aclara que los porcentajes no variaban al cambiar de capa |
| Q156 | 2026-12-29 | «A, tambien evaluar un opción de aumentar ligeramente la luminacia de esas teclas (en la ventana por dedos, solo dejar el símbolo en el mapa de calor)» | Raya bajo la letra en las dos vistas. Aclarar además la tecla, solo en la vista por dedos, se le enseña con opciones (Q162) |
| Q157 | 2026-12-29 | «A, explicar la diferencia en el panel» | Se mantiene la cursiva y el panel de la tecla explica qué significa |
| Q158 | 2026-12-29 | «A y E» | Segoe UI y Noto Sans. Cómo conviven se pregunta en Q163 |
| Q159 | 2026-12-29 | «Si» | Autoriza U13-D antes de U14, con permiso para tocar el código aceptado que haga falta, sin cambiar ninguna cifra |
| Q160 | 2026-12-29 | «Si» | Un pull request por unidad, que se fusiona a `main` solo cuando el propietario la acepta. Nada se sube directo a `main` |
| Q161 | 2026-12-29 | «B» | «Azul vivo» en el tema oscuro: lo más cargado es azul. El tema claro y la imagen exportada no cambian de azul |
| Q162 | 2026-12-29 | «D» | En la vista por dedos, las teclas que no son de reposo van un poco más oscuras; en el mapa de calor, solo la raya |
| Q163 | 2026-12-29 | «Si, en caso que falten signos, usar NOTO, pero prefiero que NOTO sea la letra por defecto.» | Selector de letra con Noto Sans por defecto, incluida en el programa, y Segoe UI. Lo que falte en Segoe UI sale en Noto Sans |
| Q164 | 2026-12-29 | «Si» | El nombre del teclado abre la elección con lo actual marcado; lo elegido sustituye al teclado abierto, con aviso si hay cambios sin guardar |
| Probado en U13-D | 2026-12-29 | «Cuando se carga los textos, existe un glitch cuando los valores de MB son exactos»; «No hay traduccion para community.*** ¿aun falta ajustar?»; «Cuando se cambian las opciones de los pulgares con ALT, barra espacioadora y ALTGR, hay errores que incluso hace casi imposible que ambos dedos tenga en base la barra espaciodora» | Corregido en la rama `u13d` antes de aceptar: barra de importación quieta, nombres traducidos en ventana y consola, y una casilla de reposo por pulgar. Q165 sigue sin respuesta |
| Q165 | 2026-12-30 | «Si lo acepto, tanto Segoe UI con Noto Sans se observa correctamente. Los dedos funcionan correctamente, no salta la barra de carga» | U13-D aceptada con los límites de `U13D.md`; desde aquí Q42 protege su código. Se fusiona el pull request nº 1 a `main` |
| Q166 | 2026-12-30 | «Si» | Autoriza U14 en dos entregas: U14-A, distancias, LSB y tijeras; U14-B, esfuerzo |
| Q167 | 2026-12-30 | «Si» | La tecla repetida suma 0 de recorrido |
| Q168 | 2026-12-30 | «Siempre forzar que tenga un dedo en reposo, no se debe calcular y dar advertencia.» | Sin el reposo de un dedo que se usa, no se calculan distancias, LSB ni tijeras, y se avisa. Cómo se fuerza en el editor se pregunta en Q173 |
| Q169 | 2026-12-30 | «Si» | Distancia desde el centro de la tecla, como la norma; se muestra el total y sin pulgares |
| Q170 | 2026-12-30 | «Si» | LSB: dedos contiguos de una mano, sin pulgares, separados al menos 1 u más que en reposo |
| Q171 | 2026-12-30 | «Si» | Tijeras: dedos contiguos, una fila y dos o más por separado, y aparte las que dejan abajo el medio o el anular |
| Q172 | 2026-12-30 | «Si» | Lista corta: recorrido por carácter, LSB y tijeras de dos filas. En «Métricas completas», desglose por dedo y pares que más pesan |
| Referencias | 2026-12-30 | «Te mando otra referencia de pagina que puedes tener en cuenta»: ieants.cc/kla/klatest y klanext.keyboard-design.com | Miradas para U14: ver `PLAN-V2.md` |
| Q173 | 2026-12-30 | «Si» | El reposo de un dedo solo se mueve, no se quita. Si falta el de un dedo que se usa, aviso y sin distancias, LSB, tijeras ni filas; las demás métricas siguen. Cambia lo aceptado en U13-D |
| Q174 | 2026-12-30 | «Si» | El umbral de LSB se cambia en «Opciones» y en la consola. La severidad por par de dedos, en U14-B |
| Q175 | 2026-12-30 | «Si» | Uso por fila en «Métricas completas», medido desde el reposo de cada dedo, con los pulgares aparte |
| Referencias | 2026-12-30 | «Este es el codigo de otra pagina, verifica si es útil»: github.com/stevep99/keyboard-layout-analyzer | Útil como idea para U14-B; sin licencia, no se copia código: ver `PLAN-V2.md` |
| Barra espaciadora | 2026-12-30 | «en teclados ISO o ANSI, donde la barra es larga, cualquiera de los dos pulgares puede pulsar la tecla, creando una sobrecarga articial sobre una mano. Como se puede arreglar este conteo. El resto del programa funciona correctamente.» | Se le explica y decide en Q177 a Q179 |
| Q176 | 2026-12-30 | «Sí» | U14-A aceptada con los límites de `U14A.md`; desde aquí Q42 protege su código. Se fusiona el pull request nº 2 a `main` |
| Q177 | 2026-12-30 | «Sí» | La barra compartida puede repartirse mitad y mitad entre los dos pulgares, además de ir al asignado. Afecta a carga, alternancia, rolls, SFB y recorrido, solo en teclas compartidas |
| Q178 | 2026-12-30 | «Sí» | Mitad y mitad, de fábrica en las barras compartidas. Cambian cifras ya vistas en ISO, ANSI y JIS |
| Q179 | 2026-12-30 | «Si» | Entrega corta con su propio pull request, antes de U14-B (U14-A2), con permiso para tocar el cálculo aceptado de U11 |
| Pedido con Q176 | 2026-12-30 | «Sobre las opciones de dedo para la barra espaciador, ¿es factible agregar ambos pulgares?, ¿cambiaría el cálculo?» y «Como se van a agregar más opciones […] dime opciones de como mejorarla» | Se le responde y decide en Q180 y Q181 |
| Q180 | 2026-12-30 | «Sí» | «Los dos pulgares (mitad y mitad)» es un valor de la lista «Dedo» de la tecla, y de la consola. Sustituye a la opción de Q177 y a la casilla «La comparten los pulgares». Los teclados guardados con la barra compartida pasan a los dos pulgares |
| Q181 | 2026-12-30 | «Opción C, ventana propia, pensando en opciones futuras imprevistas, además es adecuado explicar que hacer cada opción a modificar.» | Las opciones del análisis van en su propia ventana, con categorías a un lado y cada opción explicada |
| Pedido con Q181 | 2026-12-30 | «Además, hay partes de la ventana a optimizar?» | Se le proponen tres mejoras y decide en Q182 a Q184 |
| Q182 | 2026-12-30 | «Sí» | «Opciones» y «Ver todas» van en la línea del título «Métricas»; el panel, sin desplazarse a 1280×720 |
| Q183 | 2026-12-30 | «Sí» | «Ver todas» con índice a la izquierda y las métricas primero. La consola y el informe no cambian de orden |
| Q184 | 2026-12-30 | «Sí» | Sin cambio, un guion tenue; lo que cambia, en negrita. Sin verde ni rojo. «No disponible» sigue con palabras |
| Q185 | 2026-12-30 | «Acepto U14-A2» | U14-A2 aceptada con los límites de `U14A2.md`; desde aquí Q42 protege su código. Se fusiona el pull request nº 3 a `main`. Sigue U14-B, por sus preguntas |
| Q186 | 2026-12-30 | «SI» | «Esfuerzo» por carácter, con sus dos partes (teclas y parejas) y el nombre del perfil. Ni nota de 0 a 100 ni «mejor» |
| Q187 | 2026-12-30 | «Si» | Dos perfiles de fábrica, «Equilibrado» (por defecto) y «Solo distancia», y los que cree el usuario copiándolos |
| Q188 | 2026-12-30 | «¿Puedes proponer otros valores para los dedos, así como se calcula la fórmula?, además haz que estos valores para cada dedo sea editable.» | Los valores de cada dedo se editan. Qué valores y fórmula lleva «Equilibrado» se pregunta otra vez con alternativas |
| Q189 | 2026-12-30 | «Si» | Castigo a las parejas con la tabla de Colemak-DH, y 1,0 por LSB. Repetir la tecla no se castiga. Sustituye a la severidad de 0 a 3 de la norma |
| Q190 | 2026-12-30 | «Si» | Carga objetivo por dedo aparte, como desviación, sin sumarla al esfuerzo y sin objetivo de fábrica |
| Q191 | 2026-12-30 | «Sí» | Fila «Esfuerzo» en la lista corta, tercera vista del teclado y ventana «Perfil de esfuerzo»; la consola, lo mismo |
| Q192 | 2026-12-30 | «Si» | Cuatro perfiles de fábrica: «Equilibrado» (índice 1,0, medio 1,1, anular 1,3, meñique 1,6), «Suave» (1, 1, 1,1, 1,2), «Fuerza» (1, 1, 1,4, 2,8) y «Solo distancia». Pulgar, 1,0 en todos |
| Q193 | 2026-12-30 | «Dar la opción a editar la fórmula, que estén las 3 opciones, con la 2 por defecto.» | Cada perfil elige su fórmula entre suma, línea recta (por defecto) y logarítmica |
| Q194 | 2026-12-30 | «Sí» | Se editan los diez dedos por separado, subir, bajar y moverse a los lados (de fábrica 1, 1 y 2), la tabla de parejas y el LSB. Los perfiles de fábrica se copian, no se modifican |
| Q195 | 2026-12-30 | «Sí.» | Un archivo por perfil en `datos\perfiles`, los mismos para la ventana y la consola. El proyecto `.zka` no cambia |
| Q196 | 2026-12-30 | «Si» | Distribuciones propias en `datos\distribuciones`, un JSON por archivo, con el botón «Guardar como distribución». Las de fábrica siguen dentro del programa |
| Q197 | 2026-12-30 | «si» | En una entrega corta aparte, justo después de U14-B, con su propio pull request |
