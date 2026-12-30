//! La sesión de edición de la ventana: el teclado abierto, su historia, lo
//! guardado, los archivos y el cálculo. No conoce la ventana.

use std::ops::Range;
use std::path::PathBuf;

use zka_core::effort;
use zka_core::evaluation::Analysis;
use zka_core::keyboard::{svg, Keyboard, KeyboardError, Legend, Preset, Recipe, Slot, MAX_BYTES};
use zka_core::presentation::keyboard_error;

use compute::{Computer, Request};
use explorer::Explorer;
use importer::Importer;
use open::Saved;
use recovery::{Copy, Keeper};
use view::loads;

mod choices;
mod chooser;
mod compute;
mod edit;
mod explorer;
mod export;
mod files;
mod importer;
mod open;
mod preferences;
mod problem;
mod profiles;
mod project;
mod recovery;
mod repeats;
mod results;
mod separators;
mod table_export;
mod view;
mod words;

pub use choices::{Choices, Destination, ImportForm};
pub use chooser::{chooser, Choice, Chooser, OptionGroup, OptionView, Pick, PickKind, Preview};
pub use edit::Edit;
pub use explorer::{Column, Table, TableRequest, TableRow, TableState};
pub use export::Export;
pub use importer::{
    ImportInto, ImportProgress, ImportProject, ImportRequest, ImportState, Moved, Unit,
};
pub use open::{presets, Origin, PresetChoice};
pub use preferences::Font;
pub use problem::{Problem, ProblemKind};
pub use profiles::{Checked, Draft, ProfileChoice, ProfileSheet, Profiles};
pub use project::{Target, TargetKind};
pub use recovery::Recent;
pub use repeats::{KeyRepeat, Place, Repeat};
pub use results::{Figure, Load, Options, Results, SectionView, State};
pub use separators::{csv_layout, system_separators, CsvLayout, Separators};
pub use table_export::{Scope, TableExport, TableFormat};
pub use view::{
    fingers, FingerView, KeyDetail, KeyView, LegendKind, LevelDetail, LevelOrigin, LoadScope, View,
};
pub use zka_core::effort::data_folder;
pub use zka_core::keyboard::{Finger, Function, Level};

/// Algo que conviene saber de lo que se ha hecho.
pub type Notice = String;

/// El teclado abierto.
struct Document {
    keyboard: Keyboard,
    /// Lo último guardado o, si nada, lo que se abrió.
    saved: Keyboard,
    past: Vec<Keyboard>,
    future: Vec<Keyboard>,
    file: Option<Saved>,
    /// El KLE del que se importó.
    source: Option<PathBuf>,
}

impl Document {
    fn new(keyboard: Keyboard, file: Option<Saved>, source: Option<PathBuf>) -> Self {
        Self {
            saved: keyboard.clone(),
            keyboard,
            past: Vec::new(),
            future: Vec::new(),
            file,
            source,
        }
    }
}

/// Lo que quedó sin guardar en sesiones que ya no están.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Offer {
    /// Las copias que se pueden recuperar, la más reciente primero.
    pub copies: Vec<Recovery>,
    /// Lo que hay que decir de las que no se pueden leer.
    pub unreadable: Vec<String>,
}

/// Una copia que se ofrece recuperar.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Recovery {
    /// Con qué pedirla.
    pub id: String,
    /// Cuándo se escribió, en milisegundos desde 1970.
    pub modified: u64,
    /// El nombre del teclado.
    pub name: String,
    /// Su archivo, si tenía.
    pub path: Option<String>,
}

/// Todo lo que necesita la ventana.
pub struct Session {
    home: PathBuf,
    document: Option<Document>,
    project: Option<PathBuf>,
    /// Cuántos proyectos se han abierto.
    opened: u64,
    target: Option<Target>,
    options: Options,
    /// El perfil de esfuerzo en uso.
    profile: effort::Profile,
    /// Lo que hay que decir del perfil: que el recordado ya no está o que el
    /// elegido no se pudo recordar.
    unsaved_profile: Option<String>,
    computer: Computer,
    explorer: Explorer,
    /// Lo último pedido al explorador, que se repite si cambia el texto.
    asked: Option<TableRequest>,
    importer: Importer,
    keeper: Keeper,
    /// Las copias que se han ofrecido recuperar.
    offered: Vec<String>,
    /// Lo que hay que decir si la letra elegida no se pudo guardar.
    unsaved_font: Option<String>,
}

impl Session {
    /// Una sesión sin nada abierto. `home` es la carpeta del programa.
    pub fn new(home: PathBuf) -> Self {
        let (profile, unsaved_profile) = profiles::remembered(&home);
        Self {
            keeper: Keeper::new(home.clone()),
            offered: Vec::new(),
            unsaved_font: None,
            home,
            document: None,
            project: None,
            opened: 0,
            target: None,
            options: Options::default(),
            profile,
            unsaved_profile,
            computer: Computer::new(),
            explorer: Explorer::new(),
            asked: None,
            importer: Importer::default(),
        }
    }

    /// Abre un teclado en lugar del que hubiera, con sus cambios sin guardar:
    /// preguntar antes es cosa de la ventana.
    pub fn open(&mut self, origin: Origin) -> Result<Vec<Notice>, Problem> {
        let file = match &origin {
            Origin::File(path) => Some(path.clone()),
            Origin::Preset { .. } => None,
        };
        let opened = open::open(origin)?;
        if let Some(path) = file {
            let path = std::path::absolute(&path).unwrap_or(path);
            recovery::remember(&self.home, |recent| recent.keyboard = Some(path));
        }
        Ok(self.hold(opened))
    }

    /// Pone lo abierto en lugar de lo que hubiera.
    fn hold(&mut self, opened: open::Opened) -> Vec<Notice> {
        self.keeper.clear();
        self.document = Some(Document::new(opened.keyboard, opened.file, opened.source));
        self.computer.forget();
        self.recompute();
        opened.notices
    }

    /// Crea el teclado de una elección, lo abre como [`Session::open`] y
    /// recuerda la elección.
    pub fn create(&mut self, choice: &Choice) -> Result<Vec<Notice>, Problem> {
        let recipe =
            chooser::recipe(choice).ok_or_else(|| Problem::refused("esa combinación no existe"))?;
        let notices = self.open_new(&recipe)?;
        recovery::remember(&self.home, |recent| recent.choice = Some(choice.clone()));
        Ok(notices)
    }

    /// La forma, el tamaño y la distribución del teclado abierto; `None` si no
    /// hay ninguno o su forma no es de las de fábrica.
    pub fn current_choice(&self) -> Option<Choice> {
        chooser::of_keyboard(&self.document.as_ref()?.keyboard)
    }

    /// El teclado que hay a la vista la primera vez: el ISO de fábrica.
    pub fn start(&mut self) {
        // Siempre se construye.
        let _ = self.open_new(&Recipe::of(Preset::Iso));
    }

    /// El teclado de una receta, con el nombre de lo elegido.
    fn open_new(&mut self, recipe: &Recipe) -> Result<Vec<Notice>, Problem> {
        let mut opened = open::open(Origin::Preset {
            preset: recipe.shape,
            size: recipe.size,
            letters: recipe.letters,
            fingering: recipe.fingering,
        })?;
        let named = opened.keyboard.rename(&chooser::name(recipe));
        named.map_err(|error| Problem::refused(keyboard_error(&error, words::LANG)))?;
        Ok(self.hold(opened))
    }

    /// Guarda en su archivo. Si cambió por fuera, solo con `over_changes`.
    pub fn save(&mut self, over_changes: bool) -> Result<(), Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        let Some(file) = &document.file else {
            return Err(Problem::new(
                ProblemKind::NeedsPath,
                "el teclado no tiene archivo todavía: hay que elegir dónde guardarlo",
            ));
        };
        if !over_changes {
            let shown = files::shown(&file.path);
            let (kind, what) = match files::read(&file.path, MAX_BYTES) {
                Ok(now) if now == file.disk => (None, ""),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    (Some(ProblemKind::Missing), "el archivo ya no existe")
                }
                _ => (
                    Some(ProblemKind::Changed),
                    "el archivo ha cambiado desde que se abrió",
                ),
            };
            if let Some(kind) = kind {
                return Err(Problem::new(kind, format!("{what}: {shown}")));
            }
        }
        self.write(file.path.clone(), true)
    }

    /// Guarda en `path`, que desde ahora es su archivo.
    pub fn save_as(&mut self, path: PathBuf, overwrite: bool) -> Result<(), Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        if document
            .source
            .as_ref()
            .is_some_and(|source| files::same_file(source, &path))
        {
            return Err(Problem::refused(format!(
                "el destino es el archivo de KLE que se importó: {}",
                files::shown(&path)
            )));
        }
        self.write(path, overwrite)
    }

    /// Abre un proyecto para leer sus textos; hay que elegir uno después.
    pub fn open_project(&mut self, path: PathBuf) -> Result<Vec<Target>, Problem> {
        let targets = project::targets(&path)?;
        let whole = std::path::absolute(&path).unwrap_or_else(|_| path.clone());
        recovery::remember(&self.home, |recent| recent.project = Some(whole));
        self.project = Some(path);
        self.opened += 1;
        self.target = None;
        self.not_compared();
        self.computer.stop();
        self.explorer.stop();
        Ok(targets)
    }

    /// Deshace lo que quedó a medias en ese proyecto: solo cuando quien usa la
    /// ventana lo acepta.
    pub fn recover_project(&mut self, path: &std::path::Path) -> Result<(), Problem> {
        project::recover(path)
    }

    /// Cierra el proyecto.
    pub fn close_project(&mut self) {
        self.project = None;
        self.target = None;
        self.computer.stop();
        self.explorer.stop();
    }

    /// Con qué texto calcular.
    pub fn choose(&mut self, target: Option<Target>) {
        self.target = target.map(|target| Target::new(target.kind, &target.name, target.version));
        if self.target.is_none() {
            self.computer.stop();
            self.explorer.stop();
        }
        // Un texto no se compara consigo mismo.
        if let Some(asked) = &mut self.asked {
            if asked.compare.is_some() && asked.compare == self.target {
                asked.compare = None;
            }
        }
        self.recompute();
        self.reexplore();
    }

    /// Importa en otro hilo. Lo que se puede saber sin leer los textos se
    /// comprueba antes, y no se escribe nada hasta el final.
    pub fn import(&mut self, request: ImportRequest) -> Result<(), Problem> {
        self.importer.busy()?;
        let job = importer::check(request, self.project.as_deref(), self.opened)?;
        self.importer.start(job)
    }

    /// El archivo del proyecto abierto.
    pub fn project_file(&self) -> Option<&std::path::Path> {
        self.project.as_deref()
    }

    /// Los corpus de un proyecto que no es el abierto, para añadir a uno.
    pub fn import_corpora(&self, path: &std::path::Path) -> Result<Vec<Target>, Problem> {
        importer::corpora(path)
    }

    /// Cómo va la importación. Al acabar bien, la sesión pasa a ese proyecto y
    /// elige el texto nuevo, salvo que entretanto se haya abierto otro o que ya
    /// no se pueda leer: entonces sigue donde estaba y lo dice.
    pub fn import_progress(&mut self) -> ImportProgress {
        let (mut progress, done) = self.importer.progress_and_result();
        let Some(done) = done else {
            return progress;
        };
        if done.opened != self.opened {
            return progress;
        }
        let targets = match project::targets(&done.project) {
            Ok(targets) => targets,
            Err(problem) => {
                let what = "lo importado está guardado, pero no se ha podido abrir su proyecto";
                progress
                    .warnings
                    .push(format!("{what}: {}", problem.message));
                return progress;
            }
        };
        let whole = std::path::absolute(&done.project);
        let whole = whole.unwrap_or_else(|_| done.project.clone());
        recovery::remember(&self.home, |recent| recent.project = Some(whole));
        if self.project.as_ref() != Some(&done.project) {
            self.not_compared();
        }
        progress.project = Some(Moved {
            path: done.project.display().to_string(),
            file: done.project.clone(),
            targets,
            chosen: done.target.clone(),
        });
        self.project = Some(done.project);
        self.opened += 1;
        self.computer.stop();
        self.explorer.stop();
        self.choose(Some(done.target));
        progress
    }

    /// Cancela la importación; `false` si no hay o ya se está guardando. Desde
    /// que dice que sí, el proyecto no se toca.
    pub fn cancel_import(&mut self) -> bool {
        self.importer.cancel()
    }

    /// Queda una importación sin acabar, aunque se haya cancelado.
    pub fn import_running(&self) -> bool {
        self.importer.busy().is_err()
    }

    /// Lo importado se ha guardado.
    pub fn import_saved(&self) -> bool {
        self.importer.progress().state == ImportState::Done
    }

    /// El texto con que se comparaba era de otro proyecto.
    fn not_compared(&mut self) {
        if let Some(asked) = &mut self.asked {
            asked.compare = None;
        }
    }

    /// Pide la tabla de patrones del texto elegido; las filas se piden después.
    pub fn explore(&mut self, mut request: TableRequest) {
        // Como el elegido: si es el mismo texto, se carga una vez.
        let named = |it: Target| Target::new(it.kind, &it.name, it.version);
        request.compare = request.compare.map(named);
        self.asked = Some(request);
        self.reexplore();
    }

    /// En qué está la tabla de lo último pedido.
    pub fn table(&self) -> Table {
        let without = |state| Table {
            state,
            ..Table::default()
        };
        match (&self.project, &self.target) {
            (None, _) => without(TableState::NoProject),
            (_, None) => without(TableState::NoText),
            _ => self.explorer.table(),
        }
    }

    /// Las filas de ese tramo del resultado que hay.
    pub fn rows(&self, range: Range<usize>) -> Vec<TableRow> {
        self.explorer.rows(range)
    }

    /// Escribe en `path` lo que se ve en el explorador, o todo, como
    /// `zka stats export`, y dice lo que hay que saber.
    pub fn export_table(&self, path: PathBuf, asked: TableExport) -> Result<Vec<Notice>, Problem> {
        let job = self.explorer.current();
        let job = job.ok_or_else(|| Problem::refused("sin cifras al día no se exporta"))?;
        let document = self.document.as_ref();
        let open = document.into_iter().flat_map(|document| {
            let file = document.file.as_ref().map(|file| file.path.clone());
            file.into_iter().chain(document.source.clone())
        });
        let open: Vec<PathBuf> = open.collect();
        table_export::export(&job, &asked, &path, &open)
    }

    fn reexplore(&self) {
        let (Some(project), Some(target), Some(request)) =
            (&self.project, &self.target, &self.asked)
        else {
            return;
        };
        self.explorer.ask(explorer::Job {
            project: project.clone(),
            opened: self.opened,
            target: target.clone(),
            request: request.clone(),
        });
    }

    /// Cambia las opciones del cálculo.
    pub fn set_options(&mut self, options: Options) {
        self.options = options;
        self.recompute();
    }

    /// Si la ventana tiene abierto «Ver todas»: solo entonces se calculan las
    /// secciones, después de las cifras.
    pub fn show_all(&mut self, show_all: bool) {
        self.computer.show_all(show_all);
    }

    /// Llama a `told`, desde otro hilo, cuando llegan cifras y, si se han
    /// pedido, otra vez cuando llegan las secciones.
    pub fn set_on_change(&mut self, told: Box<dyn Fn() + Send>) {
        // También cuando la copia de recuperación deja de poder escribirse.
        let told = std::sync::Arc::new(std::sync::Mutex::new(told));
        let tell = move || {
            let told = told.clone();
            Box::new(move || (told.lock().unwrap_or_else(|it| it.into_inner()))())
        };
        self.computer.on_change(tell());
        self.explorer.on_change(tell());
        self.importer.on_change(tell());
        self.keeper.on_change(tell());
    }

    /// Espera a que termine todo lo pedido.
    pub fn wait(&self) {
        self.importer.wait();
        self.computer.wait();
        self.explorer.wait();
    }

    /// Los cuatro niveles de una tecla en una capa, su dedo y sus repetidos.
    pub fn key(&self, id: &str, layer: Option<&str>) -> Result<KeyDetail, Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        let keyboard = &document.keyboard;
        let key = keyboard.position(id).map(|at| &keyboard.keys()[at]);
        let key = key.ok_or_else(|| {
            let unknown = KeyboardError::UnknownKey(id.to_owned());
            Problem::refused(keyboard_error(&unknown, words::LANG))
        })?;
        let repeated = self.repeats(document);
        let layer = edit::layer_of(layer);
        Ok(view::key_detail(keyboard, key, layer, &repeated))
    }

    fn repeats(&self, document: &Document) -> Vec<Repeat> {
        let found = self.computer.snapshot();
        // Cuál se usa solo se dice con el análisis de este teclado.
        let current = !found.waiting && found.error.is_none();
        let analysis = found.figures.as_ref().filter(|_| current);
        let keyboard = &document.keyboard;
        repeats::repeats(keyboard, |grapheme| {
            used_key(keyboard, &analysis?.1, grapheme)
        })
    }

    /// Las cifras que haya, sin esperar.
    pub fn results(&self) -> Results {
        let without = |state| Results {
            state,
            ..Results::default()
        };
        if self.project.is_none() {
            return without(State::NoProject);
        }
        if self.target.is_none() || self.document.is_none() {
            return without(State::NoText);
        }
        let found = self.computer.snapshot();
        let state = match (found.waiting, &found.error) {
            (true, _) => State::Computing,
            (false, Some(_)) => State::Error,
            (false, None) => State::Current,
        };
        let mut results = Results {
            state,
            message: found.error,
            ..Results::default()
        };
        if let Some((figures, _)) = found.figures {
            results.label = Some(figures.label.clone());
            results.main = figures.main.clone();
            results.fingers = figures.fingers.clone();
            results.hands = figures.hands.clone();
            results.warning = figures.warning.clone();
        }
        if let Some(sections) = found.sections {
            results.sections = sections.to_vec();
            results.sections_current = found.sections_current;
        }
        results
    }

    /// Cierra el teclado sin guardar: sus cambios no se recuperan.
    pub fn close(&mut self) {
        self.document = None;
        self.keeper.clear();
        self.computer.forget();
    }

    /// Lo que no se ha podido escribir en la carpeta del programa.
    fn warning(&self) -> Option<String> {
        let said = [
            self.keeper.failed(),
            self.unsaved_font.clone(),
            self.unsaved_profile.clone(),
        ];
        let said: Vec<String> = said.into_iter().flatten().collect();
        (!said.is_empty()).then(|| said.join(" "))
    }

    /// La letra elegida.
    pub fn font(&self) -> Font {
        preferences::font(&self.home)
    }

    /// Elige la letra y la recuerda.
    pub fn set_font(&mut self, font: Font) {
        self.unsaved_font = preferences::set_font(&self.home, font);
    }

    /// Lo último usado.
    pub fn recent(&self) -> Recent {
        recovery::recent(&self.home)
    }

    /// Olvida lo último usado y borra las copias que nadie está usando.
    pub fn forget_recent(&mut self) {
        recovery::forget(&self.home);
        self.keeper.forget();
        self.offered.clear();
    }

    /// Lo que quedó sin guardar en sesiones que ya no están.
    pub fn recovery(&mut self) -> Offer {
        let mut offer = Offer::default();
        self.offered.clear();
        let (orphans, mut unreadable) = self.keeper.orphans();
        for orphan in orphans {
            let Ok(keyboard) = Keyboard::from_json(orphan.copy.keyboard.as_bytes()) else {
                unreadable.push(orphan.path());
                continue;
            };
            if same_as_its_file(&orphan.copy, &keyboard) {
                orphan.remove();
                continue;
            }
            let since = orphan.modified.duration_since(std::time::UNIX_EPOCH);
            self.offered.push(orphan.id.clone());
            offer.copies.push(Recovery {
                id: orphan.id.clone(),
                modified: since.map_or(0, |since| since.as_millis() as u64),
                name: keyboard.name().to_owned(),
                path: orphan
                    .copy
                    .file
                    .as_ref()
                    .map(|(path, _)| files::shown(path)),
            });
        }
        offer.unreadable = unreadable
            .iter()
            .map(|path| {
                format!(
                    "no se puede leer una copia de recuperación: {}",
                    files::shown(path)
                )
            })
            .collect();
        offer
    }

    /// Una de las que se ofrecieron.
    fn taken(&mut self, id: &str) -> Option<recovery::Orphan> {
        let at = self.offered.iter().position(|offered| offered == id)?;
        let orphan = self.keeper.orphan(id)?.ok()?;
        self.offered.remove(at);
        Some(orphan)
    }

    /// Abre la copia `id` de las que se ofrecieron, con sus cambios sin guardar.
    pub fn recover(&mut self, id: &str) -> Result<(), Problem> {
        let orphan = self
            .taken(id)
            .ok_or_else(|| Problem::refused("no hay nada que recuperar"))?;
        let read = |written: &str| {
            Keyboard::from_json(written.as_bytes()).map_err(|error| {
                let what = zka_core::presentation::read_error(&error, words::LANG);
                Problem::refused(format!("la copia de recuperación no se lee: {what}"))
            })
        };
        let file = orphan.copy.file.as_ref().map(|(path, disk)| Saved {
            path: path.clone(),
            disk: disk.clone().into_bytes(),
        });
        let mut document = Document::new(
            read(&orphan.copy.keyboard)?,
            file,
            orphan.copy.source.clone(),
        );
        document.saved = read(&orphan.copy.saved)?;
        self.document = Some(document);
        // Sin esperar al turno: la de antes se borra ya.
        self.keeper.clear();
        self.computer.forget();
        self.changed();
        // La de antes solo sobra cuando la nueva está escrita.
        if self.keeper.failed().is_none() {
            orphan.remove();
        }
        Ok(())
    }

    /// Borra la copia `id`, si es de las que se ofrecieron.
    pub fn discard_recovery(&mut self, id: &str) {
        if let Some(orphan) = self.taken(id) {
            orphan.remove();
        }
    }

    /// El teclado ha cambiado.
    fn changed(&mut self) {
        if let Some(document) = &self.document {
            if document.keyboard == document.saved {
                self.keeper.clear();
            } else {
                let file = document.file.as_ref().map(|file| {
                    let disk = String::from_utf8_lossy(&file.disk).into_owned();
                    (file.path.clone(), disk)
                });
                self.keeper.keep(Copy::new(
                    document.keyboard.to_json(),
                    document.saved.to_json(),
                    file,
                    document.source.clone(),
                ));
            }
        }
        self.recompute();
    }

    fn recompute(&mut self) {
        let (Some(document), Some(project), Some(target)) =
            (&self.document, &self.project, &self.target)
        else {
            return;
        };
        let file = document.file.as_ref();
        self.computer.ask(Request {
            keyboard: document.keyboard.clone(),
            saved: document.saved.clone(),
            file: file.map_or("sin archivo".to_owned(), |file| files::shown(&file.path)),
            project: project.clone(),
            opened: self.opened,
            target: target.clone(),
            options: self.options,
            profile: self.profile.clone(),
        });
    }

    /// El dibujo de una capa, para verlo o hacer con él un PNG.
    pub fn svg(&self, layer: Option<&str>, fingers: bool) -> Result<String, Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        export::drawn(&document.keyboard, layer, fingers)
    }

    /// El dibujo de una capa por carga (Q137): cada tecla con su porcentaje y
    /// debajo la escala. Sin las cifras de lo que se ve no se dibuja: se dice.
    /// Con `level`, solo lo que cuenta en esa capa y ese nivel, y el dibujo lo
    /// dice.
    pub fn svg_load(&self, layer: Option<&str>, level: Option<Level>) -> Result<String, Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        let keyboard = &document.keyboard;
        let layer = edit::layer_of(layer);
        edit::existing(keyboard, layer)?;
        if self.project.is_none() || self.target.is_none() {
            return Err(Problem::refused(
                "sin un texto elegido no hay carga que dibujar",
            ));
        }
        let found = self.computer.snapshot();
        if found.waiting {
            return Err(Problem::refused("las cifras aún se están calculando"));
        }
        if let Some(error) = found.error {
            return Err(Problem::refused(error));
        }
        let analysis = found.figures.as_ref().map(|(_, analysis)| &**analysis);
        let only = level.map(|level| Slot { layer, level });
        let loads = loads(keyboard, analysis, only);
        let note = only
            .zip(loads.visible.as_ref())
            .map(|(slot, visible)| view::visible_note(slot, visible));
        let shares = loads.keys.into_iter().map(|load| {
            load.map(|load| svg::KeyShare {
                heat: load.heat,
                text: load.text,
            })
        });
        let shares: Vec<_> = shares.collect();
        Ok(svg::draw_load_noted(
            keyboard,
            layer,
            &shares,
            &loads.scale,
            note.as_deref(),
        ))
    }

    /// El dibujo de una capa por esfuerzo, como se ve: cada tecla con lo que
    /// cuesta pulsarla, la escala y de qué perfil es.
    pub fn svg_effort(&self, layer: Option<&str>) -> Result<String, Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        let keyboard = &document.keyboard;
        let layer = edit::layer_of(layer);
        edit::existing(keyboard, layer)?;
        let effort = view::efforts(keyboard, &self.profile);
        let shares: Vec<_> = effort
            .keys
            .into_iter()
            .map(|found| {
                found.map(|found| svg::KeyShare {
                    heat: found.heat,
                    text: found.text,
                })
            })
            .collect();
        let missing = effort.missing.map(|why| format!(". {why}"));
        let note = effort.title + missing.as_deref().unwrap_or_default();
        Ok(svg::draw_load_noted(
            keyboard,
            layer,
            &shares,
            &effort.scale,
            Some(&note),
        ))
    }

    /// Escribe en `path` lo que se pide y dice lo que se pierde.
    pub fn export(
        &self,
        path: PathBuf,
        export: Export,
        overwrite: bool,
    ) -> Result<Vec<Notice>, Problem> {
        let document = self.document.as_ref().ok_or_else(nothing_open)?;
        let own = document.file.as_ref().map(|file| &file.path);
        if own
            .into_iter()
            .chain(document.source.as_ref())
            .any(|own| files::same_file(own, &path))
        {
            return Err(Problem::refused(format!(
                "el destino es el propio teclado: {}",
                files::shown(&path)
            )));
        }
        let (bytes, notices) = match export {
            Export::LoadSvg { layer, level } => {
                let drawn = self.svg_load(layer.as_deref(), level)?;
                (drawn.into_bytes(), Vec::new())
            }
            Export::EffortSvg { layer } => {
                let drawn = self.svg_effort(layer.as_deref())?;
                (drawn.into_bytes(), Vec::new())
            }
            other => export::exported(&document.keyboard, other)?,
        };
        files::publish_file(&path, &bytes, overwrite, self.project.as_deref())?;
        Ok(notices)
    }

    fn write(&mut self, name: PathBuf, overwrite: bool) -> Result<(), Problem> {
        let document = self.document.as_mut().ok_or_else(nothing_open)?;
        let written = document.keyboard.to_json();
        // Con muchas capas, los límites del modelo no bastan para releerlo.
        if written.len() > MAX_BYTES {
            return Err(Problem::refused(
                "el teclado pasaría de 4 MiB y no se podría volver a leer",
            ));
        }
        // A través de un enlace se escribe en el archivo al que lleva.
        let to = match overwrite {
            true => files::followed(&name),
            false => name.clone(),
        };
        files::publish_file(&to, written.as_bytes(), overwrite, self.project.as_deref())?;
        // Las cifras dicen de qué archivo son y frente a qué es la diferencia.
        let renamed = document.file.as_ref().is_none_or(|file| file.path != name);
        let referred = renamed || document.saved != document.keyboard;
        document.saved = document.keyboard.clone();
        document.file = Some(Saved {
            path: name,
            disk: written.into_bytes(),
        });
        let path = document.file.as_ref().map(|file| file.path.clone());
        if let Some(path) = path {
            let path = std::path::absolute(&path).unwrap_or(path);
            recovery::remember(&self.home, |recent| recent.keyboard = Some(path));
        }
        self.keeper.clear();
        if referred {
            self.recompute();
        }
        Ok(())
    }

    /// Hace un cambio. Si no se puede, no queda rastro.
    pub fn edit(&mut self, edit: Edit) -> Result<(), Problem> {
        let document = self.document.as_mut().ok_or_else(nothing_open)?;
        let changed = edit.applied(&document.keyboard)?;
        if changed != document.keyboard {
            let before = std::mem::replace(&mut document.keyboard, changed);
            document.past.push(before);
            document.future.clear();
            self.changed();
        }
        Ok(())
    }

    /// Deshace el último cambio; falso si no hay ninguno.
    pub fn undo(&mut self) -> bool {
        self.step(|document| (&mut document.past, &mut document.future))
    }

    /// Rehace lo deshecho; falso si no hay nada.
    pub fn redo(&mut self) -> bool {
        self.step(|document| (&mut document.future, &mut document.past))
    }

    fn step(
        &mut self,
        stacks: impl Fn(&mut Document) -> (&mut Vec<Keyboard>, &mut Vec<Keyboard>),
    ) -> bool {
        let Some(document) = self.document.as_mut() else {
            return false;
        };
        let Some(found) = stacks(document).0.pop() else {
            return false;
        };
        let before = std::mem::replace(&mut document.keyboard, found);
        stacks(document).1.push(before);
        self.changed();
        true
    }

    /// El teclado en una capa y un nivel; vacío si no hay ninguno abierto.
    pub fn view(&self, layer: Option<&str>, level: Level, scope: LoadScope) -> View {
        let Some(document) = self.document.as_ref() else {
            return View {
                warning: self.warning(),
                ..View::default()
            };
        };
        let keyboard = &document.keyboard;
        let layer = edit::layer_of(layer);
        let slot = Slot { layer, level };
        let found = self.computer.snapshot();
        let current = !found.waiting && found.error.is_none();
        let analysis = found.figures.as_ref().map(|(_, analysis)| &**analysis);
        let repeated = self.repeats(document);
        let only = (scope == LoadScope::Visible).then_some(slot);
        let shares = loads(keyboard, analysis, only);
        let effort = view::efforts(keyboard, &self.profile);
        View {
            name: keyboard.name().to_owned(),
            path: document.file.as_ref().map(|file| files::shown(&file.path)),
            has_numpad: keyboard.keys().iter().any(|key| key.is_numpad()),
            bounds: keyboard.bounds(1.0),
            layers: keyboard.layers().into_iter().map(str::to_owned).collect(),
            layer: layer.map(str::to_owned),
            level: level.name(),
            keys: keyboard
                .keys()
                .iter()
                .zip(&shares.keys)
                .zip(effort.keys)
                .map(|((key, load), effort)| KeyView {
                    repeated: repeats::marked(&repeated, &key.id),
                    load: load.clone(),
                    effort,
                    ..view::key_view(keyboard, key, slot)
                })
                .collect(),
            repeated,
            load_current: analysis.is_some() && current,
            warning: self.warning(),
            scale: shares.scale,
            effort_scale: effort.scale,
            effort_title: effort.title,
            effort_missing: effort.missing,
            visible_note: only
                .zip(shares.visible.as_ref())
                .map(|(slot, visible)| view::visible_note(slot, visible)),
            dirty: document.keyboard != document.saved,
            can_undo: !document.past.is_empty(),
            can_redo: !document.future.is_empty(),
        }
    }
}

/// La copia no tiene nada que su archivo no tenga.
fn same_as_its_file(copy: &Copy, keyboard: &Keyboard) -> bool {
    let Some((path, _)) = &copy.file else {
        return false;
    };
    let file = files::read(path, MAX_BYTES).ok();
    file.and_then(|bytes| Keyboard::from_json(&bytes).ok())
        .is_some_and(|file| file == *keyboard)
}

/// La tecla con que las rutas escriben un grafema; ninguna si es con tecla
/// muerta, que no usa ningún sitio en que esté puesto.
fn used_key(keyboard: &Keyboard, analysis: &Analysis, grapheme: &str) -> Option<String> {
    let route = analysis.route(grapheme)?;
    let (last, held) = route.split_last()?;
    let holds = |id: &&str| matches!(keyboard.legend(id), Some(Legend::Function(f)) if f.holds());
    held.iter().all(holds).then(|| (*last).to_owned())
}

fn nothing_open() -> Problem {
    Problem::refused("no hay ningún teclado abierto")
}
