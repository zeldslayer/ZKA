//! Las órdenes de la ventana. Todas son `async`, así que ninguna corre en su
//! hilo. La ventana no da rutas: salen del diálogo o de lo último usado.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Window};
use tauri_plugin_dialog::{DialogExt, FilePath};
use zka_editor::{
    csv_layout, system_separators, Checked, Choice, Chooser, Draft, Edit, Export, FingerView, Font,
    ImportForm, ImportProgress, ImportState, KeyDetail, Level, LoadScope, Notice, Offer, Options,
    Origin, Pick, Problem, ProblemKind, ProfileSheet, Profiles, Results, Scope, Session, Table,
    TableExport, TableFormat, TableRequest, TableRow, TableState, Target, View,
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
    let dirty = session.view(None, Level::Plain, LoadScope::All).dirty;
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
    fingers: Vec<FingerView>,
    font: Font,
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
        fingers: zka_editor::fingers(),
        font: session.font(),
        recovery: session.recovery(),
    })
}

#[tauri::command(async)]
fn set_font(app: AppHandle, font: Font) -> Answer<()> {
    look(&app, |session| session.set_font(font))
}

fn level_named(name: &str) -> Level {
    Level::from_name(name).unwrap_or(Level::Plain)
}

#[tauri::command(async)]
fn view(app: AppHandle, layer: Option<String>, level: String, scope: LoadScope) -> Answer<View> {
    look(&app, |session| {
        session.view(layer.as_deref(), level_named(&level), scope)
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

/// Lo que enseña «Nuevo teclado…». Sin elección, parte de la última.
#[tauri::command(async)]
fn chooser(
    app: AppHandle,
    choice: Option<Choice>,
    pick: Option<Pick>,
    search: String,
) -> Answer<Chooser> {
    let from = match choice {
        Some(choice) => Some(choice),
        None => look(&app, |session| session.recent().choice)?,
    };
    // Fuera de la sesión: el dibujo no espera a nada ni hace esperar.
    Ok(zka_editor::chooser(from.as_ref(), pick.as_ref(), &search))
}

/// Lo elegido para el teclado abierto, para «Cambiar de teclado».
#[tauri::command(async)]
fn current_choice(app: AppHandle) -> Answer<Option<Choice>> {
    look(&app, |session| session.current_choice())
}

#[tauri::command(async)]
fn new_keyboard(app: AppHandle, choice: Choice) -> Answer<Vec<Notice>> {
    change(&app, |session| session.create(&choice))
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
    let name = look(app, |session| {
        session.view(None, Level::Plain, LoadScope::All).name
    })?;
    Ok(keyboard_file(&name, textos::DEFAULT_NAME, extension))
}

/// El archivo de un teclado: sus palabras y cifras, sin los signos.
fn keyboard_file(name: &str, otherwise: &str, extension: &str) -> String {
    let kept = |c: char| c.is_alphanumeric() || "-_".contains(c);
    let words: Vec<&str> = name.split(|c| !kept(c)).filter(|w| !w.is_empty()).collect();
    safe_name(&words.join(" "), otherwise, extension)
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
        Export::Svg { .. } | Export::LoadSvg { .. } | Export::EffortSvg { .. } => {
            (textos::SVG_KIND, "svg")
        }
        Export::Png(_) => (textos::PNG_KIND, "png"),
    };
    // Sin las cifras al día se dice antes de pedir dónde.
    if let Export::LoadSvg { layer, level } = &what {
        look(&app, |session| session.svg_load(layer.as_deref(), *level))??;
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
fn profiles(app: AppHandle) -> Answer<Profiles> {
    look(&app, |session| session.profiles())
}

#[tauri::command(async)]
fn use_profile(app: AppHandle, name: String) -> Answer<()> {
    look(&app, |session| session.use_profile(&name))?
}

#[tauri::command(async)]
fn profile_sheet(app: AppHandle, id: String) -> Answer<ProfileSheet> {
    look(&app, |session| session.profile_sheet(&id))?
}

#[tauri::command(async)]
fn check_profile(app: AppHandle, id: String, draft: Draft) -> Answer<Checked> {
    look(&app, |session| session.check_profile(&id, &draft))?
}

#[tauri::command(async)]
fn save_profile(app: AppHandle, id: String, draft: Draft, seen: Option<Draft>) -> Answer<()> {
    look(&app, |session| match &seen {
        Some(seen) => session.save_profile_since(&id, &draft, seen),
        None => session.save_profile(&id, &draft),
    })?
}

#[tauri::command(async)]
fn reread_profile(app: AppHandle) -> Answer<Vec<Notice>> {
    look(&app, |session| session.reread_profile())
}

#[tauri::command(async)]
fn copy_profile(app: AppHandle, id: String, name: String) -> Answer<String> {
    look(&app, |session| session.copy_profile(&id, &name))?
}

#[tauri::command(async)]
fn rename_profile(app: AppHandle, id: String, name: String) -> Answer<String> {
    look(&app, |session| session.rename_profile(&id, &name))?
}

#[tauri::command(async)]
fn reset_profile(app: AppHandle, id: String) -> Answer<()> {
    look(&app, |session| session.reset_profile(&id))?
}

#[tauri::command(async)]
fn delete_profile(app: AppHandle, id: String) -> Answer<Vec<Notice>> {
    look(&app, |session| session.delete_profile(&id))?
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
fn svg_effort(app: AppHandle, layer: Option<String>) -> Answer<String> {
    look(&app, |session| session.svg_effort(layer.as_deref()))?
}

#[tauri::command(async)]
fn svg_load(app: AppHandle, layer: Option<String>, level: Option<String>) -> Answer<String> {
    let level = level.as_deref().map(level_named);
    look(&app, |session| session.svg_load(layer.as_deref(), level))?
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
    /// El número de la elección.
    id: u64,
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
    let archivos = paths.len();
    Sources {
        id: memory(app, |memory| memory.choices.keep(paths)),
        archivos,
        nombre: names.join(", "),
        carpeta: folder,
    }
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

/// Un proyecto elegido: su número y su nombre.
#[derive(Serialize)]
struct Chosen {
    id: u64,
    nombre: String,
}

/// El archivo del proyecto en que importar: uno nuevo o uno que ya existe.
#[tauri::command(async)]
fn pick_import_project(app: AppHandle, existing: bool) -> Answer<Option<Chosen>> {
    let path = match existing {
        true => pick(&app, textos::PROJECT_KIND, &["zka"])?,
        false => pick_new(&app, textos::PROJECT_KIND, textos::NEW_PROJECT_NAME)?,
    };
    Ok(path.map(|path| Chosen {
        nombre: short_name(&path),
        id: memory(&app, |memory| memory.choices.keep(vec![path])),
    }))
}

/// La ruta del proyecto elegido con ese número.
fn chosen_file(app: &AppHandle, number: u64) -> Answer<PathBuf> {
    memory(app, |memory| {
        memory.choices.file(number).map(Path::to_owned)
    })
}

/// Los corpus del proyecto que ya existe elegido, para añadir a uno.
#[tauri::command(async)]
fn import_corpora(app: AppHandle, project: u64) -> Answer<Vec<Target>> {
    let path = chosen_file(&app, project)?;
    look(&app, |session| session.import_corpora(&path))?
        .inspect_err(|problem| noted(&app, problem, &path))
}

/// Contesta el número del proyecto en que se importa.
#[tauri::command(async)]
fn import_start(app: AppHandle, request: ImportForm) -> Answer<u64> {
    let (request, number) = memory(&app, |memory| {
        let open = memory.open().map(Path::to_owned);
        memory.choices.request(request, open.as_deref())
    })?;
    let path = chosen_file(&app, number)?;
    change(&app, |session| session.import(request))
        .inspect_err(|problem| noted(&app, problem, &path))?;
    app.state::<App>().importing.store(true, Ordering::SeqCst);
    Ok(number)
}

#[tauri::command(async)]
fn import_progress(app: AppHandle) -> Answer<ImportProgress> {
    let progress = look(&app, Session::import_progress)?;
    let running = matches!(progress.state, ImportState::Reading | ImportState::Writing);
    app.state::<App>()
        .importing
        .store(running, Ordering::SeqCst);
    if let Some(moved) = &progress.project {
        memory(&app, |memory| memory.opened(moved.file.clone()));
    }
    Ok(progress)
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
        chooser,
        new_keyboard,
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
        profiles,
        use_profile,
        reread_profile,
        profile_sheet,
        check_profile,
        save_profile,
        copy_profile,
        rename_profile,
        reset_profile,
        delete_profile,
        show_all,
        recover,
        discard_recovery,
        quit,
        close_ack,
        ready,
        svg_load,
        svg_effort,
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
        import_corpora,
        set_font,
        current_choice
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Encargo U13-C, revisión 10.
    #[test]
    fn the_proposed_file_name_has_no_signs() {
        for (name, proposed) in [
            (
                "ISO · 100 % · Dvorak latinoamericano",
                "ISO 100 Dvorak latinoamericano.json",
            ),
            ("ErgoDox · Maltron (inglés)", "ErgoDox Maltron inglés.json"),
            ("Cuadrícula 4 × 12", "Cuadrícula 4 12.json"),
            ("mi-teclado_2", "mi-teclado_2.json"),
            ("···", "teclado.json"),
        ] {
            assert_eq!(keyboard_file(name, "teclado", "json"), proposed);
        }
    }
}
