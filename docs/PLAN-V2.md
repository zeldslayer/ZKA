# Plan de V2 — evaluador y editor de teclados

Orden aprobado en Q82. Cada unidad necesita su propia autorización; U10 está aceptada (Q90) y **U11** autorizada (Q91). El reparto en unidades es de este proyecto: la norma solo da el contenido (`norma/ROADMAP.md`, F07–F11 de `norma/SPEC.md`, «V2» de `norma/ACCEPTANCE.md`).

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

**Autorizada (Q91). Decidido: Q92 a Q100** (`APROBACIONES.md`).

**Preguntado y sin respuesta:**

- **Q101.** Funciones y capa de fábrica de Corne, Sofle, Ferris, ErgoDox y la cuadrícula. Propuesta de capa, igual en los cinco, en las filas D, C y B, columnas 01 a 10:

```text
solo          Shift
1234567890    fila de números: · en 5, ª en 8, º en 9, - en 0
@#€%&/()=+    | en @, ç en #, $ en €, ¬ en %, \ en /, Ç en =, _ en +
<[]*"'¿?¡!    > en <, { en [, } en ]
```

  Pulgar izquierdo: capa. Pulgar derecho: espacio y, al lado, Enter; en Ferris, Shift al lado del espacio y Enter en el pulgar izquierdo. Shift en las dos esquinas de la fila B donde las hay; `<` pasa a la capa. En Ferris, `´` va donde estaba `-`. Cubre todo lo que escribe el ISO de España salvo las teclas muertas de acento circunflejo y tilde, comprobado con un programa.
- **Q102.** Confirmación del conjunto de decisiones antes del encargo.

**Demostrado:** con la regla de Q99, los conteos n1, n2 y n3 determinan las pulsaciones y las parejas físicas, pero no los tríos. Comprobado en los 9.840 textos de hasta 8 letras con `a`, `A` y `B`; contraejemplo para tríos: `aAaAAa` y `aAAaAa`.

**Por averiguar:** corpus público con licencia para la concordancia (T-100.2). Oxeylyzer está disponible en GitHub (`O-X-E-Y/oxeylyzer`, 5a85ca0, 2026-11-12).

## Decisiones que esperan a su unidad

| Unidad | Decisión |
|---|---|
| U14 | Definición exacta de LSB y scissors, y tecla repetida (TP-023); escalas y pesos (TP-017) |
| U15 | Réplicas, cuantiles y umbral de «exploratorio» (TP-005, TP-009, TP-021); márgenes prácticos (TP-011) |

## Lo que ya se sabe

- Los conteos n1, n2 y n3 de V1 bastan para las métricas de U11 con rutas fijas: cero diferencias frente al recorrido del texto (`PROTOTIPO-Q51.md`). El código está en la rama `prototipo/q51-teclado` y es desechable: se consulta, no se copia.
- Con estadística importada solo se puede calcular lo que permitan sus tablas; el resto es «no disponible».
