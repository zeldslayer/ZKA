# Prototipo Q51: métricas de teclado desde los conteos

Fecha: 2026-12-27. Código desechable en la rama `prototipo/q51-teclado`.

**Pregunta:** ¿bastan los conteos n1, n2 y n3 de V1 para las métricas básicas de V2?

**Respuesta: sí**, para uso por tecla y dedo, SFB, SKB, alternancia, SFS d1, rolls de dos teclas, redirects, KPG y cobertura, con rutas fijas de V2.

**Evidencia.** Las métricas calculadas solo con conteos se compararon con un recorrido del texto tecla a tecla, escrito aparte y por otro modelo. Cero diferencias en un corpus real de 375.026 grafemas (dos variantes, dos pulgares) y en 40 textos aleatorios con tildes, mayúsculas, teclas muertas, AltGr y signos inaccesibles. Ambos comparten el mismo encargo: un error de interpretación de la norma no se detectaría así.

**No demostrado:** SFS a mayor distancia, LSB, scissors, distancias y esfuerzo; Shift mantenido y capas (V4).

**Lo que V2 debe decidir** (la norma no lo dice):

1. Distribuciones de referencia en español y el dedo de cada tecla. El propietario usa QWERTY de España (Q61) y el prototipo se pasó a ella: los resultados apenas cambian. La digitación tradicional sigue siendo un supuesto.
2. Si un salto de línea pulsa Enter o interrumpe. El prototipo interrumpe.
3. Avisar cuando un corpus esté ordenado o repita inicios de línea.
