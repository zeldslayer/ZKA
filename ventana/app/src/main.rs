//! La ventana de ZKA. Aquí solo se pasan órdenes a `zka_editor::Session` y se
//! abren los diálogos: ni cifras ni reglas.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use std::time::Instant;

use tauri::{Emitter, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use zka_editor::{Origin, Session};

mod motor;
mod ordenes;
mod probar;

/// Lo que comparten las órdenes.
pub struct App {
    /// `None` cuando el programa ya se cierra.
    session: Mutex<Option<Session>>,
    /// Hay cambios sin guardar: se mira al cerrar sin esperar a nadie.
    dirty: AtomicBool,
    home: PathBuf,
    probe: probar::Probe,
}

const WINDOW: &str = "principal";

fn main() {
    let started = Instant::now();
    let Some(folder) = std::env::current_exe()
        .ok()
        .and_then(|program| program.parent().map(PathBuf::from))
    else {
        return motor::fail("No se sabe en qué carpeta está el programa.");
    };
    let engine = motor::prepare(&folder);
    let home = folder.join("datos");
    let app = App {
        session: Mutex::new(Some(Session::new(home.clone()))),
        dirty: AtomicBool::new(false),
        home: home.clone(),
        probe: probar::Probe::from_args(std::env::args_os().skip(1), started, engine),
    };
    let built = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(app)
        .invoke_handler(ordenes::handler())
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if ordenes::is_dirty(window) {
                    // La ventana pregunta y, si procede, pide cerrar.
                    api.prevent_close();
                    let _ = window.emit("close-requested", ());
                }
            }
        })
        .setup(move |app| {
            let handle = app.handle().clone();
            ordenes::with(app.handle(), |session| {
                session.set_on_change(Box::new(move || {
                    let _ = handle.emit("changed", ());
                }));
                // La primera vez hay un teclado a la vista.
                let preset = zka_editor::presets()
                    .into_iter()
                    .find(|p| p.preset == "iso");
                let origin = preset.and_then(|p| {
                    serde_json::from_value::<Origin>(
                        serde_json::json!({ "preset": { "preset": p.preset } }),
                    )
                    .ok()
                });
                if let Some(origin) = origin {
                    let _ = session.open(origin);
                }
            });
            probar::watch(app.handle());
            WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::default())
                .title("ZKA")
                .inner_size(1280.0, 720.0)
                .min_inner_size(960.0, 600.0)
                .center()
                .additional_browser_args(motor::OPTIONS)
                .data_directory(home.join("motor"))
                // La ventana no sale de su propia página.
                .on_navigation(|url| {
                    matches!(url.scheme(), "tauri") || url.host_str() == Some("tauri.localhost")
                })
                .build()?;
            Ok(())
        })
        .build(tauri::generate_context!());
    match built {
        Ok(built) => built.run(|handle, event| {
            // La sesión se suelta antes de salir: deja escrita la copia de
            // recuperación y quita su cerrojo.
            if let tauri::RunEvent::Exit = event {
                ordenes::end(handle);
            }
        }),
        Err(error) => motor::fail(&format!("La ventana no puede arrancar: {error}")),
    }
}
