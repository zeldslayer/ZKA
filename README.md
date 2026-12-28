# Zeldslayer Keyboard Analyzer (ZKA)

Análisis reproducible de corpus y distribuciones de teclado. Privado; sin licencia de publicación decidida (TP-013).

**Estado:** U1 (núcleo de referencia), U2 (lectura de archivos), U3 (identidad y perfil), U4 (particiones, líneas y almacén), U5 (mezcla de corpus), U6 (programa de consola, `zka`) y U7 (intercambio y estadística externa) aceptadas; U8 y U9 (rendimiento, paquete y aceptación de V1) en curso. Ver `docs/U1.md` a `docs/U7.md`.

Para usar `zka`, la [guía de uso](docs/USO.md). Su contrato, evidencia y límites, en [U6](docs/U6.md).

## Probar

```
cargo test
cargo run --release --bin zka -- --help
cargo run --bin zka-experimental -- "banana" n1 n2 n3 s1
cargo run --release --example medir -- ARCHIVO
```

Requiere Rust 1.100.1; `rustup` lo selecciona solo.

## Dónde está cada cosa

| Ruta | Contenido |
|---|---|
| `src/corpus.rs` | Normalización, grafemas y reglas Preserve/Remove/Boundary |
| `src/statistics.rs` | Conteos exactos, disponibilidad y razones |
| `src/bin/zka/` | `zka`, el programa de consola |
| [`docs/USO.md`](docs/USO.md) | Guía de uso de `zka` |
| [`docs/U6.md`](docs/U6.md) | Estado de U6 |
| [`docs/U7.md`](docs/U7.md) | Estado de U7 y formato de intercambio |
| `src/bin/zka-experimental.rs` | CLI experimental, no es la CLI de V1 |
| `examples/medir.rs` | Medición de tiempo y memoria |
| [`docs/U8-U9.md`](docs/U8-U9.md) | Rendimiento y paquete |
| [`docs/ACEPTACION-V1.md`](docs/ACEPTACION-V1.md) | Cada criterio de V1, con su prueba y su estado |
| `paquete/`, `scripts/` | Lo que acompaña a `zka.exe` y cómo se construye |
| `docs/U1.md` | Contrato, evidencia y límites de U1 |
| `src/import/` | Lectura de archivos y codificaciones |
| `src/identity.rs` | Huella de cada documento |
| `src/profile.rs` | Perfil estadístico de un corpus |
| `docs/U3.md` | Estado de U3 |
| `docs/U4.md` | Estado de U4 |
| `docs/U5.md` | Estado de U5 |
| `docs/U2.md` | Estado de U2 |
| `docs/APROBACIONES.md` | Decisiones de la reconstrucción, desde Q49 |
| `docs/OBJETIVOS.md` | Objetivos del propietario y su cobertura |
| `docs/REVISION-U1-U2.md` | Revisión independiente y hallazgos abiertos |
| `docs/PROTOTIPO-Q51.md` | Qué demostró el prototipo de teclado |
| `docs/norma/` | Especificación v1.2, copia sin modificar |

Este código se escribió sin abrir el código histórico. No añadas a este repositorio corpus privados ni la carpeta `vendor/`.
