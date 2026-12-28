# Plan de V2 — evaluador y editor de teclados

Orden aprobado en Q82. Cada unidad necesita su propia autorización; hoy solo la tiene **U10** (Q83). El reparto en unidades es de este proyecto: la norma solo da el contenido (`norma/ROADMAP.md`, F07–F11 de `norma/SPEC.md`, «V2» de `norma/ACCEPTANCE.md`).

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

**Por decidir, con el propietario, antes de escribir el encargo:**

1. **Q85, «otros formatos»:** si son archivos de otros programas, otras formas de teclado, o ambos; y cuáles.
2. Si los teclados se guardan en el proyecto `.zka` (formato de almacén 4, con migración) o en archivos aparte.
3. El formato propio de ZKA para un teclado con su digitación: KLE no guarda dedos ni reposo.
4. Nombres de las órdenes nuevas de `zka`.

**Por averiguar:** licencia y especificación de cada formato, y medidas de Corne y Sofle desde sus archivos originales, no de memoria.

## Decisiones que esperan a su unidad

| Unidad | Decisión |
|---|---|
| U11 | Si un salto de línea pulsa Enter. METRICS §3.2 incluye LF en `Text`; el prototipo de Q51 interrumpía |
| U11 | Modificador cuando valen las dos manos (TP-018) |
| U11 | Aviso si un corpus está ordenado o repite inicios de línea (hallazgo de Q51) |
| U14 | Definición exacta de LSB y scissors, y tecla repetida (TP-023); escalas y pesos (TP-017) |
| U15 | Réplicas, cuantiles y umbral de «exploratorio» (TP-005, TP-009, TP-021); márgenes prácticos (TP-011) |

## Lo que ya se sabe

- Los conteos n1, n2 y n3 de V1 bastan para las métricas de U11 con rutas fijas: cero diferencias frente al recorrido del texto (`PROTOTIPO-Q51.md`). El código está en la rama `prototipo/q51-teclado` y es desechable: se consulta, no se copia.
- Con estadística importada solo se puede calcular lo que permitan sus tablas; el resto es «no disponible».
