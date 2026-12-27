# ZKA

Responde en español. El propietario decide; las propuestas no son decisiones.

## Fuentes de verdad

- `docs/norma/`: especificación v1.2. `METRICS.md` manda en fórmulas; una enmienda posterior (D mayor) manda sobre la anterior.
- `docs/APROBACIONES.md`: decisiones desde Q49, append-only. Léelo antes de cambiar código: dice qué unidad está abierta.
- `docs/U*.md`: contrato, evidencia y límites de cada unidad.

## Reglas que el código no muestra

- **Unidad aceptada, código protegido** (Q42, Q50): cambiarla exige permiso del propietario. En la unidad abierta se corrige y refactoriza con registro.
- **Oráculo independiente:** cada valor esperado sale de la norma, de un cálculo a mano o de otra implementación, y lo fija alguien distinto de quien programa.
- **Independencia:** trabaja solo con este repositorio. El código histórico sigue cerrado hasta que el propietario pida compararlo.
- **Corpus privados:** quedan fuera del repositorio, de las pruebas y de los mensajes de commit.
- Un valor desconocido o indefinido se declara como tal; cero significa cero observado.

## Reparto por modelo (Q58)

| Modelo | Ayudante | Encargo |
|---|---|---|
| Opus | sesión principal, `revisor` | Arquitectura, planificación, valores esperados, casos difíciles, revisión |
| Sonnet | `implementador` | Código, refactorización y pruebas de un encargo cerrado |
| Haiku | `explorador` | Localizar archivos y pasajes, con cita literal |

Delega bloques delimitados; lo pequeño se hace en la sesión principal. Quien delega comprueba el resultado ejecutándolo.

## Comprobación

`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`. Sin acceso a `static.rust-lang.org`, usa `RUSTUP_TOOLCHAIN=stable` si `cargo -V` da 1.100.1.
