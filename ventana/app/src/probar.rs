//! `--probar ARCHIVO`: abre, espera a que se vea, escribe lo medido y cierra.

use std::ffi::OsString;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::Serialize;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tauri::{AppHandle, Manager};

use crate::{textos, App};

/// Cuánto se espera a que la ventana se vea.
const PATIENCE: Duration = Duration::from_secs(60);

pub struct Probe {
    /// Dónde escribir; `None` si no se ha pedido probar.
    file: Option<PathBuf>,
    started: Instant,
    engine: String,
}

impl Probe {
    pub fn from_args(
        args: impl Iterator<Item = OsString>,
        started: Instant,
        engine: String,
    ) -> Self {
        Self {
            file: target(args),
            started,
            engine,
        }
    }
}

fn target(mut args: impl Iterator<Item = OsString>) -> Option<PathBuf> {
    match (args.next(), args.next(), args.next()) {
        (Some(order), Some(file), None) if order == "--probar" => Some(file.into()),
        _ => None,
    }
}

/// Un proceso de ZKA: el programa o uno de su motor.
#[derive(Serialize)]
struct Process {
    pid: u32,
    nombre: String,
    megas: u64,
}

#[derive(Serialize)]
struct Report {
    milisegundos: u128,
    motor: Option<String>,
    ruta_motor: String,
    programa: String,
    datos: String,
    /// La suma; la memoria compartida cuenta en cada proceso.
    megas: u64,
    procesos: Vec<Process>,
}

/// Este programa y los que cuelgan de él.
fn processes() -> Vec<Process> {
    let Ok(mut system) = System::new() else {
        return Vec::new();
    };
    let Ok(own) = sysinfo::get_current_pid() else {
        return Vec::new();
    };
    let wanted = ProcessRefreshKind::nothing().with_memory().without_tasks();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, wanted);
    let ours = |mut pid: Pid| loop {
        if pid == own {
            return true;
        }
        match system.process(pid).and_then(|process| process.parent()) {
            Some(parent) if parent != pid => pid = parent,
            _ => return false,
        }
    };
    let mut found: Vec<Process> = system
        .processes()
        .iter()
        .filter(|(pid, process)| process.thread_kind().is_none() && ours(**pid))
        .map(|(pid, process)| Process {
            pid: pid.as_u32(),
            nombre: process.name().to_string_lossy().into_owned(),
            megas: process.memory() / (1 << 20),
        })
        .collect();
    found.sort_by_key(|process| process.pid);
    found
}

/// Lo que se le pregunta a la página que no llega a verse.
const STATE: &str = "JSON.stringify({estado: document.readyState, visible: \
    document.visibilityState, ms: performance.now(), recursos: performance\
    .getEntriesByType('resource').map((r) => [r.name, r.duration]), raiz: \
    document.getElementById('raiz')?.innerHTML.length})";

/// Si se prueba y la ventana no llega a verse, se escribe hasta dónde ha
/// llegado y se sale con fallo.
pub fn watch(app: &AppHandle) {
    let Some(file) = app.state::<App>().probe.file.clone() else {
        return;
    };
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(PATIENCE);
        eprintln!("{}", textos::said(textos::NEVER_SEEN));
        let _ = std::fs::write(file, stuck(&app).to_string());
        app.exit(1);
    });
}

/// Qué responde y qué no: el hilo principal, la sesión, la página y su motor.
fn stuck(app: &AppHandle) -> serde_json::Value {
    let answers = Duration::from_secs(5);
    let (tell, told) = std::sync::mpsc::channel();
    let _ = app.run_on_main_thread(move || {
        let _ = tell.send(());
    });
    let main = told.recv_timeout(answers).is_ok();
    let (tell, told) = std::sync::mpsc::channel();
    let window = app.get_webview_window(crate::WINDOW);
    let asked = window.map(|window| {
        window.eval_with_callback(STATE, move |said| {
            let _ = tell.send(said);
        })
    });
    serde_json::json!({
        "fallo": textos::NEVER_SEEN,
        "hilo_principal": main,
        "sesion_libre": app.state::<App>().session.try_lock().is_ok(),
        "preguntada": format!("{asked:?}"),
        "pagina": told.recv_timeout(answers).ok(),
        "procesos": processes(),
    })
}

/// La ventana ya se ve: si se prueba, se escribe lo medido y se cierra.
pub fn ready(app: &AppHandle) {
    let state = app.state::<App>();
    let Some(file) = &state.probe.file else {
        return;
    };
    let milisegundos = state.probe.started.elapsed().as_millis();
    let procesos = processes();
    let report = Report {
        milisegundos,
        motor: tauri::webview_version().ok(),
        ruta_motor: state.probe.engine.clone(),
        programa: std::env::current_exe()
            .map(|path| path.display().to_string())
            .unwrap_or_default(),
        datos: state.home.display().to_string(),
        megas: procesos.iter().map(|process| process.megas).sum(),
        procesos,
    };
    let written = serde_json::to_vec_pretty(&report)
        .map_err(std::io::Error::from)
        .and_then(|bytes| std::fs::write(file, bytes));
    match written {
        Ok(()) => app.exit(0),
        Err(error) => {
            eprintln!("{}", textos::said(&textos::cannot_write(file, &error)));
            app.exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(args: &[&str]) -> Option<PathBuf> {
        target(args.iter().map(OsString::from))
    }

    #[test]
    fn only_probar_with_one_file_asks_for_a_probe() {
        assert_eq!(asked(&["--probar", "a.json"]), Some("a.json".into()));
        assert_eq!(asked(&[]), None);
        assert_eq!(asked(&["--probar"]), None);
        assert_eq!(asked(&["a.json"]), None);
        assert_eq!(asked(&["--probar", "a.json", "más"]), None);
    }
}
