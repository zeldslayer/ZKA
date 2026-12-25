# Revisión de integración v1.1

D-094–D-103: aprobados explícitamente por el usuario, con ajustes de la revisión. No quedan enmiendas sin aprobar. La aprobación global de la especificación, antes de implementar, permanece como paso separado.

## Archivos modificados o añadidos

- ACCEPTANCE.md
- ACUERDOS.md
- ARCHITECTURE.md
- GLOSSARY.md
- METRICS.md
- PENDIENTES.md
- README.md
- ROADMAP.md
- SPEC.md
- docs/adr/0008-evaluacion-estadistica-y-secuencial.md
- docs/adr/0018-retencion-opcional-de-texto.md
- docs/adr/0019-motor-rust-e-interfaz-tauri.md
- docs/adr/0022-distribucion-portable-windows10.md
- docs/concordancia.md
- REVISION-v1.1.md (nuevo)

## Comprobaciones documentales

- 103 entradas D consecutivas y únicas; diez nuevas con estado Aprobado.
- Comparación de líneas de D-001–D-093 con v1.0: solo D-020, D-022 y D-043 difieren en texto principal, restaurados literalmente desde ZIP de ronda 3/6; el resto conserva literal, con anotaciones añadidas. Excepción de reparación histórica D-103, no cambio de requisitos vigentes.
- Todos los identificadores T explícitos del documento de enmiendas presentes en ACCEPTANCE; casos ajustados a las correcciones aprobadas. Se añadieron pruebas de casos límite y referencias F/D.
- D-097: include aprobado; validar concordancia con exclude, no queda como propuesta de cambiar default. D-099: equivalencias comunitarias pendientes de verificar. D-100: libdof pendiente de evaluación, no dependencia. D-103: originales recuperados; no se necesita confirmación por historial perdido.
- Decisiones de detalle introducidas como propuestas técnicas: serialización inequívoca del hash versionado (esquema exacto pendiente), no estimar intervalo si hay réplicas indefinidas hasta fijar regla, reparto de crédito de empates, tolerancia absoluta por determinar. Exactitud de skipgrams superiores exige también conocer límites intermedios; no basta ruta unitaria si hay filtrado desconocido. No son nuevos acuerdos numerados.
- Ningún benchmark, fixture externo, prototipo o prueba de aplicación ejecutado. No se ha creado código. ADR 0025 reservado, no elegido.
