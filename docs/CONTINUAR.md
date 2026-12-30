# Continuar ZKA en otra conversación

Estado al 2026-12-30. **V1 aceptada (Q81). U10 aceptada (Q90) y en `main`. U11 aceptada (Q103) y en `main`. U12 aceptada (Q115): ventana con Tauri + React, ADR 0025. U13 autorizada (Q116), con Q117 a Q129 respondidas. U13-A aceptada (Q131) y en `main` (`U13A.md`). U13-B aceptada (Q143) y en `main` (`U13B.md`). U13-C, variantes de ISO y ANSI, aceptada (Q150) y en `main` (`U13C.md`).** **U13-D aceptada (Q165) y en `main` (`U13D.md`).** **U14-A aceptada (Q176) y en `main` (`U14A.md`).** **U14-A2, la barra entre los dos pulgares, aceptada (Q185) y en `main` (`U14A2.md`).** U14-B, el esfuerzo, hecha y revisada; falta que el propietario la pruebe y la acepte (Q198).

## Arranque

1. Conecta el repositorio privado `zeldslayer/ZKA` con acceso de escritura, clónalo en `/home/claude/zka` y lee `CLAUDE.md`, `docs/APROBACIONES.md`, `docs/PLAN-V2.md` y `docs/OBJETIVOS.md`.
2. Si `cargo -V` da 1.100.1 y falla `static.rust-lang.org`, `export RUSTUP_TOOLCHAIN=stable`. Comprueba con la orden de `CLAUDE.md`: 749 pruebas en la rama `u14b`; en `ventana/`, además, `npm ci`, `npm run build` y `npm test` en `ui` (173) y 173 pruebas.
3. Recupera los oráculos y las decisiones Q1–Q48 de la rama `traspaso`:
   `git fetch origin +refs/heads/traspaso:refs/remotes/origin/traspaso && git worktree add --detach /home/claude/traspaso origin/traspaso && cp -r /home/claude/traspaso/oraculo /home/claude/oraculo`
4. Con U14-B aceptada (Q198), fusiona el pull request nº 4 y haz U14-C, las distribuciones propias. La rama `prototipo/u12` se consulta, no se copia ni se fusiona.

U14 autorizada en dos entregas (Q166). U14-B hecha y revisada en la rama `u14b`, pull request nº 4 (`U14B.md`). Preguntada y sin respuesta: Q198 (aceptar U14-B y fusionar el pull request). Después, U14-C, distribuciones propias (Q196 y Q197, ya aprobadas). La siguiente libre es la **Q199**. A `main` solo se llega por pull request, uno por unidad, que se fusiona cuando el propietario la acepta (Q160).

## Cómo se trabaja

- Preguntas al propietario: `❓ **Qnn - Título:** … ➡️ recomendación`, separadas por `---`, redactadas para que «sí» acepte la recomendación. La respuesta se anota literal en `APROBACIONES.md`.
- El propietario lee en el móvil: lo decisivo primero, corto, sin elogios, con [Seguro], [Probable], [Incierto] o [Suponiendo] en lo discutible.
- Por unidad: decisiones → encargo en `docs/ENCARGO-Un.md` con valores esperados → rama y worktree propios → `implementador` → oráculo escrito aparte → `revisor` → correcciones → CI en Ubuntu y Windows → `docs/Un.md` con evidencia y límites → fusión a `main` → `.exe` (Q70) → documentos del proyecto → pedir aceptación.
- Skills de mattpocock: `codebase-design` y `grilling` al diseñar, `tdd` al implementar, `code-review` al cerrar. Cargarlas con la herramienta de skills y anotarlo en `docs/Un.md`: en U10 la sesión principal no las cargó; en U11, sí. `wayfinder` solo la lanza el propietario.
- Comprobar siempre el resultado de un ayudante ejecutándolo en una copia limpia de la rama (`git archive`), no en su worktree.

## Límites que siguen vigentes

- **Código histórico cerrado.** En `wayfinder-v1-r73.zip` no se abren `.rs`, `.ps1`, `.py`, `.json`, evidencias `.txt`, `evidence-concordancia.zip` ni las notas RED/GREEN. Su documentación permitida ya está en la rama `traspaso`, así que no hace falta abrir el ZIP. El propietario no ha pedido la comparación.
- **Corpus privados** fuera del repositorio, de las pruebas y de los commits. El de 1.000.000 de líneas no sale de su equipo.
- **V1 protegida** (Q42, Q50): cambiarla exige su permiso.
- **Ayudantes:** no leen `/home/claude/traspaso` ni `/home/claude/oraculo`; así el oráculo sigue siendo independiente.
- Sin publicar, sin hacer público el repositorio, sin telemetría. Licencia PolyForm Noncommercial (Q144): sin dependencias GPL.
- T-101.1 quedó por excepción (Q79): hay que hacerla antes de dar ZKA a otras personas.

## Entorno

- `git push` funciona con el repositorio conectado; borrar ramas remotas, no. Las ramas `u6`, `u7`, `v1` y `comprobacion/guia` ya están fusionadas o son temporales y las puede borrar el propietario.
- El `.exe` se genera con `gh api -X POST repos/zeldslayer/ZKA/actions/workflows/ejecutable.yml/dispatches -f ref=main`, tarda unos 4 minutos y caduca a los 90 días. Desde aquí no se puede descargar el artefacto.
- La ventana: `ventana.yml` la prueba y la empaqueta en cada subida; el ZIP completo solo se guarda con `[paquete]` en el mensaje del commit.
- CI (`pruebas.yml`) corre en cada subida y tarda unos 10 minutos.
- No hay PowerShell en este entorno: lo de Windows se prueba en GitHub Actions. Las pruebas que borran un almacén en Windows deben cerrarlo antes.
- La versión del paquete (0.1.0) entra en los resúmenes canónicos: cambiarla cambia valores fijados en las pruebas.
- El propietario usa Excel con `;` y punto decimal (Perú). PowerShell 7: dijo que `comprobar.cmd` va con el clásico y no con el 7; no se ha reproducido.

## Dónde está cada cosa

| Qué | Dónde |
|---|---|
| Código, norma, decisiones y evidencia | Repositorio, rama `main` |
| Oráculos en Python y documentación histórica permitida (Q1–Q48) | Repositorio, rama `traspaso` |
| Prototipo de métricas (desechable) | Repositorio, rama `prototipo/q51-teclado` |
| Copia legible de los documentos | Este proyecto de Claude, carpeta `claude/` |
| Respaldo de git | `zka-historial.bundle`, entregado al propietario |
