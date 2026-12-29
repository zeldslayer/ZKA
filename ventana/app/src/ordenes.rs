//! Las órdenes de la ventana. Todas son `async`, así que ninguna corre en su
//! hilo. La ventana no da rutas: salen del diálogo o de lo último usado.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Window};
use tauri_plugin_dialog::{DialogExt, FilePath};
use zka_editor::{
    csv_layout, system_separators, Edit, Export, FingerView, ImportInto, ImportProgress,
    ImportProject, ImportRequest, ImportState, KeyDetail, Level, Notice, Offer, Options, Origin,
    PresetChoice, Problem, ProblemKind, Results, Scope, Session, Table, TableExport, TableFormat,
    TableRequest, TableRow, TableState, Target, Unit, View,
};

use crate::importar::Memory;
use crate::{textos, App};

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
        .ok_or_else(|| refused(textos::CLOSING))
}

fn change<T>(app: &AppHandle, work: impl FnOnce(&mut Session) -> Answer<T>) -> Answer<T> {
    with(app, work).unwrap_or_else(|| Err(refused(textos::CLOSING)))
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

#[derive(Clone, Serialize)]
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
    .map_err(|_| refused(textos::UNKNOWN_KEYBOARD))?;
    change(&app, |session| session.open(origin))
}

/// Lo que elige quien usa la ventana; `None` si cancela.
fn picked(chosen: Option<FilePath>) -> Answer<Option<PathBuf>> {
    chosen
        .map(|path| path.into_path().map_err(|_| refused(textos::NOT_A_FILE)))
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
            .add_filter(textos::ALL_FILES, &["*"])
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
    let Some(path) = pick(&app, textos::KEYBOARD_OR_KLE, &["json"])? else {
        return Ok(None);
    };
    change(&app, |session| session.open(Origin::File(path))).map(Some)
}

#[tauri::command(async)]
fn open_recent(app: AppHandle) -> Answer<Vec<Notice>> {
    change(&app, |session| match session.recent().keyboard {
        Some(path) => session.open(Origin::File(path)),
        None => Err(refused(textos::NO_PREVIOUS_KEYBOARD)),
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
    Ok(safe_name(&name, textos::DEFAULT_NAME, extension))
}

fn safe_name(name: &str, otherwise: &str, extension: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| match c.is_alphanumeric() || " -_".contains(c) {
            true => c,
            false => '_',
        })
        .take(80)
        .collect();
    let name = match name.trim() {
        "" => otherwise,
        name => name,
    };
    format!("{name}.{extension}")
}

/// Falso si se cancela el diálogo.
#[tauri::command(async)]
fn save_as(app: AppHandle) -> Answer<bool> {
    let proposed = file_name(&app, "json")?;
    let Some(path) = pick_new(&app, textos::KEYBOARD_KIND, &proposed)? else {
        return Ok(false);
    };
    change(&app, |session| session.save_as(path, true))?;
    Ok(true)
}

#[tauri::command(async)]
fn export(app: AppHandle, what: Export) -> Answer<Option<Vec<Notice>>> {
    let (kind, extension) = match what {
        Export::Kle { .. } => (textos::KLE_KIND, "kle.json"),
        Export::Svg { .. } | Export::LoadSvg { .. } => (textos::SVG_KIND, "svg"),
        Export::Png(_) => (textos::PNG_KIND, "png"),
    };
    // Sin las cifras al día se dice antes de pedir dónde.
    if let Export::LoadSvg { layer } = &what {
        look(&app, |session| session.svg_load(layer.as_deref()))??;
    }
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
    let targets = change(app, |session| session.open_project(path.clone()))
        .inspect_err(|problem| noted(app, problem, &path))?;
    memory(app, |memory| memory.opened(path));
    Ok(Project {
        path: shown,
        targets,
    })
}

/// Recuerda cuál quedó a medias, por si se pide recuperarlo.
fn noted(app: &AppHandle, problem: &Problem, path: &Path) {
    if problem.kind == ProblemKind::Interrupted {
        memory(app, |memory| memory.interrupted = Some(path.to_owned()));
    }
}

/// Recupera el que se acaba de rechazar por haber quedado a medias y, con
/// `open`, lo abre.
#[tauri::command(async)]
fn recover_project(app: AppHandle, open: bool) -> Answer<Option<Project>> {
    let path = memory(&app, |memory| memory.interrupted.take())
        .ok_or_else(|| refused(textos::NOTHING_TO_RECOVER))?;
    look(&app, |session| session.recover_project(&path))??;
    open.then(|| project(&app, path)).transpose()
}

#[tauri::command(async)]
fn open_project(app: AppHandle) -> Answer<Option<Project>> {
    let Some(path) = pick(&app, textos::PROJECT_KIND, &["zka"])? else {
        return Ok(None);
    };
    project(&app, path).map(Some)
}

#[tauri::command(async)]
fn open_recent_project(app: AppHandle) -> Answer<Project> {
    let path = look(&app, |session| session.recent().project)?
        .ok_or_else(|| refused(textos::NO_PREVIOUS_PROJECT))?;
    project(&app, path)
}

#[tauri::command(async)]
fn close_project(app: AppHandle) -> Answer<()> {
    memory(&app, Memory::closed);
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

#[tauri::command(async)]
fn svg_load(app: AppHandle, layer: Option<String>) -> Answer<String> {
    look(&app, |session| session.svg_load(layer.as_deref()))?
}

#[tauri::command(async)]
fn explore(app: AppHandle, request: TableRequest) -> Answer<()> {
    look(&app, |session| session.explore(request))
}

#[tauri::command(async)]
fn table(app: AppHandle) -> Answer<Table> {
    look(&app, |session| session.table())
}

#[derive(Serialize)]
struct Rows {
    revision: u64,
    filas: Vec<TableRow>,
}

/// Las filas con la revisión de la que son. El hilo del explorador puede
/// publicar otra entre medias: entonces se vuelven a pedir.
fn rows_of(session: &Session, range: Range<usize>) -> Rows {
    loop {
        let revision = session.table().revision;
        let filas = session.rows(range.clone());
        if session.table().revision == revision {
            return Rows { revision, filas };
        }
    }
}

#[tauri::command(async)]
fn rows(app: AppHandle, from: usize, to: usize) -> Answer<Rows> {
    look(&app, |session| rows_of(session, from..to))
}

#[derive(Deserialize)]
struct AskedExport {
    what: Scope,
    format: TableFormat,
}

/// `None` si se cancela el diálogo. Los avisos dicen también los separadores.
#[tauri::command(async)]
fn export_table(app: AppHandle, asked: AskedExport) -> Answer<Option<Vec<Notice>>> {
    let shown = look(&app, |session| session.table())?;
    if shown.state != TableState::Current {
        return Err(refused(textos::NOTHING_TO_EXPORT));
    }
    if shown.compared.is_some() {
        return Err(refused(textos::NO_COMPARISON_EXPORT));
    }
    let (kind, extension) = match asked.format {
        TableFormat::Csv => (textos::CSV_KIND, "csv"),
        TableFormat::Tsv => (textos::TSV_KIND, "tsv"),
        TableFormat::Html => (textos::HTML_KIND, "html"),
    };
    let label = shown.label.unwrap_or_default();
    let proposed = safe_name(&label, textos::DEFAULT_TABLE_NAME, extension);
    let Some(path) = pick_new(&app, kind, &proposed)? else {
        return Ok(None);
    };
    let system = system_separators();
    let said = match asked.format {
        TableFormat::Csv => {
            let layout = csv_layout(&system);
            // Si no se pueden combinar, lo dice la sesión.
            (!layout.replaced).then(|| textos::csv_separators(layout.delimiter, layout.decimal))
        }
        TableFormat::Tsv => Some(textos::TSV_SEPARATORS.to_owned()),
        TableFormat::Html => None,
    };
    let request = TableExport {
        what: asked.what,
        format: asked.format,
        // El diálogo ya ha preguntado.
        overwrite: true,
        separators: Some(system),
    };
    let mut notices = look(&app, |session| session.export_table(path, request))??;
    notices.extend(said);
    Ok(Some(notices))
}

fn memory<T>(app: &AppHandle, work: impl FnOnce(&mut Memory) -> T) -> T {
    let state = app.state::<App>();
    let mut held = state.memory.lock().unwrap_or_else(|it| it.into_inner());
    work(&mut held)
}

/// Lo elegido para importar, para enseñarlo.
#[derive(Serialize)]
struct Sources {
    archivos: usize,
    nombre: String,
    carpeta: bool,
}

fn short_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

fn remember_sources(app: &AppHandle, paths: Vec<PathBuf>, folder: bool) -> Sources {
    let mut names: Vec<String> = paths.iter().take(3).map(|it| short_name(it)).collect();
    if paths.len() > names.len() {
        names.push("…".to_owned());
    }
    let chosen = Sources {
        archivos: paths.len(),
        nombre: names.join(", "),
        carpeta: folder,
    };
    memory(app, |memory| memory.sources = paths);
    chosen
}

#[tauri::command(async)]
fn pick_import_files(app: AppHandle) -> Answer<Option<Sources>> {
    let chosen = dialog(&app)
        .add_filter(textos::TEXT_FILES, &["txt"])
        .add_filter(textos::ALL_FILES, &["*"])
        .blocking_pick_files();
    let Some(chosen) = chosen else {
        return Ok(None);
    };
    let paths = chosen.into_iter().map(|path| picked(Some(path)));
    let paths: Answer<Vec<_>> = paths.collect();
    let paths = paths?.into_iter().flatten().collect();
    Ok(Some(remember_sources(&app, paths, false)))
}

#[tauri::command(async)]
fn pick_import_folder(app: AppHandle) -> Answer<Option<Sources>> {
    let folder = picked(dialog(&app).blocking_pick_folder())?;
    Ok(folder.map(|folder| remember_sources(&app, vec![folder], true)))
}

/// El archivo del proyecto en que importar: uno nuevo o uno que ya existe.
#[tauri::command(async)]
fn pick_import_project(app: AppHandle, existing: bool) -> Answer<Option<String>> {
    let path = match existing {
        true => pick(&app, textos::PROJECT_KIND, &["zka"])?,
        false => pick_new(&app, textos::PROJECT_KIND, textos::NEW_PROJECT_NAME)?,
    };
    Ok(path.map(|path| {
        let name = short_name(&path);
        memory(&app, |memory| match existing {
            true => memory.existing = Some(path),
            false => memory.new_project = Some(path),
        });
        name
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Destination {
    Open,
    New,
    Existing,
}

/// Los corpus del proyecto que ya existe elegido, para añadir a uno.
#[tauri::command(async)]
fn import_corpora(app: AppHandle) -> Answer<Vec<Target>> {
    let path = memory(&app, |memory| memory.existing.clone())
        .ok_or_else(|| refused(textos::NO_PROJECT_CHOSEN))?;
    look(&app, |session| session.import_corpora(&path))?
        .inspect_err(|problem| noted(&app, problem, &path))
}

/// Lo que pide la página: todo menos las rutas.
#[derive(Deserialize)]
struct ImportForm {
    destination: Destination,
    migrate: bool,
    unit: Unit,
    into: ImportInto,
    encoding: String,
    replace_invalid: bool,
}

#[tauri::command(async)]
fn import_start(app: AppHandle, request: ImportForm) -> Answer<()> {
    let (sources, project, path) = memory(&app, |memory| {
        let (project, path) = match request.destination {
            Destination::Open => (Some(ImportProject::Open), memory.open().map(Path::to_owned)),
            Destination::New => {
                let path = memory.new_project.clone();
                (path.clone().map(ImportProject::New), path)
            }
            Destination::Existing => {
                let path = memory.existing.clone();
                (path.clone().map(ImportProject::Existing), path)
            }
        };
        (memory.sources.clone(), project, path)
    });
    let project = project.ok_or_else(|| refused(textos::NO_PROJECT_CHOSEN))?;
    let request = ImportRequest {
        project,
        migrate: request.migrate,
        sources,
        unit: Some(request.unit),
        into: request.into,
        encoding: request.encoding,
        replace_invalid: request.replace_invalid,
    };
    change(&app, |session| session.import(request)).inspect_err(|problem| {
        if let Some(path) = &path {
            noted(&app, problem, path);
        }
    })?;
    memory(&app, |memory| memory.started(path));
    app.state::<App>().importing.store(true, Ordering::SeqCst);
    Ok(())
}

/// El proyecto al que ha pasado la ventana al acabar de importar.
#[derive(Clone, Serialize)]
struct Moved {
    path: String,
    targets: Vec<Target>,
    chosen: Target,
}

#[derive(Serialize)]
struct Progress {
    #[serde(flatten)]
    progress: ImportProgress,
    project: Option<Moved>,
}

#[tauri::command(async)]
fn import_progress(app: AppHandle) -> Answer<Progress> {
    let progress = look(&app, Session::import_progress)?;
    let running = matches!(progress.state, ImportState::Reading | ImportState::Writing);
    app.state::<App>()
        .importing
        .store(running, Ordering::SeqCst);
    let mut moved = None;
    if let (ImportState::Done, Some(chosen)) = (progress.state, &progress.target) {
        if let Some(path) = memory(&app, Memory::finished) {
            // La sesión ya ha pasado a él; se vuelve a abrir para saber sus
            // textos, y se deja elegido el nuevo.
            let opened = project(&app, path)?;
            look(&app, |session| session.choose(Some(chosen.clone())))?;
            moved = Some(Moved {
                path: opened.path,
                targets: opened.targets,
                chosen: chosen.clone(),
            });
        }
    }
    Ok(Progress {
        progress,
        project: moved,
    })
}

/// Cancela y espera a que acabe, sin retener la sesión; `true` si ya se había
/// guardado.
#[tauri::command(async)]
fn stop_import(app: AppHandle) -> Answer<bool> {
    look(&app, Session::cancel_import)?;
    while look(&app, |session| session.import_running())? {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    app.state::<App>().importing.store(false, Ordering::SeqCst);
    look(&app, |session| session.import_saved())
}

#[tauri::command(async)]
fn cancel_import(app: AppHandle) -> Answer<bool> {
    look(&app, Session::cancel_import)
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
            .map_err(|_| refused(textos::CANNOT_CLOSE))?;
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
        ready,
        svg_load,
        explore,
        table,
        rows,
        export_table,
        pick_import_files,
        pick_import_folder,
        pick_import_project,
        import_start,
        import_progress,
        cancel_import,
        recover_project,
        stop_import,
        import_corpora
    ]
}
