//! El motor web: el de la carpeta `motor`, si está junto al programa, o el del
//! sistema (Q125). En los dos casos, sin conexiones propias.

use std::path::Path;

/// Sin conexiones propias del motor: las tres primeras desactivaciones son las
/// que Tauri pone solo; la última regla impide encontrar cualquier servidor.
pub const OPTIONS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
    --disable-background-networking --disable-component-update --disable-domain-reliability \
    --disable-sync --no-pings \
    --host-resolver-rules=\"MAP * ~NOTFOUND, EXCLUDE tauri.localhost, EXCLUDE ipc.localhost\"";

/// Dice por qué no se puede seguir y sale.
pub fn fail(message: &str) {
    #[cfg(windows)]
    rfd::MessageDialog::new()
        .set_title("ZKA")
        .set_level(rfd::MessageLevel::Error)
        .set_description(message)
        .show();
    eprintln!("zka: {message}");
    std::process::exit(2);
}

/// Deja listo el motor y devuelve de dónde sale.
pub fn prepare(folder: &Path) -> String {
    #[cfg(windows)]
    {
        let engine = folder.join("motor");
        if engine.is_dir() {
            if !engine.join("msedgewebview2.exe").is_file() {
                fail("La carpeta «motor» está incompleta. Extrae otra vez el ZIP entero.");
            }
            grant(&engine);
            std::env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", &engine);
            return engine.display().to_string();
        }
        if tauri::webview_version().is_err() {
            fail(
                "Este equipo no tiene el motor WebView2 de Microsoft. Usa el ZIP completo \
                 de ZKA, que lo lleva dentro.",
            );
        }
        "WebView2 del sistema".to_owned()
    }
    #[cfg(not(windows))]
    {
        let _ = folder;
        "WebKitGTK del sistema".to_owned()
    }
}

/// En Windows 10 el motor corre aislado y necesita leer su propia carpeta.
/// Quien extrajo el ZIP es su dueño: no hace falta ser administrador.
#[cfg(windows)]
fn grant(engine: &Path) {
    use std::os::windows::process::CommandExt;
    const NO_CONSOLE: u32 = 0x0800_0000;
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let _ = std::process::Command::new(Path::new(&system).join(r"System32\icacls.exe"))
        .arg(engine)
        .args([
            "/grant",
            "*S-1-15-2-2:(OI)(CI)(RX)",
            "*S-1-15-2-1:(OI)(CI)(RX)",
        ])
        .creation_flags(NO_CONSOLE)
        .output();
}
