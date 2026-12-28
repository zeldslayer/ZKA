//! El motor web incluido: que se use el de la carpeta y nunca el del sistema.

#[cfg(windows)]
use std::path::Path;
use std::path::PathBuf;

/// Carpeta, junto al programa, con `msedgewebview2.exe`.
#[cfg(windows)]
const MOTOR: &str = "motor";

/// Sin conexiones propias del motor: las tres primeras desactivaciones son las
/// que Tauri pone solo; la última regla impide encontrar cualquier servidor.
pub const OPCIONES: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
    --disable-background-networking --disable-component-update --disable-domain-reliability \
    --disable-sync --no-pings \
    --host-resolver-rules=\"MAP * ~NOTFOUND, EXCLUDE tauri.localhost, EXCLUDE ipc.localhost\"";

fn carpeta() -> PathBuf {
    let programa = std::env::current_exe().expect("el programa tiene ruta");
    programa.parent().expect("y carpeta").to_path_buf()
}

/// Dónde está el motor que se usa.
pub fn ruta() -> String {
    #[cfg(windows)]
    {
        carpeta().join(MOTOR).display().to_string()
    }
    #[cfg(not(windows))]
    {
        "WebKitGTK del sistema".to_owned()
    }
}

/// Deja listo el motor y devuelve dónde guarda sus datos.
pub fn preparar() -> PathBuf {
    let carpeta = carpeta();
    #[cfg(windows)]
    {
        let motor = carpeta.join(MOTOR);
        if !motor.join("msedgewebview2.exe").is_file() {
            rfd::MessageDialog::new()
                .set_title("ZKA")
                .set_description("Falta la carpeta «motor». Extrae el ZIP completo.")
                .show();
            std::process::exit(2);
        }
        dar_permisos(&motor);
        std::env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", &motor);
    }
    carpeta.join("datos-ventana")
}

/// En Windows 10, el motor corre aislado y necesita leer su propia carpeta.
/// Quien extrajo el ZIP es su dueño: no hace falta ser administrador.
#[cfg(windows)]
fn dar_permisos(motor: &Path) {
    use std::os::windows::process::CommandExt;
    const SIN_CONSOLA: u32 = 0x0800_0000;
    let sistema = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let _ = std::process::Command::new(Path::new(&sistema).join(r"System32\icacls.exe"))
        .arg(motor)
        .args([
            "/grant",
            "*S-1-15-2-2:(OI)(CI)(RX)",
            "*S-1-15-2-1:(OI)(CI)(RX)",
        ])
        .creation_flags(SIN_CONSOLA)
        .output();
}
