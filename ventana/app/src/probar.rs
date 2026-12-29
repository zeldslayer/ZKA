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

/// Si se prueba y la ventana no llega a verse, se sale con fallo.
pub fn watch(app: &AppHandle) {
    if app.state::<App>().probe.file.is_some() {
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(PATIENCE);
            eprintln!("{}", textos::said(textos::NEVER_SEEN));
            let state = app.state::<App>();
            let locked = state.session.try_lock().is_err();
            let (tell, told) = std::sync::mpsc::channel();
            let _ = app.run_on_main_thread(move || {
                let _ = tell.send(());
            });
            let alive = told.recv_timeout(Duration::from_secs(3)).is_ok();
            let (tell, told) = std::sync::mpsc::channel();
            let page = app.get_webview_window("principal").map(|w| {
                let sent = w.eval_with_callback(
                    "JSON.stringify([location.href,document.readyState,document.visibilityState,document.hidden,performance.now(),performance.getEntriesByType('resource').map(r=>[r.name,r.startTime|0,r.duration|0]),document.getElementById('raiz')?.innerHTML.length,document.body?.innerText.slice(0,300)])",
                    move |said| { let _ = tell.send(said); },
                );
                format!("{sent:?} visible {:?} minimizada {:?} foco {:?}", w.is_visible(), w.is_minimized(), w.is_focused())
            });
            let said = told.recv_timeout(Duration::from_secs(10));
            let text = format!(
                "FALLO sesion ocupada: {locked}; hilo principal vivo: {alive}; ventana: {page:?}; pagina: {said:?}; procesos: {}",
                serde_json::to_string(&processes()).unwrap_or_default(),
            );
            let _ = std::fs::write(state.probe.file.as_ref().unwrap(), text);
            app.exit(1);
        });
    }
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
