# Evidencia de aprovisionamiento — revisión 20

Fuente: registros PowerShell aportados por el usuario en esta conversación (no ejecución directa del asistente). Se omiten rutas con nombre de usuario.

- Windows 10 Pro 22H2, build 19045, x64. Host y target `x86_64-pc-windows-msvc`. Rustup 1.29.3, rustc 1.100.1, commit `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, LLVM 23.1.5; Cargo 1.100.1; Git 2.56.0.windows.2; Python 3.15.3.
- Prueba mínima Release offline sin dependencias: Hello, world!, 0.47 s.
- Prueba de dependencias: NFC, grafemas, SHA-256, SQLite 3.54.1 bundled, JSON, CSV, CLI: siete comprobaciones pasan en cada una de tres ejecuciones (21/21 repeticiones, no 21 casos distintos). Release inicial 17.99 s, offline con caché 14.98 s, offline con CARGO_HOME inicialmente vacío y vendor 15.46 s. Una advertencia de dependencia directa serde no utilizada; no se probó derive directamente.
- Dependencias directas: clap 4.6.10, csv 1.4.0, rusqlite 0.43.0 (bundled), serde 1.0.230 (derive), serde_json 1.0.157, sha2 0.11.3, unicode-normalization 0.1.26, unicode-segmentation 1.14.0.
- Toolchain exacto instalado con rustfmt y clippy. `cargo vendor --locked --versioned-dirs vendor`: 60 paquetes. `cargo run --release --frozen --target x86_64-pc-windows-msvc --target-dir verified-target` con CARGO_HOME nuevo y configuración local vendor: éxito, hash de Cargo.lock sin cambios: `EC826FAAC8A9BF25AA5AD5713081DA938D305F8838E83D0BDFCF6B4326236214`.
- Carpeta local a conservar: `%USERPROFILE%/KLS-validacion-065f498a`. Cargo.lock y fuentes no se han transferido al asistente. No se ha auditado la configuración de compiladores C/SDK, ni probado compilación binaria reproducible bit a bit, aislamiento físico de red, runtime en Windows limpio o licencias completas. Las versiones son candidatas.

## Siguiente paso

[Script de preparación de Oxeylyzer y corpus](preparar-oraculo.ps1), no ejecutado por el asistente. Descarga y fija crate 0.1.2, corpus Gutenberg 1342, hash de corpus y lock, metadata de procedencia del crate, licencia declarada, vendor y smoke test de API pública en compilación frozen. No genera todavía conteos crudos ni satisface T-100.1. Verificar fuente local, extracción y licencia antes del harness; registrar ruta para VM/equipo limpio. Referencias: https://docs.rs/oxeylyzer-core/0.1.2/oxeylyzer_core/data/struct.Data.html ; https://docs.rs/oxeylyzer-core/latest/src/oxeylyzer_core/data.rs.html ; https://www.gutenberg.org/ebooks/1342 ; https://www.gutenberg.org/cache/epub/1342/ .

## Actualización r21 — oráculo disponible

Fuente: registro PowerShell aportado por el usuario. La primera compilación de `kls_oracle_probe` falló al enlazar: `LNK2019 SystemFunction036` desde nanorand 0.7.0, seguido de `LNK1120`. Se añadió `build.rs` al proyecto experimental, declarando `cargo:rustc-link-lib=advapi32` en Windows. No se modificaron las fuentes vendorizadas ni Cargo.lock. El usuario ejecutó `cargo run --release --frozen --target x86_64-pc-windows-msvc`: éxito, 0.58 s de compilación incremental; no es benchmark de compilación limpia. Smoke test público sobre `ababa`: totales 5 y 4; a=60%, ab=50%. El resultado no genera conteos crudos ni prueba T-100.1.

- Oxeylyzer Core 0.1.2, 116 paquetes vendorizados, licencia declarada Apache-2.0. Checksum de la distribución según Cargo.lock: `396c5acd322c115e3519440800c77bf589808ba493969f6ab80cfff66c1bc397`.
- Commit declarado en `.cargo_vcs_info.json`: `e707ae161986a5c8402c81dff44a3467356a1a97`, path `oxeylyzer-core`. Consulta de solo lectura a GitHub confirmó el commit y cambio de versión 0.1.1 → 0.1.2 (26-03-2026). No se compararon byte a byte las fuentes locales con GitHub. [Commit](https://github.com/o-x-e-y/oxeylyzer/commit/e707ae161986a5c8402c81dff44a3467356a1a97).
- Cargo.lock SHA-256: `8F1CB429677533EB60FB9C07A11CDEFB3E39D02D735DFADA2673FF315D9EA958`.
- Corpus Gutenberg 1342, URL `https://www.gutenberg.org/cache/epub/1342/pg1342.txt`, 772386 bytes, SHA-256 `3F6BB9D6F78E0293B56ACD4714DD68CB7D6D1D293402031CE9D5A216BCAF9D75`. Los registros anteriores indican que el script superó la comprobación de marcadores y UTF-8. Cuerpo y segmentos aún no extraídos ni verificados; licencia/avisos de redistribución pendientes de revisión antes de compartir fixtures.
- Carpeta local `%USERPROFILE%/KLS-oraculo-824155bd`. Conservar `pg1342.txt`, `Cargo.lock`, `Cargo.toml`, `rust-toolchain.toml`, `.cargo/config.toml`, `build.rs`, `src/`, `vendor/`. No se han transferido esos archivos.

## Ruta de aceptación limpia (candidato r21)

Candidato: VM Windows 10 Pro 22H2 x64 build 19045, Hyper-V en el equipo de desarrollo si es compatible y el usuario dispone de medio y licencia adecuados; alternativa VM con hipervisor ya disponible o segundo equipo limpio. No instalar ni activar Hyper-V todavía. Identificar disponibilidad y acceso; crear/validar la VM antes de T-101.1, no confundir con el host de desarrollo. Prueba del producto: cuenta estándar, red desconectada, sin Rust/MSVC ni dependencias instaladas para KLS, ZIP extraído, registrar build y resultados. [Requisitos Hyper-V](https://learn.microsoft.com/windows-server/virtualization/hyper-v/host-hardware-requirements?pivots=windows).

## Actualización r22 — ruta identificada, VM aún no disponible

Diagnóstico PowerShell comunicado por el usuario: AMD Ryzen 9 5900X de 12 núcleos (corrige el modelo de equipo conocido, no cambia los requisitos de aceptación ni la referencia histórica del diseño); VirtualizationFirmwareEnabled=False; SecondLevelAddressTranslationExtensions=True; VMMonitorModeExtensions=True; HypervisorPresent=False. Get-Command no devolvió Get-VM, VBoxManage ni vmrun; no prueba ausencia de instalaciones. No se verificaron RAM actual, DEP/NX, espacio, licencia ni medios de instalación.

Ruta primaria identificada: habilitar SVM/AMD-V en UEFI con consentimiento del usuario, comprobar requisitos restantes, habilitar Hyper-V en el host Windows 10 Pro con permisos administrativos y reinicio cuando se necesite, disponer de medio legítimo y licencia adecuada de Windows 10 Pro 22H2 x64, crear VM aislada, configurar cuenta estándar y checkpoint limpio. Candidatos de recursos: 4 vCPU, 8 GB RAM, disco dinámico 64 GB, sujetos a recursos reales. Alternativa si no es viable: otro equipo/VM limpio con acceso autorizado. La virtualización deshabilitada es un obstáculo operativo pendiente, no requisito para ejecutar el oráculo ya funcional. No se cambió firmware ni se activó Hyper-V.

Se cierra el aprovisionamiento por su criterio de ruta identificada, no por existencia de VM. Antes de T-101.1 se exige materializar y verificar el entorno limpio real; no se acepta el host de desarrollo como sustituto. Windows 10 Pro terminó soporte ordinario el 14-10-2025; mantener invitado aislado y verificar licencia/medio. Referencias: https://learn.microsoft.com/windows-server/virtualization/hyper-v/host-hardware-requirements?pivots=windows ; https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/get-started/install-hyper-v?pivots=windows ; https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro .
