//! El cálculo, en un hilo propio que atiende solo el último pedido.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;

use zka_core::evaluation::{analyze, Analysis};
use zka_core::keyboard::Keyboard;

use crate::project::{self, Loaded, Target};
use crate::results::{figures, refused, Figures, Options};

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
}

#[derive(Default)]
struct Inner {
    pending: Option<(u64, Request)>,
    /// El número del último pedido o anulación.
    latest: u64,
    /// Falta el resultado del último pedido.
    waiting: bool,
    /// Las últimas cifras que salieron, con su análisis.
    figures: Option<(Arc<Figures>, Arc<Analysis>)>,
    /// Por qué no salió el último.
    error: Option<String>,
    closed: bool,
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

    /// Ha llegado un pedido posterior.
    fn superseded(&self, number: u64) -> bool {
        let inner = self.lock();
        inner.closed || inner.latest != number
    }
}

/// Lo que hay calculado.
pub(crate) struct Snapshot {
    pub waiting: bool,
    pub figures: Option<(Arc<Figures>, Arc<Analysis>)>,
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
        inner.pending = Some((inner.latest, request));
        inner.waiting = true;
        inner.error = None;
        self.shared.changed.notify_all();
    }

    /// No hay nada que calcular y lo calculado tampoco vale.
    pub fn stop(&self) {
        let mut inner = self.shared.lock();
        inner.latest += 1;
        inner.pending = None;
        inner.waiting = false;
        inner.error = None;
        inner.figures = None;
        self.shared.changed.notify_all();
    }

    /// Olvida las cifras: son de otro teclado o de otro proyecto.
    pub fn forget(&self) {
        self.shared.lock().figures = None;
    }

    pub fn snapshot(&self) -> Snapshot {
        let inner = self.shared.lock();
        Snapshot {
            waiting: inner.waiting,
            figures: inner.figures.clone(),
            error: inner.error.clone(),
        }
    }

    pub fn wait(&self) {
        let mut inner = self.shared.lock();
        while inner.waiting {
            inner = self
                .shared
                .changed
                .wait(inner)
                .unwrap_or_else(|it| it.into_inner());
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
    saved: Option<(Keyboard, Options, Option<Arc<Analysis>>)>,
}

fn run(shared: &Shared, told: &Told) {
    let mut cache = Cache::default();
    loop {
        let (number, request) = {
            let mut inner = shared.lock();
            loop {
                if inner.closed {
                    return;
                }
                if let Some(found) = inner.pending.take() {
                    break found;
                }
                inner = shared
                    .changed
                    .wait(inner)
                    .unwrap_or_else(|it| it.into_inner());
            }
        };
        let computed = catch_unwind(AssertUnwindSafe(|| {
            compute(shared, number, &request, &mut cache)
        }));
        let computed = computed.unwrap_or_else(|_| {
            cache = Cache::default();
            Some(Err("el cálculo ha fallado".to_owned()))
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
                Ok((figures, analysis)) => inner.figures = Some((Arc::new(figures), analysis)),
                Err(error) => {
                    inner.figures = None;
                    inner.error = Some(error);
                }
            }
            inner.waiting = false;
            shared.changed.notify_all();
        }
        if let Some(told) = told.lock().unwrap_or_else(|it| it.into_inner()).as_ref() {
            told();
        }
    }
}

type Computed = Result<(Figures, Arc<Analysis>), String>;

/// `None` si por el camino ha llegado otro pedido.
fn compute(shared: &Shared, number: u64, request: &Request, cache: &mut Cache) -> Option<Computed> {
    let cached = cache
        .text
        .as_ref()
        .is_some_and(|(opened, target, _)| *opened == request.opened && *target == request.target);
    if !cached {
        cache.saved = None;
        cache.text = None;
        match project::load(&request.project, &request.target) {
            Ok(loaded) => cache.text = Some((request.opened, request.target.clone(), loaded)),
            Err(problem) => return Some(Err(problem.message)),
        }
    }
    let (_, target, loaded) = cache.text.as_ref()?;
    let options = request.options.core();
    let analyzed = |keyboard: &Keyboard| {
        analyze(keyboard, &loaded.text().frequencies(), &options).map(Arc::new)
    };
    let found = match analyzed(&request.keyboard) {
        Ok(found) => found,
        Err(error) => return Some(Err(refused(&error))),
    };
    if shared.superseded(number) {
        return None;
    }
    let kept = cache
        .saved
        .as_ref()
        .is_some_and(|(saved, options, _)| *saved == request.saved && *options == request.options);
    if !kept {
        // Lo guardado puede no poder analizarse, como un KLE sin dedos.
        let saved = match request.saved == request.keyboard {
            true => Some(found.clone()),
            false => analyzed(&request.saved).ok(),
        };
        cache.saved = Some((request.saved.clone(), request.options, saved));
    }
    if shared.superseded(number) {
        return None;
    }
    let saved = cache
        .saved
        .as_ref()
        .and_then(|(_, _, saved)| saved.as_deref());
    let written = figures(
        &request.keyboard,
        &request.file,
        &target.label,
        loaded,
        request.options,
        &found,
        saved,
    );
    Some(match written {
        Ok(figures) => Ok((figures, found)),
        Err(error) => Err(refused(&error)),
    })
}
