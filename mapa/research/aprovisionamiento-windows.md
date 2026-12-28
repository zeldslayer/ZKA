# Aprovisionamiento Windows — revisión 19

Estado: guía preparada, no ejecutada en el equipo del usuario. Base: ticket 14, Q30, Q9, investigación del entorno r16. No es código del producto.

## 1. Diagnóstico local (primero)

Abrir PowerShell normal, sin administrador; pegar:

```powershell
Get-CimInstance Win32_OperatingSystem | Select-Object Caption, Version, BuildNumber, OSArchitecture | Format-List
foreach ($tool in 'rustup','rustc','cargo','git','python') {
    if (Get-Command $tool -ErrorAction SilentlyContinue) {
        Write-Output "$tool : disponible en PATH"
        & $tool --version
    } else {
        Write-Output "$tool : no localizado en PATH"
    }
}
```

Si Rust está disponible, ejecutar adicionalmente `rustc -Vv` y `rustup target list --installed`. No hace falta compartir el nombre del equipo, usuario o rutas privadas. Revisar y ocultar esas rutas si aparecen en mensajes de error. Ausencia en PATH no demuestra ausencia de instalación.

## 2. Instalación condicional (después de revisar diagnóstico)

- [Instalación oficial de Rust](https://rust-lang.org/es/tools/install/): Rustup x64, toolchain estable MSVC x64. Si Rustup solicita herramientas C++, seguir su indicación. No reinstalar una herramienta existente sin razón.
- [Microsoft: herramientas de compilación C++](https://learn.microsoft.com/en-us/cpp/overview/acquire-msvc): carga de trabajo Desktop development with C++, MSVC x64/x86 y SDK compatible. Verificar edición/build y compatibilidad antes de seleccionar versión. No instalar IDE completo por defecto. Puede requerir administrador y conexión durante la instalación; no en uso final.
- Cerrar y abrir PowerShell; repetir diagnóstico. Registrar la versión exacta comprobada de Rust, Cargo, MSVC y SDK. Fijar versiones para desarrollo después de verificar dependencias; no presuponer versiones.

## 3. Prueba mínima (después de instalar y verificar)

Desde PowerShell normal, con target x86_64-pc-windows-msvc instalado y sin requerir dependencias externas:

```powershell
$probe = Join-Path $env:TEMP ('kls-probe-' + [guid]::NewGuid().ToString('N'))
cargo new --bin --vcs none --edition 2021 $probe
if ($LASTEXITCODE -ne 0) { throw 'cargo new fallo' }
Push-Location $probe
try {
    cargo generate-lockfile --offline
    if ($LASTEXITCODE -ne 0) { throw 'lockfile fallo' }
    cargo test --frozen --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw 'cargo test fallo' }
    cargo run --frozen --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw 'cargo run fallo' }
} finally { Pop-Location }
```

Esperado: compilación correcta y Hello, world!; cargo test del proyecto generado no incluye pruebas unitarias. --frozen evita cambios de lockfile y acceso de Cargo a red; no acredita aislamiento físico. El directorio temporal no se elimina automáticamente; puede borrarse manualmente después de revisar resultados. No se crea código de producto.

## 4. Pasos pendientes para cerrar el ticket

- Verificar instalación local, versiones y compilación mínima mediante evidencia devuelta por el usuario.
- Adquirir y fijar fuente Oxeylyzer 0.1.2, commit/procedencia, licencia, checksum, dependencias y corpus Gutenberg 1342 con checksum conforme a [protocolo](concordancia-externa.md). Preparar ejecución offline; aún no adquiridos/verificados.
- Identificar VM/equipo limpio Windows 10 x64 para futura aceptación (edición/build y mecanismo de acceso), separado del equipo con herramientas de desarrollo. No exigir ejecutar producto inexistente.
- Registrar evidencia de cierre; desbloquear ticket de concordancia sin declarar T-100.1 superado.

Fuentes: https://doc.rust-lang.org/cargo/getting-started/installation.html ; https://doc.rust-lang.org/stable/rustc/platform-support/windows-msvc.html ; https://learn.microsoft.com/en-us/visualstudio/install/workload-component-id-vs-build-tools ; https://doc.rust-lang.org/stable/cargo/commands/cargo-vendor.html .
