# Revisión independiente de U1 y U2

Fecha: 2026-12-27. Commit revisado: `416bdf9`. Dos revisores (Opus) sin acceso a la conversación: uno frente a la norma, otro frente a estándares y diseño. Los hallazgos 1, 2 y 7 se reprodujeron después aparte.

**Veredicto:** ningún error en conteos, segmentación, normalización ni reglas. Un segmentador y un contador propios del revisor, en Python, dieron cero discrepancias en 120.400 casos. Otras 40.000 entradas no mostraron errores dependientes del tamaño de lectura.

U1 y U2 están aceptadas: nada se corrige sin permiso (Q42).

| # | Hallazgo | Clase | Propuesta |
|---|---|---|---|
| 1 | `extract` rechaza bien un texto demasiado largo, pero a veces culpa a un límite de grafema que nadie pidió | Fallo leve (ambos revisores) | Devolver `TooLarge` |
| 2 | La CLI experimental cuenta una marca U+FEFF inicial en lugar de retirarla (Q55.1) | Fallo leve | Usar `import::manual` |
| 3 | Cancelar una lectura con `Interrupted` no cancela: se reintenta | Riesgo | Documentar la excepción |
| 4 | Los límites exactos de memoria no tienen prueba; tres alteraciones del código pasan inadvertidas | Prueba débil | Añadir casos en el límite |
| 5 | `U2.md` afirmaba «5.000 secuencias por codificación»: la prueba solo cubre UTF-8 y UTF-16 BE | Evidencia exagerada | Ampliar la prueba |
| 6 | `AnalysisError` no se puede mostrar como los demás errores; las pruebas de Actions no tienen tiempo máximo; dos contadores de avisos no comprueban desbordamiento; comentarios imprecisos | Mejora | Corregir |
| 7 | El aviso de invisibles omite U+2800 y U+13430 | Mejora | Añadirlos |
| 8 | D-085 pide registrar transformaciones: no se registra si hubo cambios de salto de línea o NFC | Requisito a medias | Decidir en U3, con los metadatos |
| 9 | `Counts::pattern` devuelve cero para un patrón sin normalizar (ya declarado en U1) | Diseño | Resolver en la búsqueda (U6) |
| 10 | `import.rs` reúne demasiadas responsabilidades | Diseño | Separar cuando U3 lo toque |

No comprobado por los revisores: mediciones, Windows y las verificaciones hechas fuera del repositorio.

**Actualización (Q59 y U3):** hallazgos 1 a 8 y 10 corregidos. El 9 sigue previsto para U6.
