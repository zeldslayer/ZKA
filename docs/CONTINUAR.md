# Continuar ZKA en otra conversación

Estado al 2026-12-28. **V1 aceptada (Q81). U10 aceptada (Q90) y en `main`. U11 aceptada (Q103) y en `main`. U12 autorizada (Q104), con Q105 a Q111 respondidas y los dos prototipos hechos en la rama `prototipo/u12`; elegido Tauri (Q113); falta aprobar el ADR 0025 (Q115).** No hay código a medias ni agentes en marcha.

## Arranque

1. Conecta el repositorio privado `zeldslayer/ZKA` con acceso de escritura, clónalo en `/home/claude/zka` y lee `CLAUDE.md`, `docs/APROBACIONES.md`, `docs/PLAN-V2.md` y `docs/OBJETIVOS.md`.
2. Si `cargo -V` da 1.100.1 y falla `static.rust-lang.org`, `export RUSTUP_TOOLCHAIN=stable`. Comprueba con la orden de `CLAUDE.md`: 561 pruebas.
3. Recupera los oráculos y las decisiones Q1–Q48 de la rama `traspaso`:
   `git fetch origin +refs/heads/traspaso:refs/remotes/origin/traspaso && git worktree add --detach /home/claude/traspaso origin/traspaso && cp -r /home/claude/traspaso/oraculo /home/claude/oraculo`
4. Lee `ENCARGO-U12.md` y `U12.md`. Preguntadas y sin respuesta: Q115 (aprobar `adr/0025-ventana-tauri-react.md`, confirmar Windows 10, cerrar U12 y fusionar sus documentos) y Q116 (autorizar U13). La rama `prototipo/u12` no se fusiona. Los documentos de U12 van en la rama `u12`.

La siguiente pregunta libre es la **Q117**.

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
- Sin publicar, sin hacer público el repositorio, sin telemetría. Licencia sin decidir (Q105, Q110, Q111): sin dependencias GPL mientras tanto.
- T-101.1 quedó por excepción (Q79): hay que hacerla antes de dar ZKA a otras personas.

## Entorno

- `git push` funciona con el repositorio conectado; borrar ramas remotas, no. Las ramas `u6`, `u7`, `v1` y `comprobacion/guia` ya están fusionadas o son temporales y las puede borrar el propietario.
- El `.exe` se genera con `gh api -X POST repos/zeldslayer/ZKA/actions/workflows/ejecutable.yml/dispatches -f ref=main`, tarda unos 4 minutos y caduca a los 90 días. Desde aquí no se puede descargar el artefacto.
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
