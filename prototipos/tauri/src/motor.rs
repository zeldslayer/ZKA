//! El motor web incluido: que se use el de la carpeta y nunca el del sistema.

use std::path::{Path, PathBuf};

use serde::Serialize;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Carpeta, junto al programa, con `msedgewebview2.exe`.
#[cfg(windows)]
const MOTOR: &str = "motor";

#[derive(Serialize)]
pub struct Proceso {
    ruta: String,
    megas: u64,
}

fn carpeta() -> PathBuf {
    let programa = std::env::current_exe().expect("el programa tiene ruta");
    programa.parent().expect("y carpeta").to_path_buf()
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
        .args(["/grant", "*S-1-15-2-2:(OI)(CI)(RX)", "*S-1-15-2-1:(OI)(CI)(RX)"])
        .creation_flags(SIN_CONSOLA)
        .output();
}

/// Este programa y los que cuelgan de él.
pub fn procesos() -> Vec<Proceso> {
    let Ok(mut sistema) = System::new() else { return Vec::new() };
    let pedir = ProcessRefreshKind::nothing().with_memory().with_exe(UpdateKind::Always);
    sistema.refresh_processes_specifics(ProcessesToUpdate::All, true, pedir);
    let yo = sysinfo::get_current_pid().expect("hay proceso");
    let mio = |mut pid| loop {
        if pid == yo {
            return true;
        }
        match sistema.process(pid).and_then(|proceso| proceso.parent()) {
            Some(padre) if padre != pid => pid = padre,
            _ => return false,
        }
    };
    let todos = sistema.processes().iter().filter(|(pid, _)| mio(**pid));
    todos
        .filter(|(_, proceso)| proceso.thread_kind().is_none())
        .map(|(_, proceso)| Proceso {
            ruta: proceso.exe().unwrap_or(Path::new("?")).display().to_string(),
            megas: proceso.memory() / 1_048_576,
        })
        .collect()
}
