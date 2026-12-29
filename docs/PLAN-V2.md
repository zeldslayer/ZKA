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

**Licencia:** el propietario elige la GPL 3 (2026-12-29); se confirma en Q144, porque permite vender. Hasta entonces, todos los derechos reservados. Al ponerla: `LICENSE`, permiso adicional de su sección 7 para repartir ZKA con WebView2, avisos en el paquete y en el código.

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

**U13-C, variantes de ISO y ANSI, autorizada entre U13-B y U14 (Q138).** Sin encargo. Decidido: Q139, Q140 y Q142.

- Idiomas: latinoamericano, inglés del Reino Unido e internacional, francés (AZERTY), alemán (QWERTZ), italiano, portugués de Portugal y de Brasil.
- Distribuciones: Dvorak, Colemak, Norman, Minimak, QWPR y Maltron. Maltron pone la E en un pulgar: decidir cómo se adapta. Minimak tiene varios grados: decidir cuáles.
- Formas: 100 %, TKL, 75 % y otros porcentajes por concretar. El teclado numérico se dibuja y solo cuenta si se pide.

**Averiguado el 2026-12-29:**

- CLDR 43.1 trae en XML los teclados de Windows de todos los idiomas pedidos y Dvorak. xkeyboard-config trae además Colemak, Norman y las versiones españolas de Dvorak y Colemak. Las dos licencias son permisivas y piden conservar su aviso. Con las dos se contrasta cada teclado.
- En las versiones españolas de Dvorak y Colemak, la ñ ocupa el sitio del `;` inglés.
- Minimak tiene versiones de 4, 8 y 12 teclas; su autor recomienda la de 8. QWPR mueve 11 teclas. Falta leer en su origen la posición de cada una.
- Maltron: `QPYCB VMUZL / ANISF DTHOR / ,.JG; /WK-X`, con la E en un pulgar (deskthority). Falta una segunda fuente.
- Brasil (ABNT2) tiene una tecla más que ISO: es otra forma.

**Preguntado, con lo recomendado:**

- **Q145.** Dvorak, Colemak, Norman, Minimak y QWPR, cada una en inglés y en español, con la ñ en el sitio del `;`.
- **Q146.** Minimak en sus tres versiones.
- **Q147.** Maltron solo en teclados con varias teclas de pulgar (ErgoDox, Corne, Sofle, Ferris).
- **Q148.** ANSI, ISO y ABNT2 en 60 % (lo de ahora), 65 %, 75 %, TKL y 100 %.
- **Q149.** «Nuevo teclado» con forma, tamaño y distribución por separado, en la ventana y en la consola.

**Pedido para más adelante:** elegir el esquema de colores desde la ventana.

**A tener en cuenta:** con 1,9 millones de tríos distintos, un análisis tarda 1,5 s (`U11.md`). Las métricas se calculan aparte y no frenan el arrastre.

## Decisiones que esperan a su unidad

| Unidad | Decisión |
|---|---|
| U14 | Definición exacta de LSB y scissors, y tecla repetida (TP-023); escalas y pesos (TP-017) |
| U15 | Réplicas, cuantiles y umbral de «exploratorio» (TP-005, TP-009, TP-021); márgenes prácticos (TP-011) |

## Lo que ya se sabe

- Los conteos n1, n2 y n3 de V1 bastan para las métricas de U11 con rutas fijas: cero diferencias frente al recorrido del texto (`PROTOTIPO-Q51.md`). El código está en la rama `prototipo/q51-teclado` y es desechable: se consulta, no se copia.
- Con estadística importada solo se puede calcular lo que permitan sus tablas; el resto es «no disponible».
