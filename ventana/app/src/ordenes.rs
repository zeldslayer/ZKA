//! Las órdenes de la ventana. Todas son `async`, así que ninguna corre en su
//! hilo. La ventana no da rutas: salen del diálogo o de lo último usado.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Manager, Window};
use tauri_plugin_dialog::{DialogExt, FilePath};
use zka_editor::{
    Edit, Export, FingerView, KeyDetail, Level, Notice, Offer, Options, Origin, PresetChoice,
    Problem, ProblemKind, Results, Session, Target, View,
};

use crate::App;

type Answer<T> = Result<T, Problem>;

fn refused(message: &str) -> Problem {
    Problem {
        kind: ProblemKind::Refused,
        message: message.to_owned(),
    }
}

/// Usa la sesión; `None` si el programa ya se cierra.
pub fn with<T>(app: &AppHandle, work: impl FnOnce(&mut Session) -> T) -> Option<T> {
    let state = app.state::<App>();
    let mut held = state.session.lock().unwrap_or_else(|it| it.into_inner());
    let session = held.as_mut()?;
    let done = work(session);
    let dirty = session.view(None, Level::Plain).dirty;
    state.dirty.store(dirty, Ordering::SeqCst);
    Some(done)
}

/// Como [`with`], para lo que solo se mira.
fn look<T>(app: &AppHandle, work: impl FnOnce(&mut Session) -> T) -> Answer<T> {
    let state = app.state::<App>();
    let mut held = state.session.lock().unwrap_or_else(|it| it.into_inner());
    held.as_mut()
        .map(work)
        .ok_or_else(|| refused("ZKA se está cerrando"))
}

fn change<T>(app: &AppHandle, work: impl FnOnce(&mut Session) -> Answer<T>) -> Answer<T> {
    with(app, work).unwrap_or_else(|| Err(refused("ZKA se está cerrando")))
}

pub fn is_dirty(window: &Window) -> bool {
    window.state::<App>().dirty.load(Ordering::SeqCst)
}

pub fn end(app: &AppHandle) {
    let state = app.state::<App>();
    let session = state
        .session
        .lock()
        .unwrap_or_else(|it| it.into_inner())
        .take();
    drop(session);
}

/// Lo último usado, para ofrecerlo.
#[derive(Serialize)]
struct RecentView {
    keyboard: Option<String>,
    project: Option<String>,
}

fn recent_view(session: &Session) -> RecentView {
    let shown = |path: Option<PathBuf>| path.map(|path| path.display().to_string());
    let recent = session.recent();
    RecentView {
        keyboard: shown(recent.keyboard),
        project: shown(recent.project),
    }
}

/// Lo que la ventana necesita al arrancar.
#[derive(Serialize)]
struct Start {
    presets: Vec<PresetChoice>,
    fingers: Vec<FingerView>,
    recovery: Offer,
}

#[derive(Serialize)]
struct Project {
    path: String,
    targets: Vec<Target>,
}

#[tauri::command(async)]
fn start(app: AppHandle) -> Answer<Start> {
    look(&app, |session| Start {
        presets: zka_editor::presets(),
        fingers: zka_editor::fingers(),
        recovery: session.recovery(),
    })
}

fn level_named(name: &str) -> Level {
    Level::from_name(name).unwrap_or(Level::Plain)
}

#[tauri::command(async)]
fn view(app: AppHandle, layer: Option<String>, level: String) -> Answer<View> {
    look(&app, |session| {
        session.view(layer.as_deref(), level_named(&level))
    })
}

#[tauri::command(async)]
fn key(app: AppHandle, id: String, layer: Option<String>) -> Answer<KeyDetail> {
    look(&app, |session| session.key(&id, layer.as_deref()))?
}

#[tauri::command(async)]
fn results(app: AppHandle) -> Answer<Results> {
    look(&app, |session| session.results())
}

#[tauri::command(async)]
fn edit(app: AppHandle, edit: Edit) -> Answer<()> {
    change(&app, |session| session.edit(edit))
}

#[tauri::command(async)]
fn undo(app: AppHandle) -> Answer<bool> {
    change(&app, |session| Ok(session.undo()))
}

#[tauri::command(async)]
fn redo(app: AppHandle) -> Answer<bool> {
    change(&app, |session| Ok(session.redo()))
}

#[tauri::command(async)]
fn open_preset(app: AppHandle, preset: String) -> Answer<Vec<Notice>> {
    let origin: Origin = serde_json::from_value(serde_json::json!({
        "preset": { "preset": preset }
    }))
    .map_err(|_| refused("teclado desconocido"))?;
    change(&app, |session| session.open(origin))
}

/// Lo que elige quien usa la ventana; `None` si cancela.
fn picked(chosen: Option<FilePath>) -> Answer<Option<PathBuf>> {
    chosen
        .map(|path| {
            path.into_path()
                .map_err(|_| refused("eso no es un archivo"))
        })
        .transpose()
}

fn dialog(app: &AppHandle) -> tauri_plugin_dialog::FileDialogBuilder<tauri::Wry> {
    let dialog = app.dialog().file();
    match app.get_webview_window(crate::WINDOW) {
        Some(window) => dialog.set_parent(&window),
        None => dialog,
    }
}

fn pick(app: &AppHandle, name: &str, extensions: &[&str]) -> Answer<Option<PathBuf>> {
    picked(
        dialog(app)
            .add_filter(name, extensions)
            .add_filter("Todos los archivos", &["*"])
            .blocking_pick_file(),
    )
}

/// El diálogo de guardar ya pregunta antes de reemplazar.
fn pick_new(app: &AppHandle, kind: &str, file: &str) -> Answer<Option<PathBuf>> {
    let extension = file.rsplit('.').next().unwrap_or_default();
    picked(
        dialog(app)
            .add_filter(kind, &[extension])
            .set_file_name(file)
            .blocking_save_file(),
    )
}

#[tauri::command(async)]
fn open_file(app: AppHandle) -> Answer<Option<Vec<Notice>>> {
    let Some(path) = pick(&app, "Teclado de ZKA o de KLE", &["json"])? else {
        return Ok(None);
    };
    change(&app, |session| session.open(Origin::File(path))).map(Some)
}

#[tauri::command(async)]
fn open_recent(app: AppHandle) -> Answer<Vec<Notice>> {
    change(&app, |session| match session.recent().keyboard {
        Some(path) => session.open(Origin::File(path)),
        None => Err(refused("no hay ningún teclado anterior")),
    })
}

#[tauri::command(async)]
fn recent(app: AppHandle) -> Answer<RecentView> {
    look(&app, |session| recent_view(session))
}

#[tauri::command(async)]
fn forget_recent(app: AppHandle) -> Answer<()> {
    look(&app, Session::forget_recent)
}

#[tauri::command(async)]
fn save(app: AppHandle, over_changes: bool) -> Answer<()> {
    change(&app, |session| session.save(over_changes))
}

/// El nombre que se propone, sin lo que un archivo no admite.
fn file_name(app: &AppHandle, extension: &str) -> Answer<String> {
    let name = look(app, |session| session.view(None, Level::Plain).name)?;
    let name: String = name
        .chars()
        .map(|c| match c.is_alphanumeric() || " -_".contains(c) {
            true => c,
            false => '_',
        })
        .take(80)
        .collect();
    let name = match name.trim() {
        "" => "teclado",
        name => name,
    };
    Ok(format!("{name}.{extension}"))
}

/// Falso si se cancela el diálogo.
#[tauri::command(async)]
fn save_as(app: AppHandle) -> Answer<bool> {
    let proposed = file_name(&app, "json")?;
    let Some(path) = pick_new(&app, "Teclado de ZKA", &proposed)? else {
        return Ok(false);
    };
    change(&app, |session| session.save_as(path, true))?;
    Ok(true)
}

#[tauri::command(async)]
fn export(app: AppHandle, what: Export) -> Answer<Option<Vec<Notice>>> {
    let (kind, extension) = match what {
        Export::Kle { .. } => ("KLE", "kle.json"),
        Export::Svg { .. } => ("Dibujo SVG", "svg"),
        Export::Png(_) => ("Imagen PNG", "png"),
    };
    let proposed = file_name(&app, extension)?;
    let Some(path) = pick_new(&app, kind, &proposed)? else {
        return Ok(None);
    };
    look(&app, |session| session.export(path, what, true))?.map(Some)
}

#[tauri::command(async)]
fn svg(app: AppHandle, layer: Option<String>, fingers: bool) -> Answer<String> {
    look(&app, |session| session.svg(layer.as_deref(), fingers))?
}

fn project(app: &AppHandle, path: PathBuf) -> Answer<Project> {
    let shown = path.display().to_string();
    let targets = change(app, |session| session.open_project(path))?;
    Ok(Project {
        path: shown,
        targets,
    })
}

#[tauri::command(async)]
fn open_project(app: AppHandle) -> Answer<Option<Project>> {
    let Some(path) = pick(&app, "Proyecto de ZKA", &["zka"])? else {
        return Ok(None);
    };
    project(&app, path).map(Some)
}

#[tauri::command(async)]
fn open_recent_project(app: AppHandle) -> Answer<Project> {
    let path = look(&app, |session| session.recent().project)?
        .ok_or_else(|| refused("no hay ningún proyecto anterior"))?;
    project(&app, path)
}

#[tauri::command(async)]
fn close_project(app: AppHandle) -> Answer<()> {
    look(&app, Session::close_project)
}

#[tauri::command(async)]
fn choose(app: AppHandle, target: Option<Target>) -> Answer<()> {
    look(&app, |session| session.choose(target))
}

#[tauri::command(async)]
fn set_options(app: AppHandle, options: Options) -> Answer<()> {
    look(&app, |session| session.set_options(options))
}

#[tauri::command(async)]
fn show_all(app: AppHandle, show: bool) -> Answer<()> {
    look(&app, |session| session.show_all(show))
}

#[tauri::command(async)]
fn recover(app: AppHandle, id: String) -> Answer<()> {
    change(&app, |session| session.recover(&id))
}

#[tauri::command(async)]
fn discard_recovery(app: AppHandle, id: String) -> Answer<()> {
    look(&app, |session| session.discard_recovery(&id))
}

/// Cierra la ventana. Con `discard`, los cambios sin guardar se pierden.
#[tauri::command(async)]
fn quit(app: AppHandle, discard: bool) -> Answer<()> {
    if discard {
        change(&app, |session| {
            session.close();
            Ok(())
        })?;
    }
    if let Some(window) = app.get_webview_window(crate::WINDOW) {
        window
            .destroy()
            .map_err(|_| refused("no se puede cerrar la ventana"))?;
    }
    Ok(())
}

/// La página contesta que se hace cargo de cerrar.
#[tauri::command(async)]
fn close_ack(app: AppHandle, id: u64) {
    app.state::<App>().closing.answer(id);
}

/// La llama la ventana cuando ya se ve.
#[tauri::command(async)]
fn ready(app: AppHandle) {
    crate::probar::ready(&app);
}

pub fn handler() -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        start,
        view,
        key,
        results,
        edit,
        undo,
        redo,
        open_preset,
        open_file,
        open_recent,
        recent,
        forget_recent,
        save,
        save_as,
        export,
        svg,
        open_project,
        open_recent_project,
        close_project,
        choose,
        set_options,
        show_all,
        recover,
        discard_recovery,
        quit,
        close_ack,
        ready
    ]
}
