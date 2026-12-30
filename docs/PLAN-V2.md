# Plan de V2 — evaluador y editor de teclados

Orden aprobado en Q82. Cada unidad necesita su propia autorización; U10, U11 y U12 están aceptadas (Q90, Q103, Q115); **U13** autorizada (Q116), con U13-A y U13-B aceptadas (Q131, Q143). El reparto en unidades es de este proyecto: la norma solo da el contenido (`norma/ROADMAP.md`, F07–F11 de `norma/SPEC.md`, «V2» de `norma/ACCEPTANCE.md`).

| Unidad | Contenido | Norma |
|---|---|---|
| U10 | Geometría, asignación de letras, digitación, KLE de entrada y salida, SVG | F07, F08, parte directa de F09, D-107 (`shared_thumb`) |
| U11 | Rutas con Shift, AltGr y teclas muertas; carga, SFB, SKB, SFS, alternancia, rolls, redirects, cobertura, ámbitos y política de pulgares; informe con mapa de calor | F09, F10, METRICS §3, T-094, T-097, T-098, T-099, T-100.2, T-107.3 y T-107.4, T-108.4 |
| U12 | Dos prototipos de ventana que prueba el propietario, y ADR 0025 | D-101, TP-008, TP-015, T-101.2 |
| U13 | Editor visual: arrastrar, intercambiar, exportar KLE, SVG y PNG; explorador de estadística | F09, F04, D-056, T-101.3 |
| U14 | Alcance, distancias, LSB, scissors, esfuerzo | METRICS §4, TP-017, TP-023 |
| U15 | Comparar teclados con intervalos; evaluar con estadística importada (Q52); aceptación de V2 | F11, METRICS §7, T-096, T-104.6 y T-104.7, T-107 |

## U10

**Autorizado:** presets ANSI, ISO, JIS, Corne y Sofle; geometrías personalizadas importadas de KLE; coordenadas 2D continuas en `u`, dimensiones, rotación y referencia local por mano; barra espaciadora marcada `shared_thumb` en ANSI, ISO y JIS; diez identidades de dedo, posiciones de reposo y dedo fijo por tecla; asignación directa de letras; exportación KLE y SVG; uso desde la consola.

**Referencia (Q84):** ISO, distribución de España, digitación tradicional, espacio con el pulgar derecho.

**Decidido (Q85 a Q89):** se añaden cuadrícula 4x12, Ferris y ErgoDox; un archivo JSON propio por teclado, fuera del proyecto `.zka`; grupo de órdenes `zka keyboard`. Encargo: `ENCARGO-U10.md`.

**Medidas:** Corne, Sofle, Ferris y ErgoDox salen de sus placas originales con `scripts/geometrias.py`. Las copias de otros programas no coinciden con ellas: QMK no guarda el giro, ZMK baja la columna del meñique de Sofle 0,37 u (en la placa son 0,60) y KLE gira 30° el grupo del pulgar de ErgoDox (en la placa son 25°).

## U11

**Autorizada (Q91). Decidido: Q92 a Q102** (`APROBACIONES.md`). Encargos: `ENCARGO-U11.md` y `ENCARGO-U11B.md`. Aceptada (Q103). Evidencia y límites en `U11.md`.

**Para el optimizador (V3), pedido en Q101:** mover también lo que hay dentro de las capas, según el texto. La norma lo tenía en V4 (F16).

## U12

**Aceptada (Q115). Decidido: Q106 a Q114** (`APROBACIONES.md`). El propietario prefiere Tauri (Q105), pero se hacen los dos prototipos, Tauri + React y egui; primero, Tauri en Windows 10. Encargo: `ENCARGO-U12.md`. Código en la rama `prototipo/u12`. Elegido Tauri + React (Q113): `U12.md` y `adr/0025-ventana-tauri-react.md`.

**Licencia (Q144):** PolyForm Noncommercial 1.0.0, en `LICENSE.md`. Permite usar, cambiar y compartir sin fines comerciales; no es software libre. Es incompatible con dependencias GPL: ninguna. Publicar sigue sin autorizar.

**Averiguado el 2026-12-28:**

- Versiones: eframe 0.38.1, iced 0.14.0, slint 1.19.1 y tauri 2.13.1. Tauri y egui son MIT o Apache-2.0; iced, MIT; Slint, GPL, gratuita con atribución propia o de pago.
- WebView2 de versión fija: más de 250 MB, según Microsoft. En Windows 10, desde la versión 120 y sin empaquetar como MSIX, hay que dar permisos a su carpeta con `icacls`: el prototipo debe hacerlo solo y sin administrador. No funciona desde una carpeta de red. Fuente: learn.microsoft.com, «Distribute your app and the WebView2 Runtime».
- WebView2 no es software libre. Se puede incluir en el ZIP con obligaciones, y añade 946 MB (436 MB comprimidos): detalle en `ENCARGO-U12.md`.
- Licencias, con `cargo tree` para Windows: ninguna dependencia exige GPL, ni hoy ni con Tauri o egui. Tauri trae cinco bibliotecas MPL-2.0 (`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`), compatibles con un programa cerrado si se dice dónde está su código. `self_cell`, de egui, da a elegir Apache-2.0 o GPL-2.0.
- Medidas de fábrica: no se ha encontrado licencia en el repositorio de ErgoDox, y los anchos de JIS salen de QMK (GPL). Solo se tomaron medidas, no archivos. Antes de publicar, contrastar JIS con otra fuente.
- Desde este entorno se compila para Windows en GitHub, pero no se usa la ventana: la comodidad la juzga el propietario.

## U13

**Autorizada (Q116). Decidido: Q117 a Q129** (`APROBACIONES.md`). Dos entregas: U13-A, editor con métricas (`U13A.md`), aceptada (Q131); U13-B, estadística e importar textos.

**U13-B. Decidido: Q130, Q132 a Q137 y Q141.** Encargos: `ENCARGO-U13B.md` y `ENCARGO-U13B2.md`. Aceptada (Q143): `U13B.md`.

**U13-C, variantes de ISO y ANSI, autorizada entre U13-B y U14 (Q138).**

- Idiomas: latinoamericano, inglés del Reino Unido e internacional, francés (AZERTY), alemán (QWERTZ), italiano, portugués de Portugal y de Brasil.
- Distribuciones: Dvorak, Colemak, Norman, Minimak, QWPR y Maltron. Maltron pone la E en un pulgar: decidir cómo se adapta. Minimak tiene varios grados: decidir cuáles.
- Formas: 100 %, TKL, 75 % y otros porcentajes por concretar. El teclado numérico se dibuja y solo cuenta si se pide.

**Decidido: Q144 a Q149.** Encargo, con fuentes y valores esperados: `ENCARGO-U13C.md`. Aceptada (Q150) y en `main` (`U13C.md`). Lo que pidió al aceptarla fue U13-D (Q151 a Q164), aceptada en Q165 y en `main` (`U13D.md`). ABNT2 no va en 65 ni 75 %: no hay formato de referencia. Maltron: la base de Q145 pone la X en el anular derecho; deskthority, en el meñique. Se sigue la de Q145.

**Pedido para más adelante:** elegir el esquema de colores desde la ventana.

**A tener en cuenta:** con 1,9 millones de tríos distintos, un análisis tarda 1,5 s (`U11.md`). Las métricas se calculan aparte y no frenan el arrastre.

## U14

**U14-A. Decidido: Q166 a Q175.** Encargo: `ENCARGO-U14A.md`. Aceptada (Q176) y en `main` (`U14A.md`).

**U14-A2, la barra entre los dos pulgares**, con su propio pull request (Q177 a Q184). Encargo: `ENCARGO-U14A2.md`. Aceptada (Q185) y en `main` (`U14A2.md`). **U14-B, el esfuerzo. Decidido: Q186 a Q195.** Encargo: `ENCARGO-U14B.md`. Hecha y revisada (`U14B.md`); pendiente de aceptación (Q198).

**U14-C, distribuciones propias** en `datos\distribuciones`, JSON, con «Guardar como distribución» (Q196 y Q197), después de U14-B y con su propio pull request.

**Averiguado el 2026-12-30, antes de decidir:**

- Separación lateral entre dedos contiguos, medida desde el reposo. En ISO: `be` 1,75 u, `te` y `gd` 1,00, `cw` 0,75, `ex` −0,75 (se juntan). En ortolineal, Corne y Sofle: `be`, `te` y `gd`, 1,00.
- Con umbral de 1 u entran los pares conocidos en todos. Con 1,25, ninguno en ortolineal, Corne ni Sofle.
- Diferencia de filas: `be`, `cw` y `ex`, 2 u en ISO. En Corne y Sofle la columna interior del índice está 0,12 a 0,14 u más baja respecto a su reposo: contar filas exige margen.
- Otros analizadores: LSB, dedos contiguos separados 2 u o más, es decir, 1 u más que en reposo (layouts.wiki). Tijera: media, una fila; completa, dos. KeySolve solo la cuenta si el dedo de abajo es el medio o el anular.

- KLAnext 0.06 (referencia del propietario): distancia por dedo en tabla, incluidos los pulgares; repeticiones de dedo y de mano, con o sin tecla repetida; uso por fila; clasificación con una nota única. El resumen dice que la nota es 40 % distancia, 40 % mismo dedo y 20 % mano, y la pestaña de distancia, que pesa 2/7: se toma como idea, no como oráculo. Usa penalizaciones propias por dedo. ieants.cc no respondió.
- La clasificación de varias distribuciones es de U15.

**Para U14-B, visto en `stevep99/keyboard-layout-analyzer`** (rama de KLA, último cambio en 2021, **sin licencia**: se toman ideas, no código):

- Su distancia ya es un esfuerzo: separa el movimiento vertical del lateral. Vertical por dedo: índice 1,0, medio 1,1, anular 1,3, meñique 1,6; lateral, 2,0; pulgares, 1,25. Aplica la ley de Fitts y gira 10° cada mano en teclados no partidos.
- Nota: 50 % distancia, 20 % reparto por dedos y 30 % mismo dedo. Quitó la alternancia porque castiga rolls cómodos.
- No mide LSB ni tijeras. Los pesos son de su autor, sin validar.

**Averiguado para U14-B el 2026-12-30:**

- La norma no fija pesos y pide no presentarlos como validados (METRICS §6, D-028, TP-017). Pide esfuerzo por dedo, posición y transición por separado, coste por grafema, pesos editables, severidad por par de dedos y avisar de redundancias (alcance, SFB y transición). El coste de mantener una tecla (Hold) es de V4.
- `colemakmods.github.io/mod-dh` (modelo de stevep99, web): factores de dedo 1,0, 1,1, 1,3 y 1,6, y lateral ×2, que su autor llama subjetivos; no publica la constante de distancia, así que no se puede reproducir exacto. Penaliza parejas según filas (misma, una, dos): mismo dedo 2,5, 3 y 4; meñique y anular 0,5, 1 y 1,5; anular y medio 0,1, 0,2 y 0,3.
- Carpalx suma base (distancia), penalizaciones (mano, dedo, fila) y recorrido de tres teclas. También con parámetros elegidos.
- Dhakal y otros, CHI 2018 (136 millones de pulsaciones): las parejas de letras de distinta mano o dedo predicen la velocidad más que la repetición. Mide velocidad, no esfuerzo.

- Medidas de dedos: índice y medio golpean más rápido que anular y meñique (Aoki 2005; sin cifras en el resumen). Reparto de la fuerza de agarre: 32,2, 32,6, 23,5 y 11,7 % (Li 2002). Ninguna mide el esfuerzo de teclear.
- Ensayo provisional (6 distribuciones en español, ISO y Corne, 5 juegos de dedos y 3 fórmulas, con los textos de `docs/` como muestra): Colemak queda primero y QWERTY último en los 30 casos. Dvorak va del segundo al quinto puesto según lo que pese el meñique. La fórmula cambia poco; los dedos, más.

## Decisiones que esperan a su unidad

| Unidad | Decisión |
|---|---|
| U15 | Réplicas, cuantiles y umbral de «exploratorio» (TP-005, TP-009, TP-021); márgenes prácticos (TP-011) |

## Lo que ya se sabe

- Los conteos n1, n2 y n3 de V1 bastan para las métricas de U11 con rutas fijas: cero diferencias frente al recorrido del texto (`PROTOTIPO-Q51.md`). El código está en la rama `prototipo/q51-teclado` y es desechable: se consulta, no se copia.
- Con estadística importada solo se puede calcular lo que permitan sus tablas; el resto es «no disponible».
