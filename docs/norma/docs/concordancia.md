# Registro de concordancia externa (D-099/D-100)

Estado: protocolo aprobado; sin ejecución ni fixtures. Oxeylyzer es referencia inicial, no autoridad normativa. Jerarquía: especificación matemática → casos manuales → evaluador completo → concordancia externa. Seleccionar corpus público fijo con licencia, hash, QWERTY ANSI, mapa de digitación, perfil de procesamiento, ámbitos, thumb_policy, versión/commit, parámetros y unidades/denominadores equivalentes. Guardar salidas crudas y fixtures offline, sin dependencia de ejecución. Verificar definiciones community.* contra código y anotar diferencias antes de establecer equivalencias. No exigir coincidencia cuando las definiciones divergen.

Conteos enteros exactos; métricas con tolerancia combinada |a−b|≤atol+rtol·max(|a|,|b|), rtol y atol según TP-007, unidad y precisión de fixture. Registrar precisión de salida; no fingir concordancia de más decimales que los disponibles.

| Métrica / fixture | Versión y commit | Perfil / ámbito / denominador | Resultado propio y externo | Resolución o diferencia de definición |
|---|---|---|---|---|
| Sin fixture (V1/V2, TP-022) | No registrado | No registrado | No ejecutado | No evaluado |
