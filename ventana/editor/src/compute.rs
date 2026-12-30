//! El cálculo, en un hilo propio que atiende solo el último pedido, en dos
//! etapas: las cifras, que salen de un análisis, y después, si se han pedido,
//! las secciones de «Ver todas», que hacen tres más. Entre un análisis y el
//! siguiente se deja lo que ya no es lo último.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;

use zka_core::effort::Profile;
use zka_core::evaluation::{analyze, Analysis};
use zka_core::keyboard::Keyboard;

use crate::project::{self, Loaded, Target};
use crate::results::{figures, full_view, refused, Figures, Options, SectionView};

/// Qué calcular.
pub(crate) struct Request {
    pub keyboard: Keyboard,
    pub saved: Keyboard,
    /// El archivo del teclado, como se dice.
    pub file: String,
    pub project: PathBuf,
    /// Cambia cada vez que se abre un proyecto: lo cargado deja de valer.
    pub opened: u64,
    pub target: Target,
    pub options: Options,
    /// El perfil de esfuerzo en uso.
    pub profile: Profile,
}

#[derive(Default)]
struct Inner {
    /// Lo último pedido; `None` si no hay nada que calcular.
    request: Option<Arc<Request>>,
    /// El número del último pedido o anulación.
    latest: u64,
    /// El último pedido cuyas cifras, o su error, ya están.
    figured: u64,
    /// El último pedido cuyas secciones ya están.
    sectioned: u64,
    /// Se quieren las secciones.
    show_all: bool,
    /// Las últimas cifras que salieron, con su análisis.
    figures: Option<(Arc<Figures>, Arc<Analysis>)>,
    /// Las últimas secciones que salieron y el pedido del que son.
    sections: Option<(u64, Arc<Vec<SectionView>>)>,
    /// Por qué no salió el último.
    error: Option<String>,
    closed: bool,
}

/// Lo que falta por hacer.
enum Stage {
    Figures,
    Sections,
}

impl Inner {
    fn missing(&self) -> Option<Stage> {
        self.request.as_ref()?;
        if self.figured != self.latest {
            return Some(Stage::Figures);
        }
        let wanted = self.show_all && self.error.is_none() && self.sectioned != self.latest;
        wanted.then_some(Stage::Sections)
    }
}

type Told = Arc<Mutex<Option<Box<dyn Fn() + Send>>>>;

#[derive(Default)]
struct Shared {
    inner: Mutex<Inner>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn sleep<'a>(&self, inner: MutexGuard<'a, Inner>) -> MutexGuard<'a, Inner> {
        self.changed
            .wait(inner)
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Siguen queriéndose las secciones de este pedido.
    fn sections_wanted(&self, number: u64) -> bool {
        !self.superseded(number) && self.lock().show_all
    }

    /// Ha llegado un pedido posterior.
    fn superseded(&self, number: u64) -> bool {
        let inner = self.lock();
        inner.closed || inner.latest != number
    }
}

/// Lo que hay calculado.
pub(crate) struct Snapshot {
    /// Faltan las cifras del último pedido.
    pub waiting: bool,
    pub figures: Option<(Arc<Figures>, Arc<Analysis>)>,
    pub sections: Option<Arc<Vec<SectionView>>>,
    pub sections_current: bool,
    pub error: Option<String>,
}

pub(crate) struct Computer {
    shared: Arc<Shared>,
    told: Told,
    thread: Option<JoinHandle<()>>,
}

impl Computer {
    pub fn new() -> Self {
        let shared = Arc::new(Shared::default());
        let told = Told::default();
        let thread = {
            let (shared, told) = (shared.clone(), told.clone());
            std::thread::spawn(move || run(&shared, &told))
        };
        Self {
            shared,
            told,
            thread: Some(thread),
        }
    }

    pub fn on_change(&self, told: Box<dyn Fn() + Send>) {
        *self.told.lock().unwrap_or_else(|it| it.into_inner()) = Some(told);
    }

    /// Calcula `request`; lo anterior que no haya salido ya no saldrá.
    pub fn ask(&self, request: Request) {
        let mut inner = self.shared.lock();
        inner.latest += 1;
        inner.request = Some(Arc::new(request));
        inner.error = None;
        self.shared.changed.notify_all();
    }

    pub fn show_all(&self, show_all: bool) {
        self.shared.lock().show_all = show_all;
        self.shared.changed.notify_all();
    }

    /// No hay nada que calcular y lo calculado tampoco vale.
    pub fn stop(&self) {
        let mut inner = self.shared.lock();
        inner.latest += 1;
        inner.request = None;
        inner.error = None;
        inner.figures = None;
        inner.sections = None;
        self.shared.changed.notify_all();
    }

    /// Olvida las cifras: son de otro teclado o de otro proyecto.
    pub fn forget(&self) {
        let mut inner = self.shared.lock();
        inner.figures = None;
        inner.sections = None;
    }

    pub fn snapshot(&self) -> Snapshot {
        let inner = self.shared.lock();
        let current = |number: u64| inner.request.is_some() && number == inner.latest;
        Snapshot {
            waiting: inner.request.is_some() && !current(inner.figured),
            figures: inner.figures.clone(),
            sections: inner.sections.as_ref().map(|(_, found)| found.clone()),
            sections_current: inner.sections.as_ref().is_some_and(|it| current(it.0)),
            error: inner.error.clone(),
        }
    }

    /// Espera a todo lo pedido.
    pub fn wait(&self) {
        let mut inner = self.shared.lock();
        while inner.missing().is_some() {
            inner = self.shared.sleep(inner);
        }
    }
}

impl Drop for Computer {
    fn drop(&mut self) {
        self.shared.lock().closed = true;
        self.shared.changed.notify_all();
        // No se espera: un cálculo largo no retrasa el cierre.
        drop(self.thread.take());
    }
}

/// Lo que se guarda de un pedido a otro.
#[derive(Default)]
struct Cache {
    text: Option<(u64, Target, Loaded)>,
    saved: Option<(Keyboard, Options, Profile, Option<Arc<Analysis>>)>,
}

/// Lo que sale de una etapa.
enum Done {
    Figures(Figures, Arc<Analysis>),
    Sections(Vec<SectionView>),
    Failed(String),
}

fn run(shared: &Shared, told: &Told) {
    let mut cache = Cache::default();
    loop {
        let (number, request, stage, analysis) = {
            let mut inner = shared.lock();
            loop {
                if inner.closed {
                    return;
                }
                if let (Some(stage), Some(request)) = (inner.missing(), &inner.request) {
                    let analysis = inner.figures.as_ref().map(|(_, found)| found.clone());
                    break (inner.latest, request.clone(), stage, analysis);
                }
                inner = shared.sleep(inner);
            }
        };
        let computed = catch_unwind(AssertUnwindSafe(|| match stage {
            Stage::Figures => compute(shared, number, &request, &mut cache),
            // Las cifras de este pedido ya están, y con ellas su análisis.
            Stage::Sections => sections(shared, number, &request, &cache, analysis.as_deref()?),
        }));
        let computed = computed.unwrap_or_else(|_| {
            cache = Cache::default();
            Some(Done::Failed("el cálculo ha fallado".to_owned()))
        });
        let Some(computed) = computed else {
            continue;
        };
        {
            let mut inner = shared.lock();
            // El resultado de una versión anterior se descarta.
            if inner.latest != number {
                continue;
            }
            match computed {
                Done::Figures(figures, analysis) => {
                    inner.figures = Some((Arc::new(figures), analysis));
                    inner.figured = number;
                }
                Done::Sections(found) => {
                    inner.sections = Some((number, Arc::new(found)));
                    inner.sectioned = number;
                }
                Done::Failed(error) => {
                    inner.figures = None;
                    inner.sections = None;
                    inner.error = Some(error);
                    inner.figured = number;
                }
            }
            shared.changed.notify_all();
        }
        if let Some(told) = told.lock().unwrap_or_else(|it| it.into_inner()).as_ref() {
            told();
        }
    }
}

/// Las cifras. `None` si por el camino ha llegado otro pedido.
fn compute(shared: &Shared, number: u64, request: &Request, cache: &mut Cache) -> Option<Done> {
    let cached = cache
        .text
        .as_ref()
        .is_some_and(|(opened, target, _)| *opened == request.opened && *target == request.target);
    if !cached {
        cache.saved = None;
        cache.text = None;
        match project::load(&request.project, &request.target) {
            Ok(loaded) => cache.text = Some((request.opened, request.target.clone(), loaded)),
            Err(problem) => return Some(Done::Failed(problem.message)),
        }
    }
    if shared.superseded(number) {
        return None;
    }
    let (_, target, loaded) = cache.text.as_ref()?;
    let options = request.options.core(&request.profile);
    let analyzed = |keyboard: &Keyboard| {
        analyze(keyboard, &loaded.text().frequencies(), &options).map(Arc::new)
    };
    let found = match analyzed(&request.keyboard) {
        Ok(found) => found,
        Err(error) => return Some(Done::Failed(refused(&error))),
    };
    if shared.superseded(number) {
        return None;
    }
    let kept = cache
        .saved
        .as_ref()
        .is_some_and(|(saved, options, profile, _)| {
            *saved == request.saved && *options == request.options && *profile == request.profile
        });
    if !kept {
        // Lo guardado puede no poder analizarse, como un KLE sin dedos.
        let saved = match request.saved == request.keyboard {
            true => Some(found.clone()),
            false => analyzed(&request.saved).ok(),
        };
        let profile = request.profile.clone();
        cache.saved = Some((request.saved.clone(), request.options, profile, saved));
    }
    if shared.superseded(number) {
        return None;
    }
    let saved = cache
        .saved
        .as_ref()
        .and_then(|(_, _, _, saved)| saved.as_deref());
    let written = figures(
        &target.label,
        request.options,
        &request.profile,
        &found,
        saved,
    );
    Some(Done::Figures(written, found))
}

/// Las secciones, con el texto y el análisis de las cifras.
fn sections(
    shared: &Shared,
    number: u64,
    request: &Request,
    cache: &Cache,
    found: &Analysis,
) -> Option<Done> {
    let (_, target, loaded) = cache.text.as_ref()?;
    let written = full_view(
        &request.keyboard,
        &request.file,
        &target.label,
        loaded,
        &request.options.core(&request.profile),
        found,
        &|| shared.sections_wanted(number),
    );
    match written {
        Ok(found) => found.map(Done::Sections),
        Err(error) => Some(Done::Failed(refused(&error))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Las secciones hacen tres análisis: si «Ver todas» se cierra por el
    /// camino, se dejan.
    #[test]
    fn closing_show_all_stops_the_sections_in_progress() {
        let shared = Shared::default();
        shared.lock().show_all = true;
        assert!(shared.sections_wanted(0));
        shared.lock().show_all = false;
        assert!(!shared.sections_wanted(0));
        shared.lock().show_all = true;
        shared.lock().latest = 1;
        assert!(!shared.sections_wanted(0));
    }
}
