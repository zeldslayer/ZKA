//! La ventana de ZKA. Aquí solo se pasan órdenes a `zka_editor::Session` y se
//! abren los diálogos: ni cifras ni reglas.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder, Window, WindowEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use zka_editor::{Origin, Session};

mod cierre;
mod importar;
mod motor;
mod ordenes;
mod probar;
mod textos_es;

use textos_es as textos;

/// Lo que comparten las órdenes.
pub struct App {
    /// `None` cuando el programa ya se cierra.
    session: Mutex<Option<Session>>,
    /// Hay cambios sin guardar: se mira al cerrar sin esperar a nadie.
    dirty: AtomicBool,
    closing: cierre::Closing,
    /// Hay una importación sin acabar, para preguntar sin la página.
    importing: AtomicBool,
    /// Las rutas elegidas para importar.
    memory: Mutex<importar::Memory>,
    home: PathBuf,
    probe: probar::Probe,
}

const WINDOW: &str = "principal";

/// Cuánto se espera a que la página conteste antes de preguntar sin ella.
const ANSWER_WITHIN: Duration = Duration::from_secs(2);

fn ask_to_close(window: &Window) {
    let Some(id) = window.state::<App>().closing.request() else {
        return;
    };
    let window = window.clone();
    std::thread::spawn(move || {
        let _ = window.emit("close-requested", id);
        let closing = &window.state::<App>().closing;
        if closing.wait(id, ANSWER_WITHIN) {
            return;
        }
        let importing = window.state::<App>().importing.load(Ordering::SeqCst);
        let question = cierre::question(ordenes::is_dirty(&window), importing);
        let close = window
            .dialog()
            .message(question)
            .title("ZKA")
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::OkCancelCustom(
                textos::CLOSE.to_owned(),
                textos::WAIT.to_owned(),
            ))
            .parent(&window)
            .blocking_show();
        if close {
            // Al salir, la sesión deja escrita la copia de recuperación.
            window.app_handle().exit(0);
        }
        closing.release();
    });
}

fn main() {
    let started = Instant::now();
    let Some(folder) = std::env::current_exe()
        .ok()
        .and_then(|program| program.parent().map(PathBuf::from))
    else {
        return motor::fail(textos::NO_FOLDER);
    };
    let engine = motor::prepare(&folder);
    let home = folder.join("datos");
    let app = App {
        session: Mutex::new(Some(Session::new(home.clone()))),
        dirty: AtomicBool::new(false),
        closing: cierre::Closing::default(),
        importing: AtomicBool::new(false),
        memory: Mutex::default(),
        home: home.clone(),
        probe: probar::Probe::from_args(std::env::args_os().skip(1), started, engine),
    };
    let built = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(app)
        .invoke_handler({
            let orders = ordenes::handler();
            move |invoke| {
                probar::note(format!("orden {}", invoke.message.command()));
                orders(invoke)
            }
        })
        .on_page_load(|_, load| probar::note(format!("pagina {:?} {}", load.event(), load.url())))
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Cerrar es cosa de la página, que sabe lo que hay a medio
                // escribir; si no contesta, pregunta el sistema.
                api.prevent_close();
                ask_to_close(window);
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
            probar::note("preparando".into());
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
            probar::note("ventana creada".into());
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
        Err(error) => motor::fail(&textos::cannot_start(&error)),
    }
}
