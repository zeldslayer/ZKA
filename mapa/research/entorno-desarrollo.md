# Entorno de desarrollo y validación portable — r16

Estado: investigación de planificación resuelta; infraestructura y validación pendientes. Base D-048/059/068/069/070/072/101, ADR 0022, T-101.1, ACCEPTANCE § de portabilidad, TP-027/028 y Q9. No autoriza implementación.

## Evidencia del entorno

Comandos `command -v rustc cargo rustup git python3 gcc clang x86_64-w64-mingw32-gcc wine`, `uname -a`, versiones y `curl -ILsS --connect-timeout 4 --max-time 7 URL` ejecutados. Linux x86_64; Python 3.13.5, Git 2.47.3, GCC 14.2.0, Clang 17.0.0. No se localizaron rustc, cargo, rustup, MinGW, Wine ni PowerShell en PATH; tampoco ~/.cargo/bin ni ~/.rustup/toolchains. No se dispone de Windows real. DNS falló para static.rust-lang.org, static.crates.io y www.gutenberg.org (curl 6). No se instaló nada ni se compiló código. No se verifica disponibilidad en otras máquinas.

## Decisión candidata de desarrollo

- Rust estable con versión exacta fijada en `rust-toolchain.toml` al aprovisionar, no canal flotante en compilación de entrega. Registrar `rustc -Vv`, `cargo -V`, `rustup show`, compilador y SDK. Seleccionar versión soportada tras comprobar requisitos de crates, no fijar número sin ejecutar. Cargo.lock versionado y revisión de cambios; workspace modular, núcleo independiente de sistema operativo y SQLite, sin GUI en V1. Windows nativo x86_64-pc-windows-msvc, con MSVC y Windows SDK en máquina de desarrollo. Linux opcional para pruebas del núcleo. No asumir que cross-compilation equivale a ejecución Windows.
- Dependencias candidatas, no confirmadas: unicode-normalization, unicode-segmentation (misma versión Unicode verificada), sha2, rusqlite con `bundled`, serde/serde_json, csv, clap. Seleccionar versiones y features mínimos con MSRV, licencia, auditoría, compilación y pruebas; no dependencias de red o GUI en ejecución V1. Oxeylyzer solo referencia externa de investigación. Rust soporta `crt-static`; candidato `-C target-feature=+crt-static` para entrega MSVC. Verificar también runtime de código C, dependencias transitivas y tabla de importación PE (dumpbin /DEPENDENTS, revisión de dependencias y prueba limpia); si se requiere DLL externa, empaquetar únicamente redistribuibles autorizados. No afirmar binario totalmente estático ni ausencia de DLL del SO.
- Preparación conectada separada: descargar toolchain, SDK, fuentes y dependencias verificadas; generar lockfile, `cargo vendor --locked vendor` y conservar configuración de reemplazo de fuentes; archivar checksum y licencias. En entorno preparado sin red: `cargo test --workspace --frozen`, `cargo clippy --workspace --all-targets --frozen -- -D warnings`, `cargo fmt --all -- --check`, `cargo build --release --target x86_64-pc-windows-msvc --frozen` (desde workspace real cuando exista). Congelar toolchain también, porque Cargo no instala componentes offline. No confundir offline del producto (obligatorio) con disponibilidad previa del SDK/dependencias para construir.
- TDD: referencia simple, propiedades, integración, regresiones, Unicode oficial y fixtures externos. Medir versión, corpus/hash, configuración, hardware, SO, repeticiones, tamaño ZIP, RAM pico y grafemas/s; separar calentamiento, mediana y dispersión. Ryzen 9 3900X/64 GB es equipo de referencia D-068, no mínimo. TP-028 sigue abierto a medición. No objetivos arbitrarios.

## Paquete candidato V1 y aceptación (futura)

ZIP con ejecutable CLI (nombre de trabajo), recursos locales, avisos/licencias, documentación ES/EN y manifest SHA-256. Sin Python, Cargo, Node, WebView2 ni instalador obligatorio. Datos junto al ejecutable por defecto; ruta alternativa para carpetas no escribibles. Exportaciones CSV/TSV/JSON/HTML estático legibles sin red; no recursos CDN. Migración y backups según contratos; no incluir textos no autorizados. Revisar licencias y dependencias transitivas, versión de SQLite, avisos de redistribución, inventario de componentes. No fijar licencia de producto TP-013 aquí.

Matriz mínima propuesta: máquina de compilación Windows x64 con SDK; VM o equipo Windows 10 x64 limpio sin herramientas de desarrollo, sin runtime extra preinstalado, con usuario estándar y red desconectada. Registrar edición, build y parches; 22H2 como primer candidato, no reducción del requisito D-048 sin acuerdo. Probar extracción, CLI ayuda/versión, importación de caso de referencia, persistencia/cierre/reapertura, exportación, ruta con espacios/Unicode, ruta alternativa, carpeta de solo lectura, archivos malformados, cancelación/recuperación, traslado de datos cerrados y coherentes a otra instalación y reapertura. Registrar resultados, hashes y logs, no certificar sin ejecución. Windows 11 puede ser prueba adicional, no sustituye Windows 10. Windows 10 Home/Pro acabó soporte general el 14-10-2025; ESU/LTSC tienen condiciones distintas. Mantener requisito aprobado, recomendar VM aislada y SO mantenido para desarrollo/uso habitual; offline no elimina riesgos de archivos malformados.

## Bloqueo operacional

Crear tarea [Aprovisionar entorno ejecutable](../tickets/14.md), necesaria para ejecutar referencia externa. La investigación de arquitectura se cierra; la tarea no. Se necesita acceso a equipo/VM o entorno de desarrollo con Rust, herramientas nativas y adquisición de corpus/crate; después ejecutar el oráculo según investigación r15. La aceptación de V1 sigue bloqueada por concordancia y CLI. No condicionar autorización inicial a ejecutar el producto inexistente. T-101.1 permanece pendiente de producto compilado. TP-027/028 provisionales. Sin subagentes independientes ni repositorio conectado; registro Markdown local.

## Fuentes primarias consultadas

- Rust platform support: https://doc.rust-lang.org/stable/rustc/platform-support.html ; https://doc.rust-lang.org/stable/rustc/platform-support/windows-msvc.html
- Instalación: https://rust-lang.org/install
- Cargo vendor / frozen: https://doc.rust-lang.org/stable/cargo/commands/cargo-vendor.html
- CRT: https://doc.rust-lang.org/stable/reference/linkage.html ; https://learn.microsoft.com/en-us/cpp/c-runtime-library/crt-library-features?view=msvc-170
- Redistribución: https://learn.microsoft.com/en-us/cpp/windows/redistributing-visual-cpp-files?view=msvc-170
- rusqlite bundled: https://docs.rs/crate/rusqlite/0.40.2 (ejemplo de feature, no versión seleccionada)
- Ciclo Windows 10: https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro ; https://learn.microsoft.com/en-us/windows/release-health/release-information
